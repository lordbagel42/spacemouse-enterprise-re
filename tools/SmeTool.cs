// SmeTool - WinUSB probe/driver for SpaceMouse Enterprise vendor interface
// Build: csc /unsafe /out:SmeTool.exe SmeTool.cs
using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;

static class Native
{
    public const int DIGCF_PRESENT = 0x02, DIGCF_DEVICEINTERFACE = 0x10;
    public const uint GENERIC_READ = 0x80000000, GENERIC_WRITE = 0x40000000;
    public const uint FILE_SHARE_READ = 1, FILE_SHARE_WRITE = 2;
    public const uint OPEN_EXISTING = 3, FILE_FLAG_OVERLAPPED = 0x40000000;

    [StructLayout(LayoutKind.Sequential)]
    public struct SP_DEVICE_INTERFACE_DATA
    {
        public int cbSize; public Guid InterfaceClassGuid; public int Flags; public IntPtr Reserved;
    }

    [StructLayout(LayoutKind.Sequential, Pack = 1)]
    public struct WINUSB_SETUP_PACKET
    {
        public byte RequestType, Request; public ushort Value, Index, Length;
    }

    [StructLayout(LayoutKind.Sequential)]
    public struct USB_INTERFACE_DESCRIPTOR
    {
        public byte bLength, bDescriptorType, bInterfaceNumber, bAlternateSetting,
                    bNumEndpoints, bInterfaceClass, bInterfaceSubClass, bInterfaceProtocol, iInterface;
    }

    [StructLayout(LayoutKind.Sequential)]
    public struct WINUSB_PIPE_INFORMATION
    {
        public int PipeType; public byte PipeId; public ushort MaximumPacketSize; public byte Interval;
    }

    [DllImport("setupapi.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    public static extern IntPtr SetupDiGetClassDevs(ref Guid g, IntPtr enumerator, IntPtr hwnd, int flags);
    [DllImport("setupapi.dll", SetLastError = true)]
    public static extern bool SetupDiEnumDeviceInterfaces(IntPtr set, IntPtr devInfo, ref Guid g, int index, ref SP_DEVICE_INTERFACE_DATA data);
    [DllImport("setupapi.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    public static extern bool SetupDiGetDeviceInterfaceDetail(IntPtr set, ref SP_DEVICE_INTERFACE_DATA data,
        IntPtr detail, int detailSize, ref int required, IntPtr devInfoData);
    [DllImport("setupapi.dll")]
    public static extern bool SetupDiDestroyDeviceInfoList(IntPtr set);

    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    public static extern IntPtr CreateFile(string name, uint access, uint share, IntPtr sec,
        uint create, uint flags, IntPtr template);

    [DllImport("winusb.dll", SetLastError = true)]
    public static extern bool WinUsb_Initialize(IntPtr dev, out IntPtr h);
    [DllImport("winusb.dll", SetLastError = true)]
    public static extern bool WinUsb_Free(IntPtr h);
    [DllImport("winusb.dll", SetLastError = true)]
    public static extern bool WinUsb_GetDescriptor(IntPtr h, byte type, byte index, ushort lang,
        byte[] buf, int len, out int transferred);
    [DllImport("winusb.dll", SetLastError = true)]
    public static extern bool WinUsb_QueryInterfaceSettings(IntPtr h, byte alt, out USB_INTERFACE_DESCRIPTOR d);
    [DllImport("winusb.dll", SetLastError = true)]
    public static extern bool WinUsb_QueryPipe(IntPtr h, byte alt, byte index, out WINUSB_PIPE_INFORMATION info);
    [DllImport("winusb.dll", SetLastError = true)]
    public static extern bool WinUsb_ControlTransfer(IntPtr h, WINUSB_SETUP_PACKET pkt, byte[] buf,
        int len, out int transferred, IntPtr overlapped);
    [DllImport("winusb.dll", SetLastError = true)]
    public static extern bool WinUsb_WritePipe(IntPtr h, byte pipeId, byte[] buf, int len, out int transferred, IntPtr overlapped);
    [DllImport("winusb.dll", SetLastError = true)]
    public static extern bool WinUsb_ReadPipe(IntPtr h, byte pipeId, byte[] buf, int len, out int transferred, IntPtr overlapped);
    [DllImport("winusb.dll", SetLastError = true)]
    public static extern bool WinUsb_SetPipePolicy(IntPtr h, byte pipeId, uint policyType, int valueLen, ref uint value);
    [DllImport("winusb.dll", SetLastError = true)]
    public static extern bool WinUsb_GetAssociatedInterface(IntPtr h, byte index, out IntPtr assoc);
}

class Program
{
    static Guid GUID_SME = new Guid("{0519129B-586C-413b-AD97-714E914539AB}");

    static List<string> FindPaths(Guid g)
    {
        var result = new List<string>();
        IntPtr set = Native.SetupDiGetClassDevs(ref g, IntPtr.Zero, IntPtr.Zero,
            Native.DIGCF_PRESENT | Native.DIGCF_DEVICEINTERFACE);
        if (set == (IntPtr)(-1)) return result;
        var did = new Native.SP_DEVICE_INTERFACE_DATA();
        did.cbSize = Marshal.SizeOf(did);
        for (int i = 0; Native.SetupDiEnumDeviceInterfaces(set, IntPtr.Zero, ref g, i, ref did); i++)
        {
            int need = 0;
            Native.SetupDiGetDeviceInterfaceDetail(set, ref did, IntPtr.Zero, 0, ref need, IntPtr.Zero);
            IntPtr buf = Marshal.AllocHGlobal(need);
            // SP_DEVICE_INTERFACE_DETAIL_DATA_W: cbSize (4) + DevicePath (offset 4)
            Marshal.WriteInt32(buf, IntPtr.Size == 8 ? 8 : 6);
            if (Native.SetupDiGetDeviceInterfaceDetail(set, ref did, buf, need, ref need, IntPtr.Zero))
                result.Add(Marshal.PtrToStringUni((IntPtr)(buf.ToInt64() + 4)));
            Marshal.FreeHGlobal(buf);
        }
        Native.SetupDiDestroyDeviceInfoList(set);
        return result;
    }

    static string Hex(byte[] b, int n)
    {
        var sb = new StringBuilder();
        for (int i = 0; i < n; i++) { if (i > 0 && i % 16 == 0) sb.Append('\n'); sb.Append(b[i].ToString("x2")); sb.Append(' '); }
        return sb.ToString();
    }

    static void HexDump(byte[] b, int n, string label)
    {
        Console.WriteLine("--- " + label + " (" + n + " bytes) ---");
        for (int i = 0; i < n; i += 16)
        {
            var sb = new StringBuilder();
            sb.Append(i.ToString("x4")).Append("  ");
            for (int j = 0; j < 16; j++)
                sb.Append(i + j < n ? b[i + j].ToString("x2") + " " : "   ");
            sb.Append(" |");
            for (int j = 0; j < 16 && i + j < n; j++)
            {
                byte c = b[i + j];
                sb.Append(c >= 32 && c < 127 ? (char)c : '.');
            }
            sb.Append('|');
            Console.WriteLine(sb.ToString());
        }
    }

    static byte[] ParseHex(string s)
    {
        s = s.Replace(" ", "").Replace(",", "").Replace("0x", "");
        var b = new byte[s.Length / 2];
        for (int i = 0; i < b.Length; i++) b[i] = byte.Parse(s.Substring(i * 2, 2), NumberStyles.HexNumber);
        return b;
    }

    static ushort U16(string s)
    {
        if (s.StartsWith("0x")) return ushort.Parse(s.Substring(2), NumberStyles.HexNumber);
        return ushort.Parse(s);
    }
    static byte U8(string s)
    {
        if (s.StartsWith("0x")) return byte.Parse(s.Substring(2), NumberStyles.HexNumber);
        return byte.Parse(s);
    }

    static IntPtr hDev = IntPtr.Zero, hWin = IntPtr.Zero;

    static bool Open()
    {
        var paths = FindPaths(GUID_SME);
        if (paths.Count == 0) { Console.WriteLine("ERROR: no device interface found for GUID " + GUID_SME); return false; }
        Console.WriteLine("# device path: " + paths[0]);
        hDev = Native.CreateFile(paths[0], Native.GENERIC_READ | Native.GENERIC_WRITE,
            Native.FILE_SHARE_READ | Native.FILE_SHARE_WRITE, IntPtr.Zero,
            Native.OPEN_EXISTING, Native.FILE_FLAG_OVERLAPPED, IntPtr.Zero);
        if (hDev == (IntPtr)(-1)) { Console.WriteLine("ERROR: CreateFile failed " + Marshal.GetLastWin32Error()); return false; }
        if (!Native.WinUsb_Initialize(hDev, out hWin)) { Console.WriteLine("ERROR: WinUsb_Initialize failed " + Marshal.GetLastWin32Error()); return false; }
        return true;
    }

    static void DumpDescriptors()
    {
        byte[] buf = new byte[4096];
        int n;
        // device
        if (Native.WinUsb_GetDescriptor(hWin, 1, 0, 0, buf, buf.Length, out n)) HexDump(buf, n, "DEVICE descriptor");
        else Console.WriteLine("device desc failed " + Marshal.GetLastWin32Error());
        // config (full)
        if (Native.WinUsb_GetDescriptor(hWin, 2, 0, 0, buf, buf.Length, out n)) HexDump(buf, n, "CONFIGURATION descriptor (full)");
        else Console.WriteLine("config desc failed " + Marshal.GetLastWin32Error());
        // string descriptors
        for (byte i = 0; i < 8; i++)
        {
            if (Native.WinUsb_GetDescriptor(hWin, 3, i, 0x0409, buf, buf.Length, out n) && n > 2)
            {
                string s = Encoding.Unicode.GetString(buf, 2, n - 2);
                Console.WriteLine("STRING[" + i + "] = \"" + s + "\"");
            }
        }
        // BOS
        if (Native.WinUsb_GetDescriptor(hWin, 15, 0, 0, buf, buf.Length, out n)) HexDump(buf, n, "BOS descriptor");
        // interface settings + pipes on THIS interface
        Native.USB_INTERFACE_DESCRIPTOR id;
        for (byte alt = 0; alt < 4; alt++)
        {
            if (!Native.WinUsb_QueryInterfaceSettings(hWin, alt, out id)) break;
            Console.WriteLine(string.Format(
                "INTERFACE alt={0} num={1} nEP={2} class={3:x2} sub={4:x2} proto={5:x2}",
                alt, id.bInterfaceNumber, id.bNumEndpoints, id.bInterfaceClass, id.bInterfaceSubClass, id.bInterfaceProtocol));
            for (byte p = 0; p < id.bNumEndpoints; p++)
            {
                Native.WINUSB_PIPE_INFORMATION pi;
                if (Native.WinUsb_QueryPipe(hWin, alt, p, out pi))
                    Console.WriteLine(string.Format("   PIPE idx={0} id=0x{1:x2} type={2} maxPacket={3} interval={4}",
                        p, pi.PipeId, pi.PipeType, pi.MaximumPacketSize, pi.Interval));
            }
        }
        // HID report descriptor of interface 1 (via device-wide control request)
        for (ushort iface = 0; iface <= 1; iface++)
        {
            var pkt = new Native.WINUSB_SETUP_PACKET
            {
                RequestType = 0x81,      // IN, standard, interface
                Request = 0x06,          // GET_DESCRIPTOR
                Value = 0x2200,          // HID REPORT descriptor, index 0
                Index = iface,
                Length = 4096
            };
            if (Native.WinUsb_ControlTransfer(hWin, pkt, buf, 4096, out n, IntPtr.Zero) && n > 0)
                HexDump(buf, n, "HID REPORT descriptor (interface " + iface + ")");
            else
                Console.WriteLine("HID report desc iface " + iface + " failed " + Marshal.GetLastWin32Error());
            // HID descriptor itself
            pkt.Value = 0x2100; pkt.Length = 64;
            if (Native.WinUsb_ControlTransfer(hWin, pkt, buf, 64, out n, IntPtr.Zero) && n > 0)
                HexDump(buf, n, "HID descriptor (interface " + iface + ")");
        }
    }

    static int Main(string[] args)
    {
        if (args.Length == 0)
        {
            Console.WriteLine("usage: SmeTool desc");
            Console.WriteLine("       SmeTool ctrl <bmRequestType> <bRequest> <wValue> <wIndex> <inLen|=hexdata>");
            Console.WriteLine("       SmeTool write <pipeId> <hexdata|@file>");
            Console.WriteLine("       SmeTool read <pipeId> <len> [timeoutMs]");
            return 1;
        }
        if (!Open()) return 2;
        try
        {
            switch (args[0])
            {
                case "desc": DumpDescriptors(); break;

                case "ctrl":
                {
                    byte rt = U8(args[1]), rq = U8(args[2]);
                    ushort wv = U16(args[3]), wi = U16(args[4]);
                    byte[] buf; int len;
                    if (args[5].StartsWith("="))
                    {
                        buf = ParseHex(args[5].Substring(1)); len = buf.Length;
                    }
                    else { len = int.Parse(args[5]); buf = new byte[Math.Max(len, 1)]; }
                    var pkt = new Native.WINUSB_SETUP_PACKET { RequestType = rt, Request = rq, Value = wv, Index = wi, Length = (ushort)len };
                    int n;
                    bool ok = Native.WinUsb_ControlTransfer(hWin, pkt, buf, len, out n, IntPtr.Zero);
                    if (!ok) { Console.WriteLine("CTRL FAIL err=" + Marshal.GetLastWin32Error()); return 3; }
                    Console.WriteLine("CTRL OK transferred=" + n);
                    if ((rt & 0x80) != 0) HexDump(buf, n, "IN data");
                    break;
                }

                case "write":
                {
                    byte pid = U8(args[1]);
                    byte[] data = args[2].StartsWith("@") ? File.ReadAllBytes(args[2].Substring(1)) : ParseHex(args[2]);
                    int n;
                    bool ok = Native.WinUsb_WritePipe(hWin, pid, data, data.Length, out n, IntPtr.Zero);
                    Console.WriteLine(ok ? "WRITE OK " + n + "/" + data.Length : "WRITE FAIL err=" + Marshal.GetLastWin32Error());
                    break;
                }

                case "read":
                {
                    byte pid = U8(args[1]);
                    int len = int.Parse(args[2]);
                    if (args.Length > 3)
                    {
                        uint t = uint.Parse(args[3]);
                        Native.WinUsb_SetPipePolicy(hWin, pid, 0x03 /*PIPE_TRANSFER_TIMEOUT*/, 4, ref t);
                    }
                    byte[] buf = new byte[len];
                    int n;
                    bool ok = Native.WinUsb_ReadPipe(hWin, pid, buf, len, out n, IntPtr.Zero);
                    if (!ok) { Console.WriteLine("READ FAIL err=" + Marshal.GetLastWin32Error()); return 3; }
                    HexDump(buf, n, "READ pipe 0x" + pid.ToString("x2"));
                    break;
                }
            }
        }
        finally
        {
            if (hWin != IntPtr.Zero) Native.WinUsb_Free(hWin);
        }
        return 0;
    }
}
