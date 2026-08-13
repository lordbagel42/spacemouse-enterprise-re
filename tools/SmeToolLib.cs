// Shared WinUSB access layer for the SpaceMouse Enterprise vendor interface.
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;

static class W
{
    public const int DIGCF_PRESENT = 0x02, DIGCF_DEVICEINTERFACE = 0x10;
    public const uint GENERIC_READ = 0x80000000, GENERIC_WRITE = 0x40000000;
    public const uint FILE_SHARE_READ = 1, FILE_SHARE_WRITE = 2;
    public const uint OPEN_EXISTING = 3, FILE_FLAG_OVERLAPPED = 0x40000000;

    [StructLayout(LayoutKind.Sequential)]
    public struct SP_DEVICE_INTERFACE_DATA
    { public int cbSize; public Guid InterfaceClassGuid; public int Flags; public IntPtr Reserved; }

    [StructLayout(LayoutKind.Sequential, Pack = 1)]
    public struct SETUP
    { public byte RequestType, Request; public ushort Value, Index, Length; }

    [DllImport("setupapi.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    public static extern IntPtr SetupDiGetClassDevs(ref Guid g, IntPtr e, IntPtr h, int f);
    [DllImport("setupapi.dll", SetLastError = true)]
    public static extern bool SetupDiEnumDeviceInterfaces(IntPtr s, IntPtr d, ref Guid g, int i, ref SP_DEVICE_INTERFACE_DATA a);
    [DllImport("setupapi.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    public static extern bool SetupDiGetDeviceInterfaceDetail(IntPtr s, ref SP_DEVICE_INTERFACE_DATA a, IntPtr det, int sz, ref int req, IntPtr dd);
    [DllImport("setupapi.dll")]
    public static extern bool SetupDiDestroyDeviceInfoList(IntPtr s);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    public static extern IntPtr CreateFile(string n, uint a, uint sh, IntPtr sec, uint c, uint f, IntPtr t);
    [DllImport("kernel32.dll", SetLastError = true)]
    public static extern bool CloseHandle(IntPtr h);
    [DllImport("winusb.dll", SetLastError = true)]
    public static extern bool WinUsb_Initialize(IntPtr d, out IntPtr h);
    [DllImport("winusb.dll", SetLastError = true)]
    public static extern bool WinUsb_Free(IntPtr h);
    [DllImport("winusb.dll", SetLastError = true)]
    public static extern bool WinUsb_ControlTransfer(IntPtr h, SETUP p, byte[] b, int l, out int t, IntPtr o);
    [DllImport("winusb.dll", SetLastError = true)]
    public static extern bool WinUsb_WritePipe(IntPtr h, byte id, byte[] b, int l, out int t, IntPtr o);
    [DllImport("winusb.dll", SetLastError = true)]
    public static extern bool WinUsb_ReadPipe(IntPtr h, byte id, byte[] b, int l, out int t, IntPtr o);
    [DllImport("winusb.dll", SetLastError = true)]
    public static extern bool WinUsb_SetPipePolicy(IntPtr h, byte id, uint type, int len, ref uint val);
    [DllImport("winusb.dll", SetLastError = true)]
    public static extern bool WinUsb_FlushPipe(IntPtr h, byte id);
    [DllImport("winusb.dll", SetLastError = true)]
    public static extern bool WinUsb_ResetPipe(IntPtr h, byte id);
    [DllImport("winusb.dll", SetLastError = true)]
    public static extern bool WinUsb_AbortPipe(IntPtr h, byte id);
}

static class Usb
{
    public static Guid GUID = new Guid("{0519129B-586C-413b-AD97-714E914539AB}");
    static IntPtr hDev = IntPtr.Zero, hWin = IntPtr.Zero;

    public static List<string> FindPaths(Guid g)
    {
        var r = new List<string>();
        IntPtr set = W.SetupDiGetClassDevs(ref g, IntPtr.Zero, IntPtr.Zero, W.DIGCF_PRESENT | W.DIGCF_DEVICEINTERFACE);
        if (set == (IntPtr)(-1)) return r;
        var d = new W.SP_DEVICE_INTERFACE_DATA(); d.cbSize = Marshal.SizeOf(d);
        for (int i = 0; W.SetupDiEnumDeviceInterfaces(set, IntPtr.Zero, ref g, i, ref d); i++)
        {
            int need = 0;
            W.SetupDiGetDeviceInterfaceDetail(set, ref d, IntPtr.Zero, 0, ref need, IntPtr.Zero);
            IntPtr buf = Marshal.AllocHGlobal(need);
            Marshal.WriteInt32(buf, IntPtr.Size == 8 ? 8 : 6);
            if (W.SetupDiGetDeviceInterfaceDetail(set, ref d, buf, need, ref need, IntPtr.Zero))
                r.Add(Marshal.PtrToStringUni((IntPtr)(buf.ToInt64() + 4)));
            Marshal.FreeHGlobal(buf);
        }
        W.SetupDiDestroyDeviceInfoList(set);
        return r;
    }

    public static bool Open()
    {
        var p = FindPaths(GUID);
        if (p.Count == 0) { Console.WriteLine("ERROR: SpaceMouse Enterprise vendor interface not found"); return false; }
        hDev = W.CreateFile(p[0], W.GENERIC_READ | W.GENERIC_WRITE,
            W.FILE_SHARE_READ | W.FILE_SHARE_WRITE, IntPtr.Zero, W.OPEN_EXISTING, W.FILE_FLAG_OVERLAPPED, IntPtr.Zero);
        if (hDev == (IntPtr)(-1))
        {
            int e = Marshal.GetLastWin32Error();
            Console.WriteLine("ERROR: CreateFile failed " + e +
                (e == 5 ? "  (access denied - 3DxService probably still holds the interface)" : ""));
            return false;
        }
        if (!W.WinUsb_Initialize(hDev, out hWin))
        { Console.WriteLine("ERROR: WinUsb_Initialize failed " + Marshal.GetLastWin32Error()); return false; }
        // generous timeouts for the big bulk transfers
        uint t = 5000;
        W.WinUsb_SetPipePolicy(hWin, 0x01, 0x03 /*PIPE_TRANSFER_TIMEOUT*/, 4, ref t);
        Resync();
        return true;
    }

    /// Recover from a half-written frame.
    ///
    /// The display protocol is a 512-byte header declaring a payload length, then that
    /// many payload bytes. If a writer dies mid-payload (crash, or being killed), the
    /// device is still counting down and treats the NEXT session's header as payload
    /// data. Everything shifts by that many bytes and the panel shows garbage until
    /// something realigns it.
    ///
    /// Resetting the pipe issues CLEAR_FEATURE(ENDPOINT_HALT), which resets the data
    /// toggle at both ends, and then two throwaway black frames give the device's parser
    /// a clean header to latch onto even if it swallowed the first one as payload.
    public static void Resync()
    {
        W.WinUsb_AbortPipe(hWin, 0x01);
        W.WinUsb_ResetPipe(hWin, 0x01);
        W.WinUsb_FlushPipe(hWin, 0x01);

        byte[] fb = new byte[Display.RAW];               // all zero = black
        byte[] payload = Display.Payload(fb, "fixed");
        // Several attempts: if the device consumed one header as payload it may need
        // more than one clean frame to land back on a transfer boundary. The payload
        // is tiny (black compresses to a few hundred bytes) so this is cheap.
        for (int i = 0; i < 3; i++)
        {
            byte[] hdr = Display.Header(payload.Length, i == 0);
            int n;
            W.WinUsb_WritePipe(hWin, 0x01, hdr, hdr.Length, out n, IntPtr.Zero);
            W.WinUsb_WritePipe(hWin, 0x01, payload, payload.Length, out n, IntPtr.Zero);
        }
    }

    public static void Close()
    {
        if (hWin != IntPtr.Zero) { W.WinUsb_Free(hWin); hWin = IntPtr.Zero; }
        if (hDev != IntPtr.Zero && hDev != (IntPtr)(-1)) { W.CloseHandle(hDev); hDev = IntPtr.Zero; }
    }

    public static bool Write(byte pipe, byte[] data, int len)
    {
        int n;
        if (!W.WinUsb_WritePipe(hWin, pipe, data, len, out n, IntPtr.Zero))
        { Console.WriteLine("  WritePipe(0x{0:x2}, {1}) failed err={2}", pipe, len, Marshal.GetLastWin32Error()); return false; }
        if (n != len) { Console.WriteLine("  short write {0}/{1}", n, len); return false; }
        return true;
    }

    public static bool Read(byte pipe, byte[] buf, out int n)
    {
        if (!W.WinUsb_ReadPipe(hWin, pipe, buf, buf.Length, out n, IntPtr.Zero))
        { n = 0; return false; }
        return true;
    }

    public static bool Ctrl(byte rt, byte rq, ushort wv, ushort wi, byte[] buf, int len, out int n)
    {
        var p = new W.SETUP { RequestType = rt, Request = rq, Value = wv, Index = wi, Length = (ushort)len };
        return W.WinUsb_ControlTransfer(hWin, p, buf, len, out n, IntPtr.Zero);
    }

    public static int LastError { get { return Marshal.GetLastWin32Error(); } }
}
