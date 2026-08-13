// SmeMirror - stream live Windows desktop content to the SpaceMouse Enterprise LCD,
// so the 640x150 panel behaves as a small always-on secondary display.
//
// Build: csc /unsafe /main:MirrorMain /out:SmeMirror.exe
//              SmeMirror.cs SmeDisplay.cs SmeToolLib.cs DeflateFixed.cs /r:System.Drawing.dll
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;
using System.Text;

static class Win
{
    [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
    [StructLayout(LayoutKind.Sequential)]
    public struct CURSORINFO { public int cbSize, flags; public IntPtr hCursor; public POINT ptScreenPos; }

    [DllImport("user32.dll")] public static extern bool GetCursorPos(out POINT p);
    [DllImport("user32.dll")] public static extern int GetSystemMetrics(int i);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr hdc, uint flags);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr h);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    public static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb, IntPtr p);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern bool GetCursorInfo(ref CURSORINFO ci);
    [DllImport("user32.dll")] public static extern bool DrawIconEx(IntPtr hdc, int x, int y, IntPtr hIcon,
        int cx, int cy, int step, IntPtr brush, int flags);
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();

    public delegate bool EnumProc(IntPtr h, IntPtr p);

    public const int SM_XVIRTUALSCREEN = 76, SM_YVIRTUALSCREEN = 77;
    public const int SM_CXVIRTUALSCREEN = 78, SM_CYVIRTUALSCREEN = 79;
    public const uint PW_RENDERFULLCONTENT = 2;
    public const int DI_NORMAL = 3, CURSOR_SHOWING = 1;
}

class MirrorMain
{
    enum Source { Region, Cursor, Window, Foreground, Widget }

    static Source source = Source.Region;
    static Rectangle region = new Rectangle(0, 0, 640, 150);
    static string windowMatch = null;
    static bool drawCursor = false;
    // Pacing defaults matter. This is a FULL-SPEED USB device, and on many machines it
    // shares an xHCI controller with the internal keyboard/touchpad. Saturating bulk OUT
    // starves those devices' interrupt endpoints and the whole system appears to stutter.
    // 3Dconnexion's own driver limits itself to 2 fps for exactly this reason.
    // Put the SpaceMouse on a different USB controller to lift these limits safely.
    static double targetFps = 30;          // frame rate is the only limiter by default
    static double maxKBps = 0;             // opt-in bandwidth ceiling
    static double runSeconds = 0;         // 0 = until Ctrl+C
    static int idleSleepMs = 30;          // poll interval while the image is unchanged
    static bool fpsExplicit = false, kbpsExplicit = false;
    static volatile bool stop = false;

    // Hard ceilings measured on real hardware: ~13.3 ms fixed cost per frame plus
    // payload / 270 kB/s. So ~75 fps for a trivial frame, ~28 fps for desktop content.
    const double DeviceMaxFps = 75.0;

    static IntPtr FindWindowBySubstring(string needle)
    {
        IntPtr found = IntPtr.Zero;
        string lower = needle.ToLowerInvariant();
        Win.EnumWindows((h, p) =>
        {
            if (!Win.IsWindowVisible(h)) return true;
            var sb = new StringBuilder(512);
            if (Win.GetWindowText(h, sb, sb.Capacity) <= 0) return true;
            string t = sb.ToString();
            if (t.ToLowerInvariant().Contains(lower))
            {
                Win.RECT r;
                if (Win.GetWindowRect(h, out r) && (r.Right - r.Left) > 40 && (r.Bottom - r.Top) > 40)
                {
                    found = h;
                    Console.WriteLine("  matched window: \"{0}\"  {1}x{2}", t, r.Right - r.Left, r.Bottom - r.Top);
                    return false;
                }
            }
            return true;
        }, IntPtr.Zero);
        return found;
    }

    /// Capture a window's pixels even when it is occluded or fully covered.
    static Bitmap CaptureWindow(IntPtr hwnd)
    {
        Win.RECT r;
        if (!Win.GetWindowRect(hwnd, out r)) return null;
        int w = r.Right - r.Left, h = r.Bottom - r.Top;
        if (w <= 0 || h <= 0 || w > 20000 || h > 20000) return null;
        var bmp = new Bitmap(w, h, PixelFormat.Format24bppRgb);
        using (var g = Graphics.FromImage(bmp))
        {
            IntPtr hdc = g.GetHdc();
            try { Win.PrintWindow(hwnd, hdc, Win.PW_RENDERFULLCONTENT); }
            finally { g.ReleaseHdc(hdc); }
        }
        return bmp;
    }

    static Bitmap CaptureScreen(Rectangle rc)
    {
        var bmp = new Bitmap(rc.Width, rc.Height, PixelFormat.Format24bppRgb);
        using (var g = Graphics.FromImage(bmp))
        {
            g.CopyFromScreen(rc.X, rc.Y, 0, 0, new Size(rc.Width, rc.Height), CopyPixelOperation.SourceCopy);
            if (drawCursor)
            {
                var ci = new Win.CURSORINFO();
                ci.cbSize = Marshal.SizeOf(typeof(Win.CURSORINFO));
                if (Win.GetCursorInfo(ref ci) && ci.flags == Win.CURSOR_SHOWING)
                {
                    IntPtr hdc = g.GetHdc();
                    try
                    {
                        Win.DrawIconEx(hdc, ci.ptScreenPos.X - rc.X, ci.ptScreenPos.Y - rc.Y,
                                       ci.hCursor, 0, 0, 0, IntPtr.Zero, Win.DI_NORMAL);
                    }
                    finally { g.ReleaseHdc(hdc); }
                }
            }
        }
        return bmp;
    }

    static Rectangle CursorRegion()
    {
        Win.POINT p;
        Win.GetCursorPos(out p);
        int vx = Win.GetSystemMetrics(Win.SM_XVIRTUALSCREEN);
        int vy = Win.GetSystemMetrics(Win.SM_YVIRTUALSCREEN);
        int vw = Win.GetSystemMetrics(Win.SM_CXVIRTUALSCREEN);
        int vh = Win.GetSystemMetrics(Win.SM_CYVIRTUALSCREEN);
        int x = p.X - Display.W / 2, y = p.Y - Display.H / 2;
        if (x < vx) x = vx; if (y < vy) y = vy;
        if (x + Display.W > vx + vw) x = vx + vw - Display.W;
        if (y + Display.H > vy + vh) y = vy + vh - Display.H;
        return new Rectangle(x, y, Display.W, Display.H);
    }

    [DllImport("hid.dll", SetLastError = true)]
    static extern bool HidD_SetFeature(IntPtr h, byte[] b, int n);

    /// LCD brightness is HID feature report 0x11, one byte, 0..100.
    static void SetBrightness(int level)
    {
        var hidGuid = new Guid("4D1E55B2-F16F-11CF-88CB-001111000030");
        foreach (var p in Usb.FindPaths(hidGuid))
        {
            if (p.IndexOf("vid_256f&pid_c633", StringComparison.OrdinalIgnoreCase) < 0) continue;
            IntPtr h = W.CreateFile(p, W.GENERIC_READ | W.GENERIC_WRITE,
                W.FILE_SHARE_READ | W.FILE_SHARE_WRITE, IntPtr.Zero, W.OPEN_EXISTING, 0, IntPtr.Zero);
            if (h == (IntPtr)(-1)) continue;
            bool ok = HidD_SetFeature(h, new byte[] { 0x11, (byte)level }, 2);
            W.CloseHandle(h);
            Console.WriteLine("  brightness -> {0}: {1}", level, ok ? "OK" : "FAILED");
            return;
        }
        Console.WriteLine("  brightness: no HID collection found");
    }

    static bool Same(byte[] a, byte[] b)
    {
        if (a == null || b == null || a.Length != b.Length) return false;
        for (int i = 0; i < Display.PIXELS; i++) if (a[i] != b[i]) return false;
        return true;
    }

    static void Usage()
    {
        Console.WriteLine(@"SmeMirror - live desktop mirror onto the SpaceMouse Enterprise LCD (640x150)

  --region=X,Y,W,H     mirror a desktop rectangle          (default 0,0,640,150)
  --cursor             follow the mouse, 1:1 pixels (magnifier strip)
  --window=<substr>    mirror a window by title substring; works even when the
                       window is completely covered by others
  --foreground         mirror whichever window currently has focus
  --widget             render a native 640x150 status dashboard (clock/CPU/RAM/battery)
  --fit=MODE           letterbox | width | stretch | native   (default depends on source)
  --offset-y=N         with --fit=width, which source scanline to start from
  --zoom=F             extra scale factor
  --cursor-overlay     draw the mouse pointer into screen captures
  --fps=N              target frame rate, 0 = uncapped      (default 30)
  --posterize=0..3     colour depth traded for frame rate   (default 0 = exact)
                       Each step roughly halves the payload, and payload size is what
                       limits frame rate. On desktop content: Q0 ~19 kB (12 fps),
                       Q2 ~9 kB (21 fps), Q3 ~6 kB (28 fps).
  --max-kbps=N         optional bandwidth ceiling in kB/s   (default 0 = off)
  --idle-poll=MS       poll interval while unchanged        (default 30)
  --chain=N            LZ77 chain length; lower = less CPU  (default 128)
  --unsafe-fast        remove all pacing (see the warning below)
  --brightness=N       set LCD brightness 0..100 before starting
  --seconds=N          run for N seconds then exit (default: until Ctrl+C)

Unchanged frames are skipped, so a static panel costs no USB bandwidth.
Press Ctrl+C to stop.

BANDWIDTH WARNING
  This is a FULL-SPEED (12 Mbit/s) USB device. On many laptops it shares an xHCI
  controller with the internal keyboard and touchpad; saturating bulk transfers to
  the LCD starves their interrupt endpoints and the whole machine appears to stutter.
  3Dconnexion's own driver caps itself at 2 fps for this reason.
  Check whether you share a controller with:
      Get-PnpDeviceProperty -InstanceId <id> -KeyName DEVPKEY_Device_LocationPaths
  If the SpaceMouse sits on a *different* USB controller from your input devices,
  --unsafe-fast is safe and will reach ~20 fps of desktop content.

NOTE: 3DxService must not be running, or it holds the vendor interface exclusively
and also repaints its own button labels over yours. Use mirror.ps1 to handle that.");
    }

    static int Main(string[] args)
    {
        Win.SetProcessDPIAware();
        bool fitSet = false;
        int brightness = -1;

        foreach (var a in args)
        {
            if (!a.StartsWith("--")) { Usage(); return 1; }
            int eq = a.IndexOf('=');
            string k = (eq < 0 ? a.Substring(2) : a.Substring(2, eq - 2)).ToLowerInvariant();
            string v = eq < 0 ? "" : a.Substring(eq + 1);
            switch (k)
            {
                case "help": Usage(); return 0;
                case "region":
                {
                    var p = v.Split(',');
                    region = new Rectangle(int.Parse(p[0]), int.Parse(p[1]), int.Parse(p[2]), int.Parse(p[3]));
                    source = Source.Region;
                    break;
                }
                case "cursor": source = Source.Cursor; break;
                case "widget": source = Source.Widget; break;
                case "window": source = Source.Window; windowMatch = v; break;
                case "foreground": source = Source.Foreground; break;
                case "fit":
                    Display.Fit = (Display.FitMode)Enum.Parse(typeof(Display.FitMode), v, true);
                    fitSet = true; break;
                case "offset-y": Display.NativeOffsetY = int.Parse(v); break;
                case "zoom": Display.Zoom = double.Parse(v); break;
                case "cursor-overlay": drawCursor = true; break;
                case "fps": targetFps = double.Parse(v); fpsExplicit = true; break;
                case "max-kbps": maxKBps = double.Parse(v); kbpsExplicit = true; break;
                case "idle-poll": idleSleepMs = int.Parse(v); break;
                case "brightness": brightness = int.Parse(v); break;
                case "seconds": runSeconds = double.Parse(v); break;
                case "chain": DeflateFixed.ChainLimit = int.Parse(v); break;
                case "quality": case "posterize": Display.Posterize = int.Parse(v); break;
                case "unsafe-fast":     // explicit opt-in to saturating the bus
                    targetFps = 0; maxKBps = 0; idleSleepMs = 5; break;
                default: Console.WriteLine("unknown option --" + k); return 1;
            }
        }

        // sensible per-source defaults
        if (!fitSet)
            Display.Fit = (source == Source.Window || source == Source.Foreground)
                        ? Display.FitMode.Width      // scale a big window to 640 wide
                        : Display.FitMode.Native;    // cursor/region/widget are already 1:1

        // A status dashboard only needs to tick; it does not need 10 fps.
        if (source == Source.Widget && !fpsExplicit) { targetFps = 2; maxKBps = 0; }

        // An explicit --fps is the user's call: don't let the default byte cap silently
        // override it. Only keep the byte cap if it was asked for too.
        if (fpsExplicit && !kbpsExplicit) maxKBps = 0;
        if (kbpsExplicit && !fpsExplicit) targetFps = 0;

        if (targetFps > DeviceMaxFps || (targetFps == 0 && maxKBps == 0))
        {
            Console.WriteLine("note: the panel's hardware ceiling is ~{0:f0} fps (13.3 ms/frame fixed +", DeviceMaxFps);
            Console.WriteLine("      payload/270 kB/s). Desktop content lands nearer 28 fps. Asking for more");
            Console.WriteLine("      is harmless - you'll just get the ceiling - but see the bandwidth warning:");
            Console.WriteLine("      saturating this full-speed device can stutter input devices that share");
            Console.WriteLine("      its USB controller. Add --max-kbps=48 to stay polite.\n");
        }

        if (brightness >= 0) SetBrightness(Math.Min(100, brightness));

        if (!Usb.Open())
        {
            Console.WriteLine("\nIf this said access denied, stop 3DxService first:");
            Console.WriteLine("  Stop-Process -Name 3DxService -Force");
            return 2;
        }

        Console.CancelKeyPress += (s, e) => { e.Cancel = true; stop = true; };

        IntPtr target = IntPtr.Zero;
        if (source == Source.Window)
        {
            target = FindWindowBySubstring(windowMatch);
            if (target == IntPtr.Zero)
            {
                Console.WriteLine("no visible window matching \"" + windowMatch + "\"");
                Usb.Close();
                return 3;
            }
        }

        Console.WriteLine("source={0} fit={1}{2}", source, Display.Fit,
            source == Source.Region ? "  region=" + region : "");
        Console.WriteLine("streaming - Ctrl+C to stop\n");

        // Pipelined: encode runs on its own thread so it overlaps the USB write.
        var stream = new Streamer();
        stream.TargetFps = targetFps;
        stream.MaxKBps = maxKBps;
        stream.Start();

        byte[] prev = null;
        var fbPool = new byte[][] { new byte[Display.RAW], new byte[Display.RAW] };
        int fbIndex = 0;
        var sw = new Stopwatch(); sw.Start();
        long skipped = 0;
        var lastReport = sw.ElapsedMilliseconds;

        while (!stop)
        {
            if (runSeconds > 0 && sw.ElapsedMilliseconds >= runSeconds * 1000) break;
            Bitmap bmp = null;
            try
            {
                switch (source)
                {
                    case Source.Widget: bmp = SmeWidget.Render(); break;
                    case Source.Cursor: bmp = CaptureScreen(CursorRegion()); break;
                    case Source.Region: bmp = CaptureScreen(region); break;
                    case Source.Foreground: bmp = CaptureWindow(Win.GetForegroundWindow()); break;
                    case Source.Window:
                        if (Win.IsIconic(target))
                        {
                            // minimised windows cannot be captured; hold the last frame
                            System.Threading.Thread.Sleep(200);
                            continue;
                        }
                        bmp = CaptureWindow(target);
                        break;
                }
                if (bmp == null) { System.Threading.Thread.Sleep(100); continue; }

                // don't bother capturing/converting while the encoder is still busy
                if (!stream.WantsFrame) { System.Threading.Thread.Sleep(1); continue; }

                var fb = fbPool[fbIndex];
                Display.FromBitmapInto(bmp, fb);
                if (Same(fb, prev)) { skipped++; System.Threading.Thread.Sleep(idleSleepMs); continue; }
                fbIndex ^= 1;                       // encoder now owns this buffer
                prev = fb;
                stream.Submit(fb);
                if (stream.LastError != null) { Console.WriteLine("\n" + stream.LastError); break; }

                if (sw.ElapsedMilliseconds - lastReport > 2000)
                {
                    Console.Write("\r  {0} sent, {1} skipped (unchanged), {2} dropped   {3}      ",
                        stream.FramesSent, skipped, stream.FramesDropped, stream.StatusLine());
                    lastReport = sw.ElapsedMilliseconds;
                }
            }
            finally { if (bmp != null) bmp.Dispose(); }
        }

        double secsTotal = sw.ElapsedMilliseconds / 1000.0;
        double achieved = stream.Fps;
        Console.WriteLine("\n\nstopped: {0} frames in {1:f1}s = {2:f1} fps{3}, {4:f0} kB/s, {5} unchanged skipped, {6} dropped",
            stream.FramesSent, secsTotal, achieved,
            targetFps > 0 ? string.Format(" (requested {0:f0})", targetFps) : " (uncapped)",
            stream.KBps, skipped, stream.FramesDropped);
        Console.WriteLine("         encode {0:f0} ms/frame, usb write {1:f0} ms/frame", stream.EncodeMs, stream.WriteMs);
        if (targetFps > 0 && achieved < targetFps * 0.8)
            Console.WriteLine("         below the request: the payload is too large. Raise --posterize\n" +
                              "         (each step roughly halves it) or show less detail.");
        stream.Stop();
        Usb.Close();
        return 0;
    }
}
