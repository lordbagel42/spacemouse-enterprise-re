#!/usr/bin/env python3
"""Extract an ODC (070707) cpio archive without needing cpio(1)."""
import os, sys, stat

def main(src, dest):
    data = open(src, 'rb').read()
    off = 0
    n = 0
    while off + 76 <= len(data):
        if data[off:off+6] != b'070707':
            print(f'bad magic at {off}: {data[off:off+6]!r}', file=sys.stderr)
            break
        def o(pos, ln):
            return int(data[off+pos:off+pos+ln], 8)
        mode     = o(18, 6)
        namesize = o(59, 6)
        filesize = o(65, 11)
        off += 76
        name = data[off:off+namesize-1].decode('utf-8', 'replace')
        off += namesize
        body = data[off:off+filesize]
        off += filesize
        if name == 'TRAILER!!!':
            break
        # names are like "./usr/..." relative
        rel = name.lstrip('./')
        if not rel:
            continue
        out = os.path.join(dest, rel)
        ftype = stat.S_IFMT(mode)
        if ftype == stat.S_IFDIR:
            os.makedirs(out, exist_ok=True)
        elif ftype == stat.S_IFLNK:
            os.makedirs(os.path.dirname(out), exist_ok=True)
            # record symlink target as a text file (WSL->NTFS symlinks are unreliable)
            with open(out + '.symlink', 'w') as f:
                f.write(body.decode('utf-8', 'replace'))
        elif ftype == stat.S_IFREG:
            os.makedirs(os.path.dirname(out), exist_ok=True)
            with open(out, 'wb') as f:
                f.write(body)
            n += 1
        # skip fifos/devices
    print(f'extracted {n} regular files')

if __name__ == '__main__':
    main(sys.argv[1], sys.argv[2])
