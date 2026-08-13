// HubDesc - fetch the *unfiltered* configuration descriptor and the HID report
// descriptor for a USB device by asking its parent hub directly (what usbview does).
// This bypasses usbccgp's per-interface filtering and needs no driver handle.
// Build: csc /out:HubDesc.exe HubDesc.cs
using System;
using System.Runtime.InteropServices;
using System.Text;

class HubDesc
{
    const uint GENERIC_WRITE = 0x40000000, FILE_SHARE_READ = 1, FILE_SHARE_WRITE = 2, OPEN_EXISTING = 3;
    const int DIGCF_PRESENT = 0x02, DIGCF_DEVICEINTERFACE = 0x10;
    static Guid GUID_DEVINTERFACE_USB_HUB = new Guid("f18a0e88-c30c-11d0-8815-00a0c906bed8");

    const int IOCTL_USB_GET_NODE_CONNECTION_INFORMATION_EX = 0x220448;
    const int IOCTL_USB_GET_DESCRIPTOR_FROM_NODE_CONNECTION = 0x220410;
    const int IOCTL_USB_GET_NODE_INFORMATION = 0x220408;
    // power-cycles the port: a software unplug/replug, which resets device firmware state
    const int IOCTL_USB_HUB_CYCLE_PORT = 0x220444;

    [DllImport("cfgmgr32.dll", CharSet = CharSet.Unicode)]
    static extern int CM_Locate_DevNodeW(out uint dn, string id, uint flags);
    [DllImport("cfgmgr32.dll")]
    static extern int CM_Get_Parent(out uint parent, uint dn, uint flags);
    [DllImport("cfgmgr32.dll")]
    static extern int CM_Query_And_Remove_SubTreeW(uint dn, IntPtr vetoType, IntPtr name, uint len, uint flags);
    [DllImport("cfgmgr32.dll")]
    static extern int CM_Reenumerate_DevNode(uint dn, uint flags);

    [StructLayout(LayoutKind.Sequential)]
    struct SP_DEVICE_INTERFACE_DATA
    { public int cbSize; public Guid g; public int Flags; public IntPtr Reserved; }

    [DllImport("setupapi.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern IntPtr SetupDiGetClassDevs(ref Guid g, IntPtr e, IntPtr h, int f);
    [DllImport("setupapi.dll", SetLastError = true)]
    static extern bool SetupDiEnumDeviceInterfaces(IntPtr s, IntPtr d, ref Guid g, int i, ref SP_DEVICE_INTERFACE_DATA a);
    [DllImport("setupapi.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern bool SetupDiGetDeviceInterfaceDetail(IntPtr s, ref SP_DEVICE_INTERFACE_DATA a, IntPtr det, int sz, ref int req, IntPtr dd);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern IntPtr CreateFile(string n, uint a, uint sh, IntPtr sec, uint c, uint f, IntPtr t);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool DeviceIoControl(IntPtr h, int code, IntPtr inBuf, int inSz, IntPtr outBuf, int outSz, out int ret, IntPtr ov);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);
    [DllImport("setupapi.dll")] static extern bool SetupDiDestroyDeviceInfoList(IntPtr s);

    /// Walk every hub, find the port the device is on, and power-cycle it.
    static bool CyclePort(ushort wantVid, ushort wantPid)
    {
        IntPtr set = SetupDiGetClassDevs(ref GUID_DEVINTERFACE_USB_HUB, IntPtr.Zero, IntPtr.Zero,
            DIGCF_PRESENT | DIGCF_DEVICEINTERFACE);
        var did = new SP_DEVICE_INTERFACE_DATA(); did.cbSize = Marshal.SizeOf(did);
        for (int hi = 0; SetupDiEnumDeviceInterfaces(set, IntPtr.Zero, ref GUID_DEVINTERFACE_USB_HUB, hi, ref did); hi++)
        {
            int need = 0;
            SetupDiGetDeviceInterfaceDetail(set, ref did, IntPtr.Zero, 0, ref need, IntPtr.Zero);
            IntPtr db = Marshal.AllocHGlobal(need);
            Marshal.WriteInt32(db, IntPtr.Size == 8 ? 8 : 6);
            string path = null;
            if (SetupDiGetDeviceInterfaceDetail(set, ref did, db, need, ref need, IntPtr.Zero))
                path = Marshal.PtrToStringUni((IntPtr)(db.ToInt64() + 4));
            Marshal.FreeHGlobal(db);
            if (path == null) continue;

            IntPtr hub = CreateFile(path, GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE,
                IntPtr.Zero, OPEN_EXISTING, 0, IntPtr.Zero);
            if (hub == (IntPtr)(-1)) continue;

            IntPtr ni = Marshal.AllocHGlobal(96);
            for (int i = 0; i < 96; i++) Marshal.WriteByte(ni, i, 0);
            int r; int ports = 0;
            if (DeviceIoControl(hub, IOCTL_USB_GET_NODE_INFORMATION, ni, 96, ni, 96, out r, IntPtr.Zero))
                ports = Marshal.ReadByte(ni, 4);
            Marshal.FreeHGlobal(ni);

            for (int port = 1; port <= ports; port++)
            {
                int sz = 512;
                IntPtr ci = Marshal.AllocHGlobal(sz);
                for (int i = 0; i < sz; i++) Marshal.WriteByte(ci, i, 0);
                Marshal.WriteInt32(ci, 0, port);
                bool ok = DeviceIoControl(hub, IOCTL_USB_GET_NODE_CONNECTION_INFORMATION_EX, ci, sz, ci, sz, out r, IntPtr.Zero);
                ushort vid = 0, pid = 0;
                if (ok)
                {
                    vid = (ushort)(Marshal.ReadByte(ci, 12) | (Marshal.ReadByte(ci, 13) << 8));
                    pid = (ushort)(Marshal.ReadByte(ci, 14) | (Marshal.ReadByte(ci, 15) << 8));
                }
                Marshal.FreeHGlobal(ci);
                if (!ok || vid != wantVid || pid != wantPid) continue;

                Console.WriteLine("  found on hub port {0}, cycling power...", port);
                IntPtr cp = Marshal.AllocHGlobal(8);
                Marshal.WriteInt32(cp, 0, port);
                Marshal.WriteInt32(cp, 4, 0);
                bool done = DeviceIoControl(hub, IOCTL_USB_HUB_CYCLE_PORT, cp, 8, cp, 8, out r, IntPtr.Zero);
                int err = Marshal.GetLastWin32Error();
                Marshal.FreeHGlobal(cp);
                CloseHandle(hub);
                SetupDiDestroyDeviceInfoList(set);
                if (done) { Console.WriteLine("  port cycled"); System.Threading.Thread.Sleep(3000); return true; }
                Console.WriteLine("  CYCLE_PORT failed err=" + err);
                return false;
            }
            CloseHandle(hub);
        }
        SetupDiDestroyDeviceInfoList(set);
        Console.WriteLine("  device not found on any hub");
        return false;
    }

    static void Dump(byte[] b, int n, string label)
    {
        Console.WriteLine("--- " + label + " (" + n + " bytes) ---");
        for (int i = 0; i < n; i += 16)
        {
            var sb = new StringBuilder(i.ToString("x4") + "  ");
            for (int j = 0; j < 16; j++) sb.Append(i + j < n ? b[i + j].ToString("x2") + " " : "   ");
            sb.Append(" |");
            for (int j = 0; j < 16 && i + j < n; j++) sb.Append(b[i + j] >= 32 && b[i + j] < 127 ? (char)b[i + j] : '.');
            Console.WriteLine(sb.ToString() + "|");
        }
        Console.Write("HEX:");
        for (int i = 0; i < n; i++) Console.Write(b[i].ToString("x2"));
        Console.WriteLine();
    }

    static byte[] GetDescriptor(IntPtr hub, int port, byte type, byte index, ushort lang, int len, byte bmRequest, ushort wIndexOverride)
    {
        int total = 12 + len;
        IntPtr buf = Marshal.AllocHGlobal(total);
        try
        {
            for (int i = 0; i < total; i++) Marshal.WriteByte(buf, i, 0);
            Marshal.WriteInt32(buf, 0, port);
            Marshal.WriteByte(buf, 4, bmRequest);              // 0x80 std/device, 0x81 std/interface
            Marshal.WriteByte(buf, 5, 0x06);                   // GET_DESCRIPTOR
            Marshal.WriteInt16(buf, 6, (short)((type << 8) | index));
            Marshal.WriteInt16(buf, 8, (short)(wIndexOverride != 0xFFFF ? wIndexOverride : lang));
            Marshal.WriteInt16(buf, 10, (short)len);
            int ret;
            if (!DeviceIoControl(hub, IOCTL_USB_GET_DESCRIPTOR_FROM_NODE_CONNECTION, buf, total, buf, total, out ret, IntPtr.Zero))
                return null;
            int dataLen = ret - 12;
            if (dataLen <= 0) return null;
            var outp = new byte[dataLen];
            Marshal.Copy((IntPtr)(buf.ToInt64() + 12), outp, 0, dataLen);
            return outp;
        }
        finally { Marshal.FreeHGlobal(buf); }
    }

    /// Software unplug/replug via Config Manager. Resets device firmware state without
    /// needing admin rights or physically touching the cable.
    static bool ReenumerateDevice(string instanceId)
    {
        uint dn, parent;
        int r = CM_Locate_DevNodeW(out dn, instanceId, 0);
        if (r != 0) { Console.WriteLine("CM_Locate_DevNode failed: " + r); return false; }
        if (CM_Get_Parent(out parent, dn, 0) != 0) { Console.WriteLine("CM_Get_Parent failed"); return false; }

        r = CM_Query_And_Remove_SubTreeW(dn, IntPtr.Zero, IntPtr.Zero, 0, 0);
        Console.WriteLine(r == 0 ? "  removed device node" : "  CM_Query_And_Remove_SubTree -> " + r);
        System.Threading.Thread.Sleep(700);

        r = CM_Reenumerate_DevNode(parent, 0);
        Console.WriteLine(r == 0 ? "  re-enumerated parent hub" : "  CM_Reenumerate_DevNode -> " + r);
        System.Threading.Thread.Sleep(2500);
        return true;
    }

    static int Main(string[] args)
    {
        ushort wantVid = 0x256f, wantPid = 0xc633;

        if (args.Length > 0 && args[0] == "reset")
        {
            // 1) try a real port power-cycle through the hub
            Console.WriteLine("resetting SpaceMouse Enterprise...");
            bool cycled = CyclePort(wantVid, wantPid);
            // 2) and a config-manager re-enumeration, which works even when the hub
            //    driver rejects CYCLE_PORT (it is unsupported on some xHCI stacks)
            if (!cycled)
            {
                Console.WriteLine("  CYCLE_PORT unavailable, falling back to re-enumeration");
                ReenumerateDevice(@"USB\VID_256F&PID_C633\5&1db6f086&0&8");
            }
            Console.WriteLine("done - give Windows a couple of seconds to re-enumerate.");
            return 0;
        }

        if (args.Length >= 2) { wantVid = Convert.ToUInt16(args[0], 16); wantPid = Convert.ToUInt16(args[1], 16); }

        IntPtr set = SetupDiGetClassDevs(ref GUID_DEVINTERFACE_USB_HUB, IntPtr.Zero, IntPtr.Zero,
            DIGCF_PRESENT | DIGCF_DEVICEINTERFACE);
        var did = new SP_DEVICE_INTERFACE_DATA(); did.cbSize = Marshal.SizeOf(did);
        for (int hi = 0; SetupDiEnumDeviceInterfaces(set, IntPtr.Zero, ref GUID_DEVINTERFACE_USB_HUB, hi, ref did); hi++)
        {
            int need = 0;
            SetupDiGetDeviceInterfaceDetail(set, ref did, IntPtr.Zero, 0, ref need, IntPtr.Zero);
            IntPtr db = Marshal.AllocHGlobal(need);
            Marshal.WriteInt32(db, IntPtr.Size == 8 ? 8 : 6);
            string path = null;
            if (SetupDiGetDeviceInterfaceDetail(set, ref did, db, need, ref need, IntPtr.Zero))
                path = Marshal.PtrToStringUni((IntPtr)(db.ToInt64() + 4));
            Marshal.FreeHGlobal(db);
            if (path == null) continue;

            IntPtr hub = CreateFile(path, GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE, IntPtr.Zero, OPEN_EXISTING, 0, IntPtr.Zero);
            if (hub == (IntPtr)(-1)) continue;

            // how many ports?
            IntPtr ni = Marshal.AllocHGlobal(96);
            for (int i = 0; i < 96; i++) Marshal.WriteByte(ni, i, 0);
            int r;
            int ports = 0;
            if (DeviceIoControl(hub, IOCTL_USB_GET_NODE_INFORMATION, ni, 96, ni, 96, out r, IntPtr.Zero))
                ports = Marshal.ReadByte(ni, 4);   // USB_HUB_DESCRIPTOR.bNumberOfPorts
            Marshal.FreeHGlobal(ni);

            for (int port = 1; port <= ports; port++)
            {
                int sz = 512;
                IntPtr ci = Marshal.AllocHGlobal(sz);
                for (int i = 0; i < sz; i++) Marshal.WriteByte(ci, i, 0);
                Marshal.WriteInt32(ci, 0, port);
                bool ok = DeviceIoControl(hub, IOCTL_USB_GET_NODE_CONNECTION_INFORMATION_EX, ci, sz, ci, sz, out r, IntPtr.Zero);
                ushort vid = 0, pid = 0;
                if (ok)
                {
                    vid = (ushort)(Marshal.ReadByte(ci, 4 + 8) | (Marshal.ReadByte(ci, 4 + 9) << 8));
                    pid = (ushort)(Marshal.ReadByte(ci, 4 + 10) | (Marshal.ReadByte(ci, 4 + 11) << 8));
                }
                Marshal.FreeHGlobal(ci);
                if (!ok || vid != wantVid || pid != wantPid) continue;

                Console.WriteLine("# found {0:x4}:{1:x4} on hub port {2}", vid, pid, port);
                Console.WriteLine("# hub: " + path);

                var dev = GetDescriptor(hub, port, 1, 0, 0, 18, 0x80, 0xFFFF);
                if (dev != null) Dump(dev, dev.Length, "DEVICE descriptor");

                // config: read header first to learn wTotalLength, then the whole thing
                var cfg9 = GetDescriptor(hub, port, 2, 0, 0, 9, 0x80, 0xFFFF);
                if (cfg9 != null && cfg9.Length >= 4)
                {
                    int totalLen = cfg9[2] | (cfg9[3] << 8);
                    var cfg = GetDescriptor(hub, port, 2, 0, 0, totalLen, 0x80, 0xFFFF);
                    if (cfg != null) Dump(cfg, cfg.Length, "CONFIGURATION descriptor (FULL, unfiltered)");
                }

                for (byte si = 1; si <= 3; si++)
                {
                    var s = GetDescriptor(hub, port, 3, si, 0x0409, 255, 0x80, 0xFFFF);
                    if (s != null && s.Length > 2)
                        Console.WriteLine("STRING[{0}] = \"{1}\"", si, Encoding.Unicode.GetString(s, 2, s.Length - 2));
                }

                // HID descriptors, per interface, via standard GET_DESCRIPTOR to the interface
                // HID report descriptor: length comes from the HID descriptor embedded in
                // the config descriptor above (wDescriptorLength). Ask for exactly that many.
                int[] tryLens = { 330, 512, 256, 128, 64 };
                for (ushort iface = 1; iface <= 1; iface++)
                {
                    foreach (int L in tryLens)
                    {
                        var rd = GetDescriptor(hub, port, 0x22, 0, 0, L, 0x81, iface);
                        if (rd != null && rd.Length > 2)
                        {
                            Dump(rd, rd.Length, "HID REPORT descriptor, interface " + iface + " (asked " + L + ")");
                            break;
                        }
                        Console.WriteLine("# report desc iface {0} len {1}: failed err={2}",
                            iface, L, Marshal.GetLastWin32Error());
                    }
                }
                CloseHandle(hub);
                return 0;
            }
            CloseHandle(hub);
        }
        Console.WriteLine("device {0:x4}:{1:x4} not found on any hub", wantVid, wantPid);
        return 1;
    }
}
