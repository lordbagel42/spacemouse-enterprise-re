// HidInfo - enumerate the SpaceMouse Enterprise HID collections, dump the parsed
// report structure, read live input reports, and probe feature/output reports.
// Build: csc /out:HidInfo.exe HidInfo.cs
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;

class HidInfo
{
    const uint GENERIC_READ = 0x80000000, GENERIC_WRITE = 0x40000000;
    const uint FILE_SHARE_READ = 1, FILE_SHARE_WRITE = 2, OPEN_EXISTING = 3;
    const int DIGCF_PRESENT = 0x02, DIGCF_DEVICEINTERFACE = 0x10;
    static Guid GUID_HID = new Guid("4D1E55B2-F16F-11CF-88CB-001111000030");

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
    static extern bool ReadFile(IntPtr h, byte[] b, int n, out int read, IntPtr ov);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool WriteFile(IntPtr h, byte[] b, int n, out int written, IntPtr ov);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);

    [DllImport("hid.dll", SetLastError = true)] static extern bool HidD_GetAttributes(IntPtr h, byte[] attr);
    [DllImport("hid.dll", SetLastError = true)] static extern bool HidD_GetPreparsedData(IntPtr h, out IntPtr pp);
    [DllImport("hid.dll")] static extern bool HidD_FreePreparsedData(IntPtr pp);
    [DllImport("hid.dll", SetLastError = true)] static extern int HidP_GetCaps(IntPtr pp, byte[] caps);
    [DllImport("hid.dll", SetLastError = true)] static extern int HidP_GetButtonCaps(int type, byte[] caps, ref ushort len, IntPtr pp);
    [DllImport("hid.dll", SetLastError = true)] static extern int HidP_GetValueCaps(int type, byte[] caps, ref ushort len, IntPtr pp);
    [DllImport("hid.dll", SetLastError = true)] static extern int HidP_GetLinkCollectionNodes(byte[] nodes, ref uint len, IntPtr pp);
    [DllImport("hid.dll", CharSet = CharSet.Unicode)] static extern bool HidD_GetProductString(IntPtr h, byte[] b, int n);
    [DllImport("hid.dll", CharSet = CharSet.Unicode)] static extern bool HidD_GetManufacturerString(IntPtr h, byte[] b, int n);
    [DllImport("hid.dll", CharSet = CharSet.Unicode)] static extern bool HidD_GetSerialNumberString(IntPtr h, byte[] b, int n);
    [DllImport("hid.dll", SetLastError = true)] static extern bool HidD_GetFeature(IntPtr h, byte[] b, int n);
    [DllImport("hid.dll", SetLastError = true)] static extern bool HidD_SetFeature(IntPtr h, byte[] b, int n);
    [DllImport("hid.dll", SetLastError = true)] static extern bool HidD_GetInputReport(IntPtr h, byte[] b, int n);
    [DllImport("hid.dll", SetLastError = true)] static extern bool HidD_SetOutputReport(IntPtr h, byte[] b, int n);
    [DllImport("hid.dll")] static extern bool HidD_SetNumInputBuffers(IntPtr h, int n);

    const int CAPS_SIZE = 64, ITEM = 72;
    static ushort U16(byte[] b, int o) { return (ushort)(b[o] | (b[o + 1] << 8)); }
    static int I32(byte[] b, int o) { return b[o] | (b[o + 1] << 8) | (b[o + 2] << 16) | (b[o + 3] << 24); }

    static string UsagePageName(ushort p)
    {
        switch (p)
        {
            case 0x01: return "Generic Desktop";
            case 0x02: return "Simulation";
            case 0x06: return "Generic Device";
            case 0x07: return "Keyboard/Keypad";
            case 0x08: return "LED";
            case 0x09: return "Button";
            case 0x0C: return "Consumer";
            case 0x0D: return "Digitizer";
            default: return p >= 0xFF00 ? "Vendor-defined" : "page 0x" + p.ToString("x2");
        }
    }
    static string UsageName(ushort page, ushort u)
    {
        if (page == 0x01)
            switch (u)
            {
                case 0x01: return "Pointer"; case 0x02: return "Mouse"; case 0x04: return "Joystick";
                case 0x05: return "Game Pad"; case 0x06: return "Keyboard"; case 0x08: return "Multi-axis Controller";
                case 0x30: return "X"; case 0x31: return "Y"; case 0x32: return "Z";
                case 0x33: return "Rx"; case 0x34: return "Ry"; case 0x35: return "Rz";
                case 0x36: return "Slider"; case 0x38: return "Wheel";
                case 0x3C: return "Motion Wakeup"; case 0x80: return "System Control";
            }
        return "0x" + u.ToString("x2");
    }

    static void DumpCaps(string label, int type, IntPtr pp, byte[] caps)
    {
        // HIDP_CAPS ushort indices: 23/24 input btn/val, 26/27 output, 29/30 feature
        ushort nb = type == 0 ? U16(caps, 2 * 23) : type == 1 ? U16(caps, 2 * 26) : U16(caps, 2 * 29);
        ushort nv = type == 0 ? U16(caps, 2 * 24) : type == 1 ? U16(caps, 2 * 27) : U16(caps, 2 * 30);
        if (nb == 0 && nv == 0) return;
        Console.WriteLine("  [{0}] buttonCaps={1} valueCaps={2}", label.Trim(), nb, nv);
        if (nb > 0)
        {
            var buf = new byte[ITEM * nb]; ushort len = nb;
            if (HidP_GetButtonCaps(type, buf, ref len, pp) == 0x00110000)
                for (int i = 0; i < len; i++)
                {
                    int o = i * ITEM;
                    ushort page = U16(buf, o); byte rid = buf[o + 2];
                    bool isRange = buf[o + 12] != 0;
                    ushort bf = U16(buf, o + 4);
                    if (isRange)
                        Console.WriteLine("  {0} BUTTONS  reportId=0x{1:x2} page=0x{2:x2} ({3}) usages 0x{4:x2}..0x{5:x2}  count={6}  dataIndex {7}..{8}  bitField=0x{9:x2}",
                            label, rid, page, UsagePageName(page), U16(buf, o + 56), U16(buf, o + 58),
                            U16(buf, o + 58) - U16(buf, o + 56) + 1, U16(buf, o + 68), U16(buf, o + 70), bf);
                    else
                        Console.WriteLine("  {0} BUTTON   reportId=0x{1:x2} page=0x{2:x2} ({3}) usage 0x{4:x2}  dataIndex {5}  bitField=0x{6:x2}",
                            label, rid, page, UsagePageName(page), U16(buf, o + 56), U16(buf, o + 68), bf);
                }
        }
        if (nv > 0)
        {
            var buf = new byte[ITEM * nv]; ushort len = nv;
            if (HidP_GetValueCaps(type, buf, ref len, pp) == 0x00110000)
                for (int i = 0; i < len; i++)
                {
                    int o = i * ITEM;
                    ushort page = U16(buf, o); byte rid = buf[o + 2];
                    bool isRange = buf[o + 12] != 0;
                    ushort bitSize = U16(buf, o + 18), rptCount = U16(buf, o + 20);
                    int lmin = I32(buf, o + 40), lmax = I32(buf, o + 44);
                    int pmin = I32(buf, o + 48), pmax = I32(buf, o + 52);
                    bool isAbs = buf[o + 15] != 0;
                    string usg = isRange
                        ? string.Format("usages 0x{0:x2}..0x{1:x2}", U16(buf, o + 56), U16(buf, o + 58))
                        : string.Format("usage 0x{0:x2} ({1})", U16(buf, o + 56), UsageName(page, U16(buf, o + 56)));
                    Console.WriteLine("  {0} VALUE    reportId=0x{1:x2} page=0x{2:x2} ({3}) {4}  bitSize={5} count={6} logical[{7}..{8}] physical[{9}..{10}] {11}",
                        label, rid, page, UsagePageName(page), usg, bitSize, rptCount, lmin, lmax, pmin, pmax,
                        isAbs ? "absolute" : "RELATIVE");
                }
        }
    }

    static List<string> Paths()
    {
        var r = new List<string>();
        IntPtr set = SetupDiGetClassDevs(ref GUID_HID, IntPtr.Zero, IntPtr.Zero, DIGCF_PRESENT | DIGCF_DEVICEINTERFACE);
        var d = new SP_DEVICE_INTERFACE_DATA(); d.cbSize = Marshal.SizeOf(d);
        for (int i = 0; SetupDiEnumDeviceInterfaces(set, IntPtr.Zero, ref GUID_HID, i, ref d); i++)
        {
            int need = 0;
            SetupDiGetDeviceInterfaceDetail(set, ref d, IntPtr.Zero, 0, ref need, IntPtr.Zero);
            IntPtr b = Marshal.AllocHGlobal(need);
            Marshal.WriteInt32(b, IntPtr.Size == 8 ? 8 : 6);
            if (SetupDiGetDeviceInterfaceDetail(set, ref d, b, need, ref need, IntPtr.Zero))
                r.Add(Marshal.PtrToStringUni((IntPtr)(b.ToInt64() + 4)));
            Marshal.FreeHGlobal(b);
        }
        return r;
    }

    static IntPtr OpenPath(string p, bool write)
    {
        return CreateFile(p, GENERIC_READ | (write ? GENERIC_WRITE : 0),
            FILE_SHARE_READ | FILE_SHARE_WRITE, IntPtr.Zero, OPEN_EXISTING, 0, IntPtr.Zero);
    }

    static string Str(Func<IntPtr, byte[], int, bool> f, IntPtr h)
    {
        var b = new byte[512];
        try { if (f(h, b, b.Length)) return Encoding.Unicode.GetString(b).TrimEnd('\0'); } catch { }
        return "";
    }

    static int Main(string[] args)
    {
        ushort vid = 0x256f, pid = 0xc633;
        string cmd = args.Length > 0 ? args[0] : "list";

        var matches = new List<string>();
        foreach (var p in Paths())
        {
            IntPtr h = OpenPath(p, false);
            if (h == (IntPtr)(-1)) continue;
            var attr = new byte[12];
            attr[0] = 12;
            if (HidD_GetAttributes(h, attr) && U16(attr, 4) == vid && U16(attr, 6) == pid)
                matches.Add(p);
            CloseHandle(h);
        }
        if (matches.Count == 0) { Console.WriteLine("no HID collection for {0:x4}:{1:x4}", vid, pid); return 1; }

        if (cmd == "list")
        {
            Console.WriteLine("# {0} HID collection(s) for {1:x4}:{2:x4}\n", matches.Count, vid, pid);
            foreach (var p in matches)
            {
                IntPtr h = OpenPath(p, false);
                if (h == (IntPtr)(-1)) { Console.WriteLine("PATH " + p + "  (cannot open)"); continue; }
                Console.WriteLine("PATH " + p);
                Console.WriteLine("  manufacturer=\"{0}\" product=\"{1}\" serial=\"{2}\"",
                    Str(HidD_GetManufacturerString, h), Str(HidD_GetProductString, h), Str(HidD_GetSerialNumberString, h));
                var attr = new byte[12]; attr[0] = 12; HidD_GetAttributes(h, attr);
                Console.WriteLine("  vid=0x{0:x4} pid=0x{1:x4} version=0x{2:x4}", U16(attr, 4), U16(attr, 6), U16(attr, 8));
                IntPtr pp;
                if (HidD_GetPreparsedData(h, out pp))
                {
                    var caps = new byte[CAPS_SIZE];
                    if (HidP_GetCaps(pp, caps) == 0x00110000)
                    {
                        Console.WriteLine("  topLevel usagePage=0x{0:x2} ({1}) usage=0x{2:x2} ({3})",
                            U16(caps, 2), UsagePageName(U16(caps, 2)), U16(caps, 0), UsageName(U16(caps, 2), U16(caps, 0)));
                        Console.WriteLine("  reportLengths: input={0} output={1} feature={2}  (incl. 1-byte report ID)",
                            U16(caps, 4), U16(caps, 6), U16(caps, 8));
                        DumpCaps("IN ", 0, pp, caps);
                        DumpCaps("OUT", 1, pp, caps);
                        DumpCaps("FEA", 2, pp, caps);
                    }
                    HidD_FreePreparsedData(pp);
                }
                Console.WriteLine();
                CloseHandle(h);
            }
            return 0;
        }

        if (cmd == "read")
        {
            int count = args.Length > 1 ? int.Parse(args[1]) : 20;
            // pick the collection with the largest input report (the motion collection)
            string best = null; int bestLen = 0;
            foreach (var p in matches)
            {
                IntPtr h = OpenPath(p, false);
                if (h == (IntPtr)(-1)) continue;
                IntPtr pp;
                if (HidD_GetPreparsedData(h, out pp))
                {
                    var caps = new byte[CAPS_SIZE];
                    if (HidP_GetCaps(pp, caps) == 0x00110000 && U16(caps, 4) > bestLen)
                    { bestLen = U16(caps, 4); best = p; }
                    HidD_FreePreparsedData(pp);
                }
                CloseHandle(h);
            }
            if (best == null) { Console.WriteLine("no readable collection"); return 1; }
            Console.WriteLine("# reading {0} reports of {1} bytes from\n# {2}", count, bestLen, best);
            IntPtr rh = OpenPath(best, false);
            HidD_SetNumInputBuffers(rh, 64);
            bool buttonsOnly = args.Length > 2 && args[2] == "buttons";
            var buf = new byte[bestLen];
            int shown = 0;
            for (int i = 0; i < count && shown < count; i++)
            {
                int n;
                if (!ReadFile(rh, buf, buf.Length, out n, IntPtr.Zero))
                { Console.WriteLine("ReadFile failed " + Marshal.GetLastWin32Error()); break; }
                if (buttonsOnly && buf[0] == 0x01) { i--; continue; }   // skip the motion stream
                shown++;
                var sb = new StringBuilder();
                sb.Append(DateTime.Now.ToString("HH:mm:ss.fff")).Append("  n=").Append(n).Append("  ");
                for (int j = 0; j < n; j++) sb.Append(buf[j].ToString("x2")).Append(' ');
                if (buf[0] == 0x03)
                {
                    // 31 buttons, Button page usages 1..31, LSB-first over bytes 1..4
                    uint bits = (uint)(buf[1] | (buf[2] << 8) | (buf[3] << 16) | (buf[4] << 24));
                    sb.Append("  buttons:");
                    if (bits == 0) sb.Append(" <all released>");
                    for (int b = 0; b < 31; b++) if ((bits & (1u << b)) != 0) sb.Append(" #" + (b + 1));
                }
                Console.WriteLine(sb.ToString());
            }
            CloseHandle(rh);
            return 0;
        }

        if (cmd == "probe")
        {
            // sweep feature report IDs on every collection
            foreach (var p in matches)
            {
                IntPtr h = OpenPath(p, true);
                if (h == (IntPtr)(-1)) h = OpenPath(p, false);
                if (h == (IntPtr)(-1)) continue;
                IntPtr pp; int flen = 0, ilen = 0;
                if (HidD_GetPreparsedData(h, out pp))
                {
                    var caps = new byte[CAPS_SIZE];
                    if (HidP_GetCaps(pp, caps) == 0x00110000) { flen = U16(caps, 8); ilen = U16(caps, 4); }
                    HidD_FreePreparsedData(pp);
                }
                Console.WriteLine("PATH {0}\n  featureLen={1} inputLen={2}", p, flen, ilen);
                if (flen > 0)
                    for (int id = 1; id <= 255; id++)
                    {
                        var b = new byte[flen];
                        b[0] = (byte)id;
                        if (HidD_GetFeature(h, b, flen))
                        {
                            var sb = new StringBuilder("  FEATURE 0x" + id.ToString("x2") + " =");
                            for (int j = 0; j < flen; j++) sb.Append(' ').Append(b[j].ToString("x2"));
                            Console.WriteLine(sb.ToString());
                        }
                    }
                CloseHandle(h);
            }
            return 0;
        }

        if (cmd == "feature" || cmd == "setfeature" || cmd == "output")
        {
            // args: <cmd> <collectionIndex> <hexbytes>
            int idx = int.Parse(args[1]);
            IntPtr h = OpenPath(matches[idx], true);
            if (h == (IntPtr)(-1)) { Console.WriteLine("open failed " + Marshal.GetLastWin32Error()); return 1; }
            string hex = args[2].Replace(" ", "");
            var data = new byte[hex.Length / 2];
            for (int i = 0; i < data.Length; i++) data[i] = Convert.ToByte(hex.Substring(i * 2, 2), 16);
            bool ok;
            if (cmd == "feature")
            {
                ok = HidD_GetFeature(h, data, data.Length);
                if (ok) { Console.Write("GET FEATURE ="); foreach (var x in data) Console.Write(" " + x.ToString("x2")); Console.WriteLine(); }
            }
            else if (cmd == "setfeature") ok = HidD_SetFeature(h, data, data.Length);
            else ok = HidD_SetOutputReport(h, data, data.Length);
            if (!ok) Console.WriteLine(cmd + " failed err=" + Marshal.GetLastWin32Error());
            else Console.WriteLine(cmd + " OK");
            CloseHandle(h);
            return ok ? 0 : 1;
        }

        Console.WriteLine("usage: HidInfo [list|read <n>|probe|feature <idx> <hex>|setfeature <idx> <hex>|output <idx> <hex>]");
        return 1;
    }
}
