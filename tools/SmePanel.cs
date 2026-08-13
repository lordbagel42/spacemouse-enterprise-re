// SmePanel - use the SpaceMouse Enterprise 640x150 LCD as a small secondary display.
//
// Two modes:
//   viewport : a draggable always-on-top frame with a transparent, click-through
//              interior; whatever is on the desktop underneath goes to the panel 1:1.
//   docked   : a chosen window is captured (even when fully covered by other windows)
//              and scaled to fit the panel.
//
// Frame rate is the only limiter and is adjustable live. Encoding is pipelined against
// the USB write by Streamer, which is what makes ~30 fps reachable.
//
// Build: csc /unsafe /target:winexe /main:PanelProgram /out:SmePanel.exe
//          SmePanel.cs SmeStream.cs SmeDisplay.cs SmeToolLib.cs DeflateFixed.cs SmeWidget.cs
//          /r:System.Drawing.dll /r:System.Windows.Forms.dll
using System;
using System.Drawing;
using System.Drawing.Imaging;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
using System.Windows.Forms;

class PanelForm : Form
{
    const int TitleH = 26, Border = 1;
    static readonly Color Key = Color.Magenta;              // transparent + click-through
    static readonly Color Chrome = Color.FromArgb(22, 26, 34);
    static readonly Color Ink = Color.FromArgb(228, 234, 242);

    static readonly double[] FpsSteps = { 2, 5, 10, 15, 20, 25, 30, 40, 60, 0 };
    // ScaleFactor = how magnified the content is on the panel. In viewport mode the frame
    // resizes to cover 640/ScaleFactor x 150/ScaleFactor of the desktop, and that region is mapped
    // onto the whole panel; 1.0 is therefore exactly 1:1 and sharpest.
    static readonly double[] ScaleSteps = { 0.25, 0.33, 0.5, 0.67, 0.75, 1.0, 1.25, 1.5, 2.0, 3.0, 4.0 };
    int scaleIndex = 5;                       // 1.0
    double ScaleFactor { get { return ScaleSteps[scaleIndex]; } }
    int viewW = Display.W, viewH = Display.H;

    readonly Label status = new Label();
    Button bFps, bDock, bFit, bQual, bFreeze, bWidget, bScaleUp, bScaleDown, bFpsUp, bFpsDown, bPong;
    readonly System.Collections.Generic.List<Button> strip = new System.Collections.Generic.List<Button>();
    Streamer stream = new Streamer();
    Thread capture;
    System.Diagnostics.Process pongProc;
    volatile bool running = true, frozen = false, widgetMode = false;
    volatile bool armDock = false;
    volatile IntPtr dockTarget = IntPtr.Zero;
    volatile bool dockUseScreenFallback = false;
    string dockTitle = "";
    int fpsIndex = 6;                                        // default 30 fps
    int brightness;
    readonly byte[][] fbPool = { new byte[Display.RAW], new byte[Display.RAW] };
    int fbIndex = 0;

    // ---- win32 ----
    [StructLayout(LayoutKind.Sequential)] struct RECT { public int L, T, R, B; }
    [DllImport("user32.dll")] static extern bool ReleaseCapture();
    [DllImport("user32.dll")] static extern IntPtr SendMessage(IntPtr h, int m, int w, int l);
    [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] static extern bool PrintWindow(IntPtr h, IntPtr hdc, uint f);
    [DllImport("user32.dll")] static extern bool IsWindow(IntPtr h);
    [DllImport("user32.dll")] static extern bool IsIconic(IntPtr h);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
    [DllImport("user32.dll")] static extern bool SetProcessDPIAware();
    [DllImport("hid.dll", SetLastError = true)] static extern bool HidD_SetFeature(IntPtr h, byte[] b, int n);
    const int WM_NCLBUTTONDOWN = 0xA1, HTCAPTION = 2;
    const uint PW_RENDERFULLCONTENT = 2;

    string StateFile
    {
        get { return Path.Combine(Path.GetDirectoryName(Application.ExecutablePath), "smepanel.pos"); }
    }

    public PanelForm(double fps, double kbps, int bright, int posterize, string dockMatch, double scale0)
    {
        brightness = bright;
        Display.Posterize = posterize;
        if (scale0 > 0)
        {
            int best = 5; double bestD = double.MaxValue;
            for (int i = 0; i < ScaleSteps.Length; i++)
            {
                double d = Math.Abs(ScaleSteps[i] - scale0);
                if (d < bestD) { bestD = d; best = i; }
            }
            scaleIndex = best;
        }
        if (fps >= 0)
        {
            stream.TargetFps = fps;
            fpsIndex = Array.IndexOf(FpsSteps, fps);
            if (fpsIndex < 0) { fpsIndex = 6; stream.TargetFps = fps; }
        }
        else stream.TargetFps = FpsSteps[fpsIndex];
        stream.MaxKBps = kbps;

        FormBorderStyle = FormBorderStyle.None;
        TopMost = true;
        StartPosition = FormStartPosition.Manual;
        BackColor = Key;
        TransparencyKey = Key;
        Text = "SpaceMouse panel";

        status.ForeColor = Ink;
        status.BackColor = Chrome;
        status.Font = new Font("Segoe UI", 8f);
        status.Text = "startinga";
        Controls.Add(status);

        // created here, positioned right-to-left by Relayout()
        AddBtn(out bWidget, "wgt", 38, delegate { ToggleWidget(); });
        AddBtn(out bFreeze, "frz", 38, delegate { frozen = !frozen; Sync(); });
        AddBtn(out bQual, "Q0", 32, delegate { CycleQuality(); });
        AddBtn(out bFit, "fit", 32, delegate { CycleFit(); });
        AddBtn(out bDock, "dock", 42, delegate { ToggleDock(); });
        AddBtn(out bPong, "pong", 40, delegate { LaunchPong(); });
        AddBtn(out bScaleUp, "S+", 26, delegate { StepScale(+1); });
        AddBtn(out bScaleDown, "S-", 26, delegate { StepScale(-1); });
        AddBtn(out bFpsUp, "+", 22, delegate { StepFps(+1); });
        AddBtn(out bFps, "30", 32, null);
        AddBtn(out bFpsDown, "-", 22, delegate { StepFps(-1); });
        bFps.Enabled = false;
        bFps.BackColor = Color.FromArgb(14, 18, 24);

        Relayout();
        LoadPos();
        MouseDown += Drag; status.MouseDown += Drag;
        KeyPreview = true;
        KeyDown += OnKey;

        var t = new System.Windows.Forms.Timer();   // disambiguate from System.Threading.Timer
        t.Interval = 500;
        t.Tick += delegate { Sync(); };
        t.Start();

        if (dockMatch != null) DockByTitle(dockMatch);
    }

    void AddBtn(out Button b, string text, int w, EventHandler click)
    {
        b = new Button();
        b.Text = text;
        b.Width = w;
        b.Height = TitleH - 7;
        b.FlatStyle = FlatStyle.Flat;
        b.BackColor = Color.FromArgb(40, 46, 58);
        b.ForeColor = Ink;
        b.Font = new Font("Segoe UI", 7.5f);
        b.TabStop = false;
        b.Margin = Padding.Empty;
        if (click != null) b.Click += click;
        Controls.Add(b);
        strip.Add(b);
    }

    /// Size the form to the current ScaleFactor and re-place the title-strip buttons.
    /// The viewport is 640/ScaleFactor x 150/ScaleFactor of desktop, mapped onto the whole panel.
    /// The title strip never shrinks below the width its buttons need, so the controls
    /// stay usable even when the viewport is tiny at high magnification.
    void Relayout()
    {
        var vs = SystemInformation.VirtualScreen;
        viewW = Math.Max(64, Math.Min(vs.Width, (int)Math.Round(Display.W / ScaleFactor)));
        viewH = Math.Max(16, Math.Min(vs.Height, (int)Math.Round(Display.H / ScaleFactor)));

        int need = 10;                                  // left padding for the status text
        foreach (var b in strip) need += b.Width + 2;
        int chromeW = Math.Max(need + 150, viewW + Border * 2);

        ClientSize = new Size(chromeW, TitleH + Border * 2 + viewH);

        int x = ClientSize.Width - 4;
        foreach (var b in strip) { b.Left = x - b.Width; b.Top = 3; x -= b.Width + 2; }
        status.Bounds = new Rectangle(7, 5, Math.Max(60, x - 10), TitleH - 9);
        Invalidate();
    }

    // ---- controls ----
    void StepFps(int d)
    {
        fpsIndex = Math.Max(0, Math.Min(FpsSteps.Length - 1, fpsIndex + d));
        stream.TargetFps = FpsSteps[fpsIndex];
        Sync();
    }
    void StepScale(int d)
    {
        scaleIndex = Math.Max(0, Math.Min(ScaleSteps.Length - 1, scaleIndex + d));
        Relayout();
        Sync();
    }
    void CycleQuality()
    {
        Display.Posterize = (Display.Posterize + 1) % 4;
        Sync();
    }
    void CycleFit()
    {
        switch (Display.Fit)
        {
            case Display.FitMode.Letterbox: Display.Fit = Display.FitMode.Width; break;
            case Display.FitMode.Width: Display.Fit = Display.FitMode.Stretch; break;
            case Display.FitMode.Stretch: Display.Fit = Display.FitMode.Native; break;
            default: Display.Fit = Display.FitMode.Letterbox; break;
        }
        Sync();
    }
    void ToggleWidget() { widgetMode = !widgetMode; Sync(); }

    // ---- Pong ----
    // WinUSB access to the vendor interface is exclusive, so the panel must release it
    // before SmePong can open it, and take it back when Pong exits.
    void LaunchPong()
    {
        if (pongProc != null && !pongProc.HasExited) { try { pongProc.CloseMainWindow(); } catch { } return; }

        string exe = Path.Combine(Path.GetDirectoryName(Application.ExecutablePath), "SmePong.exe");
        if (!File.Exists(exe))
        {
            MessageBox.Show("SmePong.exe not found next to SmePanel.exe.\r\nRun build.ps1.",
                "SpaceMouse panel", MessageBoxButtons.OK, MessageBoxIcon.Warning);
            return;
        }

        SuspendStreaming();
        try
        {
            var psi = new System.Diagnostics.ProcessStartInfo(exe);
            psi.Arguments = string.Format("--fps={0} --posterize={1}{2}",
                stream.TargetFps == 0 ? 60 : stream.TargetFps, Display.Posterize,
                brightness >= 0 ? " --brightness=" + brightness : "");
            psi.UseShellExecute = true;              // give Pong its own console window
            psi.WorkingDirectory = Path.GetDirectoryName(exe);
            pongProc = System.Diagnostics.Process.Start(psi);
            pongProc.EnableRaisingEvents = true;
            pongProc.Exited += delegate
            {
                try { BeginInvoke((MethodInvoker)delegate { ResumeStreaming(); Sync(); }); } catch { }
            };
        }
        catch (Exception ex)
        {
            MessageBox.Show("could not start Pong: " + ex.Message, "SpaceMouse panel");
            ResumeStreaming();
        }
        Sync();
    }

    void SuspendStreaming()
    {
        running = false;
        try { if (capture != null) capture.Join(1200); } catch { }
        capture = null;
        stream.Stop();
        Usb.Close();
    }

    void ResumeStreaming()
    {
        if (!Usb.Open()) { status.Text = "could not reopen the display interface"; return; }
        var old = stream;
        stream = new Streamer();
        stream.TargetFps = old.TargetFps;
        stream.MaxKBps = old.MaxKBps;
        stream.Start();
        if (brightness >= 0) SetBrightness(brightness);
        running = true;
        capture = new Thread(CaptureLoop);
        capture.IsBackground = true;
        capture.Start();
    }

    void ToggleDock()
    {
        if (dockTarget != IntPtr.Zero) { dockTarget = IntPtr.Zero; dockTitle = ""; armDock = false; }
        else armDock = !armDock;
        Sync();
    }

    void DockByTitle(string needle)
    {
        // deferred: the pump picks it up via the foreground poll if not found now
        var sb = new StringBuilder(512);
        IntPtr h = GetForegroundWindow();
        if (h != IntPtr.Zero && GetWindowText(h, sb, sb.Capacity) > 0 &&
            sb.ToString().ToLowerInvariant().Contains(needle.ToLowerInvariant()))
            SetDock(h);
        else armDock = true;
    }

    void SetDock(IntPtr h)
    {
        var sb = new StringBuilder(512);
        GetWindowText(h, sb, sb.Capacity);
        dockTitle = sb.ToString();
        if (dockTitle.Length > 22) dockTitle = dockTitle.Substring(0, 22) + "a";
        dockUseScreenFallback = false;
        dockTarget = h;
        armDock = false;
        if (Display.Fit == Display.FitMode.Native) Display.Fit = Display.FitMode.Letterbox;
        Sync();
    }

    void Sync()
    {
        if (InvokeRequired) { try { BeginInvoke((MethodInvoker)Sync); } catch { } return; }
        bFps.Text = stream.TargetFps == 0 ? "max" : stream.TargetFps.ToString("f0");
        bQual.Text = "Q" + Display.Posterize;
        bFreeze.Text = frozen ? "a-" : "frz";
        bWidget.BackColor = widgetMode ? Color.FromArgb(20, 90, 130) : Color.FromArgb(40, 46, 58);
        bDock.Text = dockTarget != IntPtr.Zero ? "undock" : (armDock ? "picka" : "dock");
        bDock.BackColor = armDock ? Color.FromArgb(150, 90, 20)
                        : dockTarget != IntPtr.Zero ? Color.FromArgb(20, 90, 130)
                        : Color.FromArgb(40, 46, 58);
        bFit.Text = Display.Fit.ToString().Substring(0, 3).ToLowerInvariant();

        bool pongRunning = pongProc != null && !pongProc.HasExited;
        bPong.Text = pongRunning ? "stop" : "pong";
        bPong.BackColor = pongRunning ? Color.FromArgb(150, 60, 60) : Color.FromArgb(40, 46, 58);

        string what = pongRunning ? "pong has the panel"
                    : widgetMode ? "widget"
                    : dockTarget != IntPtr.Zero ? dockTitle
                    : armDock ? "click a window to dock" : "viewport";
        string scaleTxt = string.Format("{0:0.##}A", ScaleFactor) +
                          (dockTarget == IntPtr.Zero && !widgetMode
                              ? string.Format(" ({0}A{1})", viewW, viewH) : "");
        string err = stream.LastError;
        status.Text = err != null ? "error: " + err
                    : pongRunning ? what
                    : what + "  -  " + scaleTxt + "  -  " + stream.StatusLine();
    }

    void Drag(object s, MouseEventArgs e)
    {
        if (e.Button != MouseButtons.Left) return;
        ReleaseCapture();
        SendMessage(Handle, WM_NCLBUTTONDOWN, HTCAPTION, 0);
    }

    void OnKey(object s, KeyEventArgs e)
    {
        int step = e.Shift ? 1 : 10;
        switch (e.KeyCode)
        {
            case Keys.Left: Left -= step; break;
            case Keys.Right: Left += step; break;
            case Keys.Up: Top -= step; break;
            case Keys.Down: Top += step; break;
            case Keys.Oemplus: case Keys.Add: StepFps(+1); break;
            case Keys.OemMinus: case Keys.Subtract: StepFps(-1); break;
            case Keys.OemCloseBrackets: case Keys.PageUp: StepScale(+1); break;
            case Keys.OemOpenBrackets: case Keys.PageDown: StepScale(-1); break;
            case Keys.D0: case Keys.NumPad0:            // reset ScaleFactor to 1:1
                scaleIndex = Array.IndexOf(ScaleSteps, 1.0); Relayout(); Sync(); break;
            case Keys.P: LaunchPong(); break;
            case Keys.D: ToggleDock(); break;
            case Keys.F: frozen = !frozen; Sync(); break;
            case Keys.W: ToggleWidget(); break;
            case Keys.Q: CycleQuality(); break;
            case Keys.T: CycleFit(); break;
            case Keys.Escape: Close(); break;
            default: return;
        }
        e.Handled = true;
    }

    void LoadPos()
    {
        try
        {
            if (File.Exists(StateFile))
            {
                var p = File.ReadAllText(StateFile).Split(',');
                var pt = new Point(int.Parse(p[0]), int.Parse(p[1]));
                var vs = SystemInformation.VirtualScreen;
                if (pt.X > vs.Left - 200 && pt.X < vs.Right && pt.Y > vs.Top - 100 && pt.Y < vs.Bottom)
                { Location = pt; return; }
            }
        }
        catch { }
        Location = new Point(80, 80);
    }
    void SavePos() { try { File.WriteAllText(StateFile, Left + "," + Top); } catch { } }

    Rectangle Viewport
    {
        get
        {
            var o = PointToScreen(new Point(Border, TitleH + Border));
            return new Rectangle(o.X, o.Y, viewW, viewH);
        }
    }

    protected override void OnPaint(PaintEventArgs e)
    {
        using (var b = new SolidBrush(Chrome))
            e.Graphics.FillRectangle(b, 0, 0, ClientSize.Width, TitleH);
        // outline the viewport only - at high magnification it is much narrower
        // than the title strip, and the rest of the form stays transparent
        using (var p = new Pen(dockTarget != IntPtr.Zero ? Color.FromArgb(90, 200, 140)
                                                         : Color.FromArgb(90, 190, 255)))
            e.Graphics.DrawRectangle(p, 0, TitleH, viewW + Border * 2 - 1, viewH + Border * 2 - 1);
        base.OnPaint(e);
    }

    protected override void OnShown(EventArgs e)
    {
        base.OnShown(e);
        if (!Usb.Open())
        {
            MessageBox.Show(
                "Could not open the SpaceMouse Enterprise vendor interface.\r\n\r\n" +
                "If this is access-denied, 3DxService already holds it. Start SmePanel first, " +
                "or stop it:\r\n\r\n    Stop-Process -Name 3DxService -Force",
                "SpaceMouse panel", MessageBoxButtons.OK, MessageBoxIcon.Warning);
            Close();
            return;
        }
        if (brightness >= 0) SetBrightness(brightness);
        stream.Start();
        capture = new Thread(CaptureLoop);
        capture.IsBackground = true;
        capture.Start();
    }

    protected override void OnFormClosing(FormClosingEventArgs e)
    {
        running = false;
        SavePos();
        try { if (capture != null) capture.Join(1200); } catch { }
        stream.Stop();
        Usb.Close();
        base.OnFormClosing(e);
    }

    // ---- capture ----
    Bitmap CaptureDocked()
    {
        IntPtr h = dockTarget;
        if (!IsWindow(h)) { dockTarget = IntPtr.Zero; return null; }
        if (IsIconic(h)) return null;                    // minimised: hold last frame
        RECT r;
        if (!GetWindowRect(h, out r)) return null;
        int w = r.R - r.L, ht = r.B - r.T;
        if (w <= 0 || ht <= 0 || w > 20000 || ht > 20000) return null;

        var bmp = new Bitmap(w, ht, PixelFormat.Format24bppRgb);
        if (!dockUseScreenFallback)
        {
            using (var g = Graphics.FromImage(bmp))
            {
                IntPtr hdc = g.GetHdc();
                try { PrintWindow(h, hdc, PW_RENDERFULLCONTENT); }
                finally { g.ReleaseHdc(hdc); }
            }
            // GPU-rendered windows (games, some GL/D3D apps) come back black from
            // PrintWindow; fall back to grabbing that screen region instead.
            if (LooksBlank(bmp)) dockUseScreenFallback = true;
        }
        if (dockUseScreenFallback)
        {
            using (var g = Graphics.FromImage(bmp))
                g.CopyFromScreen(r.L, r.T, 0, 0, new Size(w, ht), CopyPixelOperation.SourceCopy);
        }
        return bmp;
    }

    static bool LooksBlank(Bitmap b)
    {
        int stepX = Math.Max(1, b.Width / 24), stepY = Math.Max(1, b.Height / 16);
        for (int y = 0; y < b.Height; y += stepY)
            for (int x = 0; x < b.Width; x += stepX)
            {
                var c = b.GetPixel(x, y);
                if (c.R > 8 || c.G > 8 || c.B > 8) return false;
            }
        return true;
    }

    void CaptureLoop()
    {
        while (running)
        {
            try
            {
                if (frozen) { Thread.Sleep(120); continue; }

                // while armed, the next window you focus becomes the docked window
                if (armDock)
                {
                    IntPtr fg = GetForegroundWindow();
                    if (fg != IntPtr.Zero && fg != Handle)
                    {
                        RECT rr;
                        if (GetWindowRect(fg, out rr) && (rr.R - rr.L) > 80 && (rr.B - rr.T) > 60)
                            SetDock(fg);
                    }
                }

                // only capture when the encoder is free: avoids burning CPU on frames
                // that would just be dropped
                if (!stream.WantsFrame) { Thread.Sleep(2); continue; }

                Bitmap bmp;
                var savedFit = Display.Fit;
                double savedZoom = Display.Zoom;
                if (widgetMode)
                {
                    bmp = SmeWidget.Render();
                    Display.Fit = Display.FitMode.Native; Display.Zoom = 1;
                }
                else if (dockTarget != IntPtr.Zero)
                {
                    // docked: the frame is not covering the source, so ScaleFactor acts as a
                    // zoom factor on top of the chosen fit mode
                    bmp = CaptureDocked();
                    Display.Zoom = ScaleFactor;
                }
                else
                {
                    // viewport: the frame already covers 640/ScaleFactor x 150/ScaleFactor of desktop,
                    // so just map that region onto the whole panel
                    Rectangle rc = Viewport;
                    bmp = new Bitmap(rc.Width, rc.Height, PixelFormat.Format24bppRgb);
                    using (var g = Graphics.FromImage(bmp))
                        g.CopyFromScreen(rc.X, rc.Y, 0, 0, new Size(rc.Width, rc.Height),
                                         CopyPixelOperation.SourceCopy);
                    Display.Zoom = 1;
                    Display.Fit = (Math.Abs(ScaleFactor - 1.0) < 0.001)
                        ? Display.FitMode.Native      // exactly 1:1, no resampling
                        : Display.FitMode.Stretch;    // region has the panel's aspect already
                }
                if (bmp == null)
                {
                    Display.Fit = savedFit; Display.Zoom = savedZoom;
                    Thread.Sleep(60); continue;
                }

                // rotate two buffers: the encoder still owns the one submitted last
                var fb = fbPool[fbIndex]; fbIndex ^= 1;
                using (bmp) Display.FromBitmapInto(bmp, fb);
                Display.Fit = savedFit; Display.Zoom = savedZoom;
                stream.Submit(fb);
            }
            catch (Exception ex) { stream.LastError = "capture: " + ex.Message; Thread.Sleep(300); }
        }
    }

    static void SetBrightness(int level)
    {
        var hidGuid = new Guid("4D1E55B2-F16F-11CF-88CB-001111000030");
        foreach (var p in Usb.FindPaths(hidGuid))
        {
            if (p.IndexOf("vid_256f&pid_c633", StringComparison.OrdinalIgnoreCase) < 0) continue;
            IntPtr h = W.CreateFile(p, W.GENERIC_READ | W.GENERIC_WRITE,
                W.FILE_SHARE_READ | W.FILE_SHARE_WRITE, IntPtr.Zero, W.OPEN_EXISTING, 0, IntPtr.Zero);
            if (h == (IntPtr)(-1)) continue;
            HidD_SetFeature(h, new byte[] { 0x11, (byte)Math.Min(100, level) }, 2);
            W.CloseHandle(h);
            return;
        }
    }
}

class PanelProgram
{
    [DllImport("user32.dll")] static extern bool SetProcessDPIAware();

    [STAThread]
    static void Main(string[] args)
    {
        SetProcessDPIAware();
        // Frame rate is the only limiter by default. --max-kbps is opt-in.
        double fps = -1, kbps = 0, ScaleFactor = 0;
        int bright = -1, posterize = 2;
        string dock = null;
        foreach (var a in args)
        {
            if (!a.StartsWith("--")) continue;
            int eq = a.IndexOf('=');
            string k = (eq < 0 ? a.Substring(2) : a.Substring(2, eq - 2)).ToLowerInvariant();
            string v = eq < 0 ? "" : a.Substring(eq + 1);
            if (k == "fps") fps = double.Parse(v);
            else if (k == "max-kbps") kbps = double.Parse(v);
            else if (k == "brightness") bright = int.Parse(v);
            else if (k == "posterize" || k == "quality") posterize = int.Parse(v);
            else if (k == "ScaleFactor") ScaleFactor = double.Parse(v);
            else if (k == "dock") dock = v;
            else if (k == "help")
            {
                MessageBox.Show(
                    "SmePanel [--fps=N] [--ScaleFactor=F] [--posterize=0..3] [--brightness=0..100]\r\n" +
                    "         [--dock=<window title substring>] [--max-kbps=N]\r\n\r\n" +
                    "Buttons:  a fps +   Sa S+ (ScaleFactor)   pong   dock   fit   Q   frz   wgt\r\n\r\n" +
                    "Keys: arrows move (Shift=1px)\r\n" +
                    "      + / a      frame rate\r\n" +
                    "      ] / [      ScaleFactor up / down   (PgUp/PgDn also)\r\n" +
                    "      0          reset ScaleFactor to 1:1\r\n" +
                    "      P          Pong          D  dock         T  fit mode\r\n" +
                    "      Q          posterize     F  freeze       W  widget\r\n" +
                    "      Esc        quit\r\n\r\n" +
                    "ScaleFactor: in viewport mode the frame resizes to cover 640/ScaleFactor x 150/ScaleFactor\r\n" +
                    "of the desktop, mapped onto the whole panel. 1x is exactly 1:1 and\r\n" +
                    "sharpest; below 1x shows more desktop; above 1x magnifies. When a window\r\n" +
                    "is docked, ScaleFactor zooms the window instead.\r\n\r\n" +
                    "POSTERIZE trades colour depth for frame rate: Q0 is exact, Q3 gives\r\n" +
                    "roughly 3x smaller payloads and 2x the frame rate.",
                    "SpaceMouse panel");
                return;
            }
        }
        Application.EnableVisualStyles();
        Application.Run(new PanelForm(fps, kbps, bright, posterize, dock, ScaleFactor));
    }
}

