// SmePong - Pong on the SpaceMouse Enterprise LCD, with the left paddle driven by
// pushing the puck (the "cap"). Reads live HID input report 0x01 for motion.
//
// Flat-colour graphics compress far better than desktop content (~1-3 kB/frame), so
// this comfortably saturates the frame-rate cap.
//
// Build: csc /unsafe /main:PongMain /out:SmePong.exe
//          SmePong.cs SmeStream.cs SmeDisplay.cs SmeToolLib.cs DeflateFixed.cs
//          /r:System.Drawing.dll
using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Drawing.Text;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;

/// Reads the six-axis motion reports from the puck on a background thread.
class PuckReader
{
    const uint GENERIC_READ = 0x80000000, FILE_SHARE_READ = 1, FILE_SHARE_WRITE = 2, OPEN_EXISTING = 3;
    static Guid GUID_HID = new Guid("4D1E55B2-F16F-11CF-88CB-001111000030");

    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool ReadFile(IntPtr h, byte[] b, int n, out int read, IntPtr ov);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);
    [DllImport("hid.dll")] static extern bool HidD_SetNumInputBuffers(IntPtr h, int n);

    IntPtr handle = IntPtr.Zero;
    Thread th;
    volatile bool running;

    // latest axis values, logical range -350..+350
    public volatile int X, Y, Z, Rx, Ry, Rz;
    public volatile uint Buttons;       // 31-bit map from report 0x03
    public volatile int LastButtonCode; // report 0x1C scan code, sticky (never cleared)
    // Same code but cleared on release, which is what a press highlight needs: the
    // Enterprise's extended keys appear ONLY in report 0x1C, so their release edge is
    // only visible here.
    public volatile int Code1C;

    public bool Open()
    {
        foreach (var p in Usb.FindPaths(GUID_HID))
        {
            if (p.IndexOf("vid_256f&pid_c633", StringComparison.OrdinalIgnoreCase) < 0) continue;
            IntPtr h = W.CreateFile(p, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE,
                IntPtr.Zero, OPEN_EXISTING, 0, IntPtr.Zero);
            if (h == (IntPtr)(-1)) continue;
            HidD_SetNumInputBuffers(h, 32);
            handle = h;
            running = true;
            th = new Thread(Loop); th.IsBackground = true; th.Start();
            return true;
        }
        return false;
    }

    public void Close()
    {
        running = false;
        if (handle != IntPtr.Zero) { CloseHandle(handle); handle = IntPtr.Zero; }
    }

    static int S16(byte[] b, int o) { return (short)(b[o] | (b[o + 1] << 8)); }

    void Loop()
    {
        var buf = new byte[13];
        while (running)
        {
            int n;
            if (!ReadFile(handle, buf, buf.Length, out n, IntPtr.Zero)) break;
            if (n < 3) continue;
            switch (buf[0])
            {
                case 0x01:
                    X = S16(buf, 1); Y = S16(buf, 3); Z = S16(buf, 5);
                    Rx = S16(buf, 7); Ry = S16(buf, 9); Rz = S16(buf, 11);
                    break;
                case 0x03:
                    Buttons = (uint)(buf[1] | (buf[2] << 8) | (buf[3] << 16) | (buf[4] << 24));
                    break;
                case 0x1c:
                    Code1C = buf[1];
                    if (buf[1] != 0) LastButtonCode = buf[1];
                    break;
            }
        }
    }
}

class PongMain
{
    const int W = Display.W, H = Display.H;
    const int PadW = 8, PadH = 34, BallR = 5;

    static readonly Color Bg = Color.FromArgb(6, 8, 12);
    static readonly Color Fg = Color.FromArgb(235, 242, 250);
    static readonly Color Accent = Color.FromArgb(90, 200, 255);
    static readonly Color Foe = Color.FromArgb(255, 120, 110);

    static float padY = H / 2f, foeY = H / 2f;
    static float ballX = W / 2f, ballY = H / 2f, ballVx = 190f, ballVy = 90f;
    static int scoreP = 0, scoreA = 0;
    static string axisName = "Y";
    static float aiSkill = 0.45f;      // beatable by default
    static readonly byte[][] fbPool = { new byte[Display.RAW], new byte[Display.RAW] };
    static int fbIndex = 0;

    // All GDI objects and the render surface are created once. Allocating fonts and
    // brushes per frame cost ~30 ms/frame and was the actual limit on frame rate,
    // not the USB transfer.
    static Bitmap surface;
    static Graphics gfx;
    static readonly SolidBrush brBg = new SolidBrush(Bg);
    static readonly SolidBrush brFg = new SolidBrush(Fg);
    static readonly SolidBrush brPad = new SolidBrush(Accent);
    static readonly SolidBrush brFoe = new SolidBrush(Foe);
    static readonly SolidBrush brScore = new SolidBrush(Color.FromArgb(46, 54, 68));
    static readonly SolidBrush brHint = new SolidBrush(Color.FromArgb(80, 90, 105));
    static readonly Pen penMid = MakeMidPen();
    static readonly Font fScore = new Font("Consolas", 26f, FontStyle.Bold);
    static readonly Font fHint = new Font("Segoe UI", 8f);

    static Pen MakeMidPen()
    {
        var p = new Pen(Color.FromArgb(30, 36, 46), 2);
        p.DashStyle = DashStyle.Dash;
        return p;
    }

    static Bitmap Render(bool showHelp)
    {
        if (surface == null)
        {
            surface = new Bitmap(W, H, PixelFormat.Format24bppRgb);
            gfx = Graphics.FromImage(surface);
            gfx.SmoothingMode = SmoothingMode.None;   // flat edges compress much better
            gfx.TextRenderingHint = TextRenderingHint.SingleBitPerPixelGridFit;
        }
        var g = gfx;
        g.FillRectangle(brBg, 0, 0, W, H);
        g.DrawLine(penMid, W / 2, 6, W / 2, H - 6);
        g.DrawString(scoreP.ToString(), fScore, brScore, W / 2 - 62, 8);
        g.DrawString(scoreA.ToString(), fScore, brScore, W / 2 + 30, 8);
        g.FillRectangle(brPad, 10, padY - PadH / 2, PadW, PadH);
        g.FillRectangle(brFoe, W - 10 - PadW, foeY - PadH / 2, PadW, PadH);
        g.FillRectangle(brFg, ballX - BallR, ballY - BallR, BallR * 2, BallR * 2);
        if (showHelp)
            g.DrawString("push the cap up/down to play   -   axis " + axisName,
                         fHint, brHint, 96, H - 18);
        return surface;
    }

    static int Main(string[] args)
    {
        double fps = 30;
        int posterize = 0, bright = -1;
        string axis = "y";
        double seconds = 0;
        foreach (var a in args)
        {
            if (!a.StartsWith("--")) continue;
            int eq = a.IndexOf('=');
            string k = (eq < 0 ? a.Substring(2) : a.Substring(2, eq - 2)).ToLowerInvariant();
            string v = eq < 0 ? "" : a.Substring(eq + 1);
            if (k == "fps") fps = double.Parse(v);
            else if (k == "posterize" || k == "quality") posterize = int.Parse(v);
            else if (k == "brightness") bright = int.Parse(v);
            else if (k == "axis") axis = v.ToLowerInvariant();
            else if (k == "seconds") seconds = double.Parse(v);
            else if (k == "difficulty") aiSkill = (float)double.Parse(v);
            else if (k == "help")
            {
                Console.WriteLine("SmePong [--fps=N] [--axis=x|y|z|rx|ry|rz] [--posterize=0..3]");
                Console.WriteLine("        [--difficulty=0..1] [--brightness=0..100] [--seconds=N]");
                Console.WriteLine();
                Console.WriteLine("Push the SpaceMouse cap to move the left paddle. Default axis is Y");
                Console.WriteLine("(push the cap away from you / pull it toward you).");
                return 0;
            }
        }
        axisName = axis.ToUpperInvariant();

        if (!Usb.Open())
        {
            Console.WriteLine("Could not open the display interface. If access denied, stop 3DxService:");
            Console.WriteLine("  Stop-Process -Name 3DxService -Force");
            return 2;
        }
        var puck = new PuckReader();
        bool havePuck = puck.Open();
        if (!havePuck)
            Console.WriteLine("warning: could not open the HID interface - paddle will not respond");

        if (bright >= 0)
        {
            // brightness is HID feature report 0x11, 0..100
            var hidGuid = new Guid("4D1E55B2-F16F-11CF-88CB-001111000030");
            foreach (var p in Usb.FindPaths(hidGuid))
            {
                if (p.IndexOf("vid_256f&pid_c633", StringComparison.OrdinalIgnoreCase) < 0) continue;
                // global:: because the local `const int W` (panel width) shadows class W
                IntPtr h = global::W.CreateFile(p, global::W.GENERIC_READ | global::W.GENERIC_WRITE,
                    global::W.FILE_SHARE_READ | global::W.FILE_SHARE_WRITE, IntPtr.Zero,
                    global::W.OPEN_EXISTING, 0, IntPtr.Zero);
                if (h == (IntPtr)(-1)) continue;
                SetFeature(h, new byte[] { 0x11, (byte)Math.Min(100, bright) });
                global::W.CloseHandle(h);
                break;
            }
        }

        Display.Posterize = posterize;
        Display.Fit = Display.FitMode.Native;
        var stream = new Streamer();
        stream.TargetFps = fps;
        stream.MaxKBps = 0;
        stream.Start();

        Console.WriteLine("SmePong - push the cap up/down (axis {0}). Ctrl+C to quit.\n", axisName);
        bool stop = false;
        Console.CancelKeyPress += delegate(object s, ConsoleCancelEventArgs e) { e.Cancel = true; stop = true; };

        var sw = System.Diagnostics.Stopwatch.StartNew();
        long lastTick = sw.ElapsedMilliseconds, lastReport = 0;
        int lastAxisVal = 0;

        while (!stop)
        {
            if (seconds > 0 && sw.Elapsed.TotalSeconds >= seconds) break;

            long now = sw.ElapsedMilliseconds;
            float dt = (now - lastTick) / 1000f;
            if (dt <= 0) { Thread.Sleep(1); continue; }
            if (dt > 0.1f) dt = 0.1f;                  // don't let a hitch teleport the ball
            lastTick = now;

            // ---- input: map the chosen axis (-350..350) to paddle velocity ----
            int a = 0;
            if (havePuck)
                switch (axis)
                {
                    case "x": a = puck.X; break;
                    case "z": a = puck.Z; break;
                    case "rx": a = puck.Rx; break;
                    case "ry": a = puck.Ry; break;
                    case "rz": a = puck.Rz; break;
                    default: a = puck.Y; break;
                }
            lastAxisVal = a;
            if (Math.Abs(a) < 12) a = 0;               // deadzone
            padY += a / 350f * 340f * dt;              // full deflection ~340 px/s
            padY = Math.Max(PadH / 2f, Math.Min(H - PadH / 2f, padY));

            // ---- simple AI: chase the ball with a reaction limit ----
            float want = ballY;
            foeY += Math.Max(-200f * dt, Math.Min(200f * dt, (want - foeY) * aiSkill * 6f * dt));
            foeY = Math.Max(PadH / 2f, Math.Min(H - PadH / 2f, foeY));

            // ---- ball ----
            ballX += ballVx * dt;
            ballY += ballVy * dt;
            if (ballY < BallR) { ballY = BallR; ballVy = Math.Abs(ballVy); }
            if (ballY > H - BallR) { ballY = H - BallR; ballVy = -Math.Abs(ballVy); }

            // left paddle
            if (ballVx < 0 && ballX - BallR <= 10 + PadW && ballX > 10 &&
                ballY > padY - PadH / 2 - BallR && ballY < padY + PadH / 2 + BallR)
            {
                ballVx = Math.Abs(ballVx) * 1.04f;
                ballVy += (ballY - padY) * 3.2f;
                ballX = 10 + PadW + BallR;
            }
            // right paddle
            if (ballVx > 0 && ballX + BallR >= W - 10 - PadW && ballX < W - 10 &&
                ballY > foeY - PadH / 2 - BallR && ballY < foeY + PadH / 2 + BallR)
            {
                ballVx = -Math.Abs(ballVx) * 1.04f;
                ballVy += (ballY - foeY) * 3.2f;
                ballX = W - 10 - PadW - BallR;
            }
            // clamp speed
            ballVx = Math.Max(-460f, Math.Min(460f, ballVx));
            ballVy = Math.Max(-320f, Math.Min(320f, ballVy));

            // scoring
            if (ballX < -BallR * 2) { scoreA++; Reset(-1); }
            if (ballX > W + BallR * 2) { scoreP++; Reset(1); }

            // ---- render + submit ----
            if (stream.WantsFrame)
            {
                bool help = sw.Elapsed.TotalSeconds < 6 || (scoreP == 0 && scoreA == 0);
                // rotate two framebuffers: the encoder owns the one we just handed over
                var fb = fbPool[fbIndex]; fbIndex ^= 1;
                Display.FromBitmapInto(Render(help), fb);
                stream.Submit(fb);
            }
            else Thread.Sleep(1);

            if (now - lastReport > 1000)
            {
                lastReport = now;
                Console.Write("\r  {0} - {1}   {2}   axis {3}={4,5}   dropped {5}      ",
                    scoreP, scoreA, stream.StatusLine(), axisName, lastAxisVal, stream.FramesDropped);
            }
        }

        Console.WriteLine("\n\nfinal: you {0} - {1} cpu   ({2})", scoreP, scoreA, stream.StatusLine());
        stream.Stop();
        puck.Close();
        Usb.Close();
        return 0;
    }

    [DllImport("hid.dll", SetLastError = true)]
    static extern bool HidD_SetFeature(IntPtr h, byte[] b, int n);
    static void SetFeature(IntPtr h, byte[] d) { HidD_SetFeature(h, d, d.Length); }

    static void Reset(int dir)
    {
        ballX = W / 2f; ballY = H / 2f;
        ballVx = 190f * dir;
        ballVy = (scoreP + scoreA) % 2 == 0 ? 90f : -90f;
    }
}
