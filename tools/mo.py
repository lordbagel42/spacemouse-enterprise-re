#!/usr/bin/env python3
"""Minimal Mach-O + Objective-C metadata reader with capstone disassembly.

Enough to class-dump and disassemble 3Dconnexion's macOS binaries.
"""
import struct, sys, bisect

FAT_MAGIC = 0xcafebabe
MH_MAGIC_64 = 0xfeedfacf
LC_SEGMENT_64 = 0x19
LC_SYMTAB = 0x02
LC_DYSYMTAB = 0x0b
LC_DYLD_INFO_ONLY = 0x80000022
LC_DYLD_CHAINED_FIXUPS = 0x80000034
LC_FUNCTION_STARTS = 0x26

CPU_X86_64 = 0x01000007
CPU_ARM64 = 0x0100000c


class Section:
    __slots__ = ('name', 'segname', 'addr', 'size', 'offset', 'flags', 'reserved1', 'reserved2')


class MachO:
    def __init__(self, path, arch='x86_64'):
        self.data = open(path, 'rb').read()
        self.slice_off = 0
        magic = struct.unpack('>I', self.data[:4])[0]
        if magic == FAT_MAGIC:
            n = struct.unpack('>I', self.data[4:8])[0]
            want = CPU_X86_64 if arch == 'x86_64' else CPU_ARM64
            for i in range(n):
                cput, cpst, off, size, align = struct.unpack('>5I', self.data[8 + i * 20: 28 + i * 20])
                if cput == want:
                    self.slice_off = off
                    break
            else:
                raise SystemExit('arch not found in fat binary')
        self.arch = arch
        self._parse()

    def u(self, fmt, off):
        return struct.unpack_from(fmt, self.data, self.slice_off + off)

    def _parse(self):
        (magic, cputype, cpusub, filetype, ncmds,
         sizeofcmds, flags, _res) = self.u('<8I', 0)
        assert magic == MH_MAGIC_64, hex(magic)
        self.sections = []
        self.segments = []
        self.symbols = []          # (addr, name, type) -- sorted by addr
        self.symtab = []           # names in original symtab order
        self.indirectsymoff = self.nindirectsyms = 0
        self.chained = None
        off = 32
        for _ in range(ncmds):
            cmd, cmdsize = self.u('<2I', off)
            if cmd == LC_SEGMENT_64:
                segname = self.data[self.slice_off + off + 8: self.slice_off + off + 24].rstrip(b'\0').decode()
                vmaddr, vmsize, fileoff, filesize = self.u('<4Q', off + 24)
                maxprot, initprot, nsects, sflags = self.u('<4I', off + 56)
                self.segments.append((segname, vmaddr, vmsize, fileoff, filesize))
                so = off + 72
                for _s in range(nsects):
                    sec = Section()
                    sec.name = self.data[self.slice_off + so: self.slice_off + so + 16].rstrip(b'\0').decode()
                    sec.segname = self.data[self.slice_off + so + 16: self.slice_off + so + 32].rstrip(b'\0').decode()
                    sec.addr, sec.size = self.u('<2Q', so + 32)
                    sec.offset, align, reloff, nreloc, sec.flags, sec.reserved1, sec.reserved2 = self.u('<7I', so + 48)
                    self.sections.append(sec)
                    so += 80
            elif cmd == LC_SYMTAB:
                symoff, nsyms, stroff, strsize = self.u('<4I', off + 8)
                self.stroff = stroff
                for i in range(nsyms):
                    strx, ntype, nsect, ndesc = self.u('<IBBH', symoff + i * 16)
                    value, = self.u('<Q', symoff + i * 16 + 8)
                    name = self._cstr_at_file(stroff + strx)
                    self.symbols.append((value, name, ntype))
                    self.symtab.append(name)
            elif cmd == LC_DYSYMTAB:
                vals = self.u('<18I', off + 8)
                self.indirectsymoff = vals[12]
                self.nindirectsyms = vals[13]
            elif cmd == LC_DYLD_CHAINED_FIXUPS:
                dataoff, datasize = self.u('<2I', off + 8)
                self.chained = (dataoff, datasize)
            off += cmdsize
        self.symbols.sort()
        self._symaddrs = [s[0] for s in self.symbols]
        self.base = min(s[1] for s in self.segments if s[0] == '__TEXT')
        self._parse_chained()
        self._build_stubs()

    # --- indirect symbol / stub resolution ----------------------------------
    S_LAZY = 7
    S_NON_LAZY = 6
    S_STUBS = 8

    def _indirect_name(self, i):
        if not self.nindirectsyms or i >= self.nindirectsyms:
            return None
        symidx, = self.u('<I', self.indirectsymoff + i * 4)
        if symidx < len(self.symtab):
            return self.symtab[symidx]
        return None

    def _build_stubs(self):
        """Map stub addresses and symbol-pointer slots to imported symbol names."""
        self.stub_names = {}   # vmaddr of stub -> name
        self.ptr_names = {}    # vmaddr of __got/__la_symbol_ptr slot -> name
        for s in self.sections:
            t = s.flags & 0xFF
            if t == self.S_STUBS and s.reserved2:
                for i in range(s.size // s.reserved2):
                    n = self._indirect_name(s.reserved1 + i)
                    if n:
                        self.stub_names[s.addr + i * s.reserved2] = n
            elif t in (self.S_LAZY, self.S_NON_LAZY):
                for i in range(s.size // 8):
                    n = self._indirect_name(s.reserved1 + i)
                    if n:
                        self.ptr_names[s.addr + i * 8] = n

    def _cstr_at_file(self, fo):
        end = self.data.index(b'\0', self.slice_off + fo)
        return self.data[self.slice_off + fo:end].decode('utf-8', 'replace')

    # --- address translation -------------------------------------------------
    def vm2file(self, addr):
        for name, vmaddr, vmsize, fileoff, filesize in self.segments:
            if vmaddr <= addr < vmaddr + vmsize:
                d = addr - vmaddr
                if d < filesize:
                    return fileoff + d
        return None

    def read(self, addr, n):
        fo = self.vm2file(addr)
        if fo is None:
            return None
        return self.data[self.slice_off + fo: self.slice_off + fo + n]

    def cstr(self, addr):
        fo = self.vm2file(addr)
        if fo is None:
            return None
        try:
            end = self.data.index(b'\0', self.slice_off + fo)
        except ValueError:
            return None
        return self.data[self.slice_off + fo:end].decode('utf-8', 'replace')

    def section(self, seg, name):
        for s in self.sections:
            if s.segname == seg and s.name == name:
                return s
        return None

    # --- chained fixups -----------------------------------------------------
    def _parse_chained(self):
        """Build {vmaddr_of_pointer: (kind, value)} where kind is 'rebase' or 'bind'."""
        self.fixups = {}
        self.bind_names = []
        if not self.chained:
            return
        dataoff, datasize = self.chained
        b = self.data[self.slice_off + dataoff: self.slice_off + dataoff + datasize]
        if len(b) < 28:
            return
        (fmt_version, starts_off, imports_off, symbols_off,
         imports_count, imports_format, fixups_version) = struct.unpack_from('<7I', b, 0)
        # imports
        for i in range(imports_count):
            if imports_format == 1:      # DYLD_CHAINED_IMPORT
                v, = struct.unpack_from('<I', b, imports_off + i * 4)
                name_off = v >> 9
            elif imports_format == 2:    # ADDEND
                v, addend = struct.unpack_from('<Ii', b, imports_off + i * 8)
                name_off = v >> 9
            else:                        # ADDEND64
                v, = struct.unpack_from('<Q', b, imports_off + i * 16)
                name_off = (v >> 32) & 0xFFFFFFFF
            end = b.index(b'\0', symbols_off + name_off)
            self.bind_names.append(b[symbols_off + name_off:end].decode('utf-8', 'replace'))
        # starts
        seg_count, = struct.unpack_from('<I', b, starts_off)
        seg_info_offsets = struct.unpack_from('<%dI' % seg_count, b, starts_off + 4)
        for si, so in enumerate(seg_info_offsets):
            if so == 0:
                continue
            base = starts_off + so
            (size, page_size, pointer_format, segment_offset,
             max_valid_pointer, page_count) = struct.unpack_from('<IHHQIH', b, base)
            page_starts = struct.unpack_from('<%dH' % page_count, b, base + 22)
            for pi, ps in enumerate(page_starts):
                if ps == 0xFFFF:
                    continue
                addr = self.base + segment_offset + pi * page_size + ps
                while True:
                    raw = self.read(addr, 8)
                    if raw is None:
                        break
                    val, = struct.unpack('<Q', raw)
                    bind = (val >> 63) & 1
                    if pointer_format in (2, 6):   # 64 / 64_OFFSET
                        nxt = (val >> 51) & 0xFFF
                        if bind:
                            ordinal = val & 0xFFFFFF
                            self.fixups[addr] = ('bind', ordinal)
                        else:
                            target = val & 0xFFFFFFFFF
                            if pointer_format == 6:
                                self.fixups[addr] = ('rebase', self.base + target)
                            else:
                                self.fixups[addr] = ('rebase', target)
                    else:
                        break
                    if nxt == 0:
                        break
                    addr += nxt * 4

    def ptr(self, addr):
        """Read a pointer, resolving chained fixups."""
        f = self.fixups.get(addr)
        if f:
            return f[1] if f[0] == 'rebase' else 0
        raw = self.read(addr, 8)
        if raw is None:
            return 0
        v, = struct.unpack('<Q', raw)
        # un-tag possible chained value if no fixup table
        return v

    def bind_at(self, addr):
        f = self.fixups.get(addr)
        if f and f[0] == 'bind':
            i = f[1]
            if i < len(self.bind_names):
                return self.bind_names[i]
        return None

    def sym_for(self, addr):
        i = bisect.bisect_right(self._symaddrs, addr) - 1
        while i >= 0:
            a, n, t = self.symbols[i]
            if a == addr and n:
                return n
            if a < addr:
                return None
            i -= 1
        return None

    # --- ObjC ---------------------------------------------------------------
    def objc_classes(self):
        out = []
        for secname in ('__objc_classlist', '__objc_nlclslist'):
            sec = self.section('__DATA_CONST', secname) or self.section('__DATA', secname)
            if not sec:
                continue
            for i in range(sec.size // 8):
                cls = self.ptr(sec.addr + i * 8)
                if cls:
                    out.append(self.objc_class(cls))
        return [c for c in out if c]

    def objc_class(self, cls_addr, meta=False):
        raw = self.read(cls_addr, 40)
        if not raw:
            return None
        isa = self.ptr(cls_addr)
        data = self.ptr(cls_addr + 32) & ~7
        ro = self.read(data, 72)
        if not ro:
            return None
        name = self.cstr(self.ptr(data + 24)) or '?'
        methods = self.objc_methods(self.ptr(data + 32))
        cmethods = []
        if not meta and isa:
            m = self.objc_class(isa, True)
            if m:
                cmethods = m['methods']
        return {'name': name, 'addr': cls_addr, 'methods': methods, 'cmethods': cmethods}

    def objc_methods(self, ml_addr):
        if not ml_addr:
            return []
        raw = self.read(ml_addr, 8)
        if not raw:
            return []
        entsize, count = struct.unpack('<2I', raw)
        rel = bool(entsize & 0x80000000)
        esz = entsize & 0xFFFC
        out = []
        for i in range(count):
            e = ml_addr + 8 + i * esz
            if rel:
                d = self.read(e, 12)
                if not d:
                    continue
                n_off, t_off, i_off = struct.unpack('<3i', d)
                selref = e + n_off
                name = self.cstr(self.ptr(selref))
                imp = e + 8 + i_off
            else:
                name = self.cstr(self.ptr(e))
                imp = self.ptr(e + 16)
            out.append((name or '?', imp))
        return out


def disasm(mo, addr, count=400, end=None, stop_at_ret=True):
    import capstone
    if mo.arch == 'x86_64':
        md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_64)
    else:
        md = capstone.Cs(capstone.CS_ARCH_ARM64, capstone.CS_MODE_ARM)
    md.detail = True
    size = (end - addr + 16) if end else (15 * count if mo.arch == 'x86_64' else 4 * count)
    code = mo.read(addr, size)
    if code is None:
        print('  <bad address %#x>' % addr)
        return
    lines = []
    n = 0
    for ins in md.disasm(code, addr):
        if end and ins.address >= end:
            break
        n += 1
        if not end and n > count:
            break
        cmt = annotate(mo, ins)
        lines.append('%#010x  %-8s %-42s%s' % (ins.address, ins.mnemonic, ins.op_str, cmt))
        if stop_at_ret and not end and ins.mnemonic in ('ret', 'retq'):
            break
    print('\n'.join(lines))


def annotate(mo, ins):
    """Resolve rip-relative loads and call targets to names/strings."""
    import capstone
    out = []
    try:
        if mo.arch == 'x86_64':
            for op in ins.operands:
                if op.type == capstone.x86.X86_OP_MEM and op.mem.base == capstone.x86.X86_REG_RIP:
                    tgt = ins.address + ins.size + op.mem.disp
                    out.append(describe(mo, tgt))
                elif (op.type == capstone.x86.X86_OP_MEM and ins.mnemonic == 'call'
                      and op.mem.base != 0 and op.mem.index == 0):
                    d = op.mem.disp
                    hit = IOUSB_IFACE_VTABLE.get(d)
                    if hit:
                        out.append('IOUSBInterface->%s' % hit)
                    hit2 = IOUSB_DEV_VTABLE.get(d)
                    if hit2 and hit2 != hit:
                        out.append('or IOUSBDevice->%s' % hit2)
                elif op.type == capstone.x86.X86_OP_IMM and ins.mnemonic in ('call', 'jmp'):
                    out.append(describe_code(mo, op.imm))
        else:
            for op in ins.operands:
                if op.type == capstone.arm64.ARM64_OP_IMM and ins.mnemonic in ('bl', 'b', 'adr', 'adrp'):
                    out.append(describe_code(mo, op.imm))
    except Exception:
        pass
    out = [o for o in out if o]
    return ('   ; ' + ' | '.join(out)) if out else ''


def describe(mo, tgt):
    if tgt in mo.ptr_names:
        return mo.ptr_names[tgt] + '()'
    b = mo.bind_at(tgt)
    if b:
        return 'bind:' + b
    p = mo.ptr(tgt)
    if p:
        pb = mo.bind_at(tgt)
        if pb:
            return 'bind:' + pb
        s = mo.cstr(p)
        if s and s.isprintable() and 1 <= len(s) < 120:
            return 'sel/str:"%s"' % s
        sym = mo.sym_for(p)
        if sym:
            return sym
    s = mo.cstr(tgt)
    if s and s.isprintable() and 1 <= len(s) < 120:
        return '"%s"' % s
    sym = mo.sym_for(tgt)
    if sym:
        return sym
    return '%#x' % tgt


def describe_code(mo, tgt):
    if tgt in mo.stub_names:
        return mo.stub_names[tgt] + '()'
    sym = mo.sym_for(tgt)
    if sym:
        return sym
    # stub_helper entries jump through __la_symbol_ptr
    for s in mo.sections:
        if s.name == '__stub_helper' and s.addr <= tgt < s.addr + s.size:
            return 'stub_helper+%#x' % (tgt - s.addr)
    return '%#x' % tgt


# IOUSBInterfaceInterface197 vtable (offset -> method), from IOUSBLib.h ordering
IOUSB_IFACE_VTABLE = {
    0x08: 'QueryInterface', 0x10: 'AddRef', 0x18: 'Release',
    0x20: 'CreateInterfaceAsyncEventSource', 0x28: 'GetInterfaceAsyncEventSource',
    0x30: 'CreateInterfaceAsyncPort', 0x38: 'GetInterfaceAsyncPort',
    0x40: 'USBInterfaceOpen', 0x48: 'USBInterfaceClose',
    0x50: 'GetInterfaceClass', 0x58: 'GetInterfaceSubClass', 0x60: 'GetInterfaceProtocol',
    0x68: 'GetDeviceVendor', 0x70: 'GetDeviceProduct', 0x78: 'GetDeviceReleaseNumber',
    0x80: 'GetConfigurationValue', 0x88: 'GetInterfaceNumber', 0x90: 'GetAlternateSetting',
    0x98: 'GetNumEndpoints', 0xA0: 'GetLocationID', 0xA8: 'GetDevice',
    0xB0: 'SetAlternateInterface', 0xB8: 'GetBusFrameNumber',
    0xC0: 'ControlRequest', 0xC8: 'ControlRequestAsync',
    0xD0: 'GetPipeProperties', 0xD8: 'GetPipeStatus', 0xE0: 'AbortPipe',
    0xE8: 'ResetPipe', 0xF0: 'ClearPipeStall', 0xF8: 'ReadPipe', 0x100: 'WritePipe',
    0x108: 'ReadPipeAsync', 0x110: 'WritePipeAsync',
    0x118: 'ReadIsochPipeAsync', 0x120: 'WriteIsochPipeAsync',
    0x128: 'ControlRequestTO', 0x130: 'ControlRequestAsyncTO',
    0x138: 'ReadPipeTO', 0x140: 'WritePipeTO',
    0x148: 'ReadPipeAsyncTO', 0x150: 'WritePipeAsyncTO',
    0x158: 'USBInterfaceGetStringIndex', 0x160: 'USBInterfaceOpenSeize',
    0x168: 'ClearPipeStallBothEnds', 0x170: 'SetPipePolicy',
    0x178: 'GetBandwidthAvailable', 0x180: 'GetEndpointProperties',
    0x188: 'LowLatencyReadIsochPipeAsync', 0x190: 'LowLatencyWriteIsochPipeAsync',
    0x198: 'LowLatencyCreateBuffer', 0x1A0: 'LowLatencyDestroyBuffer',
    0x1A8: 'GetBusMicroFrameNumber', 0x1B0: 'GetFrameListTime', 0x1B8: 'GetIOUSBLibVersion',
    0x1C0: 'FindNextAssociatedDescriptor', 0x1C8: 'FindNextAltInterface',
}

# IOUSBDeviceInterface197 vtable
IOUSB_DEV_VTABLE = {
    0x20: 'CreateDeviceAsyncEventSource', 0x28: 'GetDeviceAsyncEventSource',
    0x30: 'CreateDeviceAsyncPort', 0x38: 'GetDeviceAsyncPort',
    0x40: 'USBDeviceOpen', 0x48: 'USBDeviceClose',
    0x50: 'GetDeviceClass', 0x58: 'GetDeviceSubClass', 0x60: 'GetDeviceProtocol',
    0x68: 'GetDeviceVendor', 0x70: 'GetDeviceProduct', 0x78: 'GetDeviceReleaseNumber',
    0x80: 'GetDeviceAddress', 0x88: 'GetDeviceBusPowerAvailable',
    0x90: 'GetDeviceSpeed', 0x98: 'GetNumberOfConfigurations',
    0xA0: 'GetLocationID', 0xA8: 'GetConfigurationDescriptorPtr',
    0xB0: 'GetConfiguration', 0xB8: 'SetConfiguration',
    0xC0: 'GetBusFrameNumber', 0xC8: 'ResetDevice',
    0xD0: 'DeviceRequest', 0xD8: 'DeviceRequestAsync',
    0xE0: 'CreateInterfaceIterator',
    0xE8: 'USBDeviceOpenSeize', 0xF0: 'DeviceRequestTO', 0xF8: 'DeviceRequestAsyncTO',
    0x100: 'USBDeviceSuspend', 0x108: 'USBDeviceAbortPipeZero',
    0x110: 'USBGetManufacturerStringIndex', 0x118: 'USBGetProductStringIndex',
    0x120: 'USBGetSerialNumberStringIndex',
    0x128: 'USBDeviceReEnumerate', 0x130: 'GetBusMicroFrameNumber',
    0x138: 'GetIOUSBLibVersion',
}


if __name__ == '__main__':
    path = sys.argv[1]
    mode = sys.argv[2] if len(sys.argv) > 2 else 'classes'
    arch = 'x86_64'
    mo = MachO(path, arch)
    if mode == 'sections':
        for s in mo.sections:
            print('%-20s %-20s addr=%#012x size=%-9d off=%#x' % (s.segname, s.name, s.addr, s.size, s.offset))
    elif mode == 'classes':
        for c in mo.objc_classes():
            print('@interface %s   // %#x' % (c['name'], c['addr']))
            for n, imp in c['cmethods']:
                print('  + [%s %s]  %#x' % (c['name'], n, imp))
            for n, imp in c['methods']:
                print('  - [%s %s]  %#x' % (c['name'], n, imp))
    elif mode == 'grepmeth':
        pat = sys.argv[3].lower()
        for c in mo.objc_classes():
            for kind, lst in (('+', c['cmethods']), ('-', c['methods'])):
                for n, imp in lst:
                    if pat in n.lower() or pat in c['name'].lower():
                        print('%s[%s %s]  %#x' % (kind, c['name'], n, imp))
    elif mode == 'dis':
        addr = int(sys.argv[3], 0)
        cnt = int(sys.argv[4]) if len(sys.argv) > 4 else 400
        disasm(mo, addr, cnt)
    elif mode == 'disr':   # disassemble [start, end) ignoring ret
        disasm(mo, int(sys.argv[3], 0), end=int(sys.argv[4], 0))
    elif mode == 'syms':
        pat = sys.argv[3].lower()
        for a, n, t in mo.symbols:
            if pat in n.lower():
                print('%#012x %s' % (a, n))
