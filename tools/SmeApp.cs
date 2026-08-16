// SpaceMouseDarkMode.exe - the shim as something you can just double-click.
//
// SmeShim.exe does the actual work: it re-renders 3DxWare's own LCD content in a theme of
// your choosing. But using it meant knowing that WinUSB access to the vendor interface is
// exclusive, that 3DxService holds it, that you therefore have to stop 3DxService, start
// the shim, and start 3DxService again in that order - and that killing the shim rather
// than asking it to stop leaves the panel showing permanent noise. shim.ps1 encoded all of
// that, but a PowerShell script you have to find, unblock and run from the right directory
// is not something you hand to someone who just wants dark mode.
//
// This is that knowledge as a tray application. It runs the handover itself, keeps the
// shim alive, and - the part that actually matters - guarantees the shim is asked to stop
// rather than killed, on every exit path there is: the tray menu, logoff, shutdown, and
// its own crash.
//
// Deliberately not a service. The shim reads per-user configuration that 3DxService writes
// under the logged-in user's profile, so it belongs in the user's session.
//
// Build: /target:winexe, so there is no console window.

using System;
using System.Collections.Generic;
using System.ComponentModel;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
using System.Windows.Forms;
using Microsoft.Win32;

static class AppInfo
{
    public const string Title = "SpaceMouse Dark Mode";
    public const string RunKey = @"Software\Microsoft\Windows\CurrentVersion\Run";
    public const string RunValue = "SpaceMouseDarkMode";
    public const string SettingsKey = @"Software\SpaceMouseDarkMode";
    public const string Vid = "256F";
    public const string Pid = "C633";
}

/// Everything that has to be true before the handover is worth attempting, and a
/// sentence for the user about each one that is not.
class Preflight
{
    public string ShimExe, ServiceExe;
    public bool DeviceOk, ServiceInstalled, ShimOk;
    public string Problem, Detail;

    static string ServicePath()
    {
        // 3DxWare is 64-bit but has been shipped under both roots over the years.
        string[] roots = {
            Environment.GetEnvironmentVariable("ProgramFiles"),
            Environment.GetEnvironmentVariable("ProgramW6432"),
            Environment.GetEnvironmentVariable("ProgramFiles(x86)")
        };
        foreach (string r in roots)
        {
            if (string.IsNullOrEmpty(r)) continue;
            string p = Path.Combine(r, @"3Dconnexion\3DxWare\3DxWinCore\3DxService.exe");
            if (File.Exists(p)) return p;
        }
        return null;
    }

    /// Look for the device without taking a dependency on the Get-PnpDevice cmdlet or on
    /// WMI being healthy: the registry enumeration key is present whenever the device has
    /// ever been attached, and SetupAPI would be a lot of P/Invoke for one boolean.
    static bool DevicePresent()
    {
        try
        {
            using (RegistryKey k = Registry.LocalMachine.OpenSubKey(
                @"SYSTEM\CurrentControlSet\Enum\USB\VID_" + AppInfo.Vid + "&PID_" + AppInfo.Pid))
            {
                if (k == null) return false;
                foreach (string inst in k.GetSubKeyNames())
                    using (RegistryKey ik = k.OpenSubKey(inst))
                    {
                        if (ik == null) continue;
                        // "Driver" only exists once Windows has actually bound the device
                        if (ik.GetValue("Driver") != null) return true;
                    }
            }
        }
        catch { }
        return false;
    }

    public static bool DeviceReady() { return DevicePresent(); }

    public static Preflight Run()
    {
        var p = new Preflight();
        string dir = Path.GetDirectoryName(Application.ExecutablePath);
        p.ShimExe = Path.Combine(dir, "SmeShim.exe");
        p.ShimOk = File.Exists(p.ShimExe);
        p.ServiceExe = ServicePath();
        p.ServiceInstalled = p.ServiceExe != null;
        p.DeviceOk = DevicePresent();

        if (!p.ShimOk)
        {
            p.Problem = "SmeShim.exe is missing.";
            p.Detail = "It has to sit in the same folder as this program:\n\n" + dir +
                       "\n\nIf you built from source, run tools\\build.ps1 first.";
        }
        else if (!p.ServiceInstalled)
        {
            p.Problem = "3DxWare is not installed.";
            p.Detail = "This program restyles what 3Dconnexion's own driver puts on the LCD - " +
                       "it does not replace it, so the driver has to be installed and running.\n\n" +
                       "Install 3DxWare 10 from 3dconnexion.com, then start this again.";
        }
        else if (!p.DeviceOk)
        {
            p.Problem = "No SpaceMouse Enterprise found.";
            p.Detail = "Only the Enterprise (USB " + AppInfo.Vid + ":" + AppInfo.Pid + ") has the LCD " +
                       "this program draws on. Other SpaceMice have no panel to restyle.\n\n" +
                       "If yours is plugged in, try a different USB port and start this again.";
        }
        return p;
    }

    public bool Ok { get { return Problem == null; } }
}

/// The handover, and its inverse. Order is the whole point and is the reason this exists
/// as code rather than as instructions.
static class Handover
{
    public static Process Shim;

    public static bool ServiceRunning()
    {
        try { return Process.GetProcessesByName("3DxService").Length > 0; } catch { return false; }
    }

    /// 3DxWare's helper processes, remembered across the handover.
    ///
    /// Taking 3DxService down takes some of them with it - and not cleanly. 3DxNLServer,
    /// which is the local WebSocket server that browser CAD connects to, *faults* when the
    /// service disappears from under it (confirmed in the Application event log: "Faulting
    /// application name: 3DxNLServer.exe" within ~20 s of every handover). Restarting
    /// 3DxService does not bring it back, so Onshape simply stops connecting and stays
    /// that way through a full browser restart, because the thing it connects to is gone.
    ///
    /// So: note what was running before, and put back whatever died.
    static readonly Dictionary<string, string> helpersBefore = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);

    static void SnapshotHelpers()
    {
        helpersBefore.Clear();
        try
        {
            foreach (Process p in Process.GetProcesses())
            {
                string n = p.ProcessName;
                if (n.Length < 3 || !n.StartsWith("3Dx", StringComparison.OrdinalIgnoreCase)) continue;
                if (string.Equals(n, "3DxService", StringComparison.OrdinalIgnoreCase)) continue;
                try
                {
                    string path = p.MainModule.FileName;
                    if (!string.IsNullOrEmpty(path)) helpersBefore[n] = path;
                }
                catch { }   // 32-bit helpers can refuse MainModule; nothing to do about it
            }
        }
        catch { }
    }

    /// Restart any helper that was running before the handover and is not now.
    public static void RestoreHelpers()
    {
        foreach (KeyValuePair<string, string> kv in helpersBefore)
        {
            bool alive = false;
            try { alive = Process.GetProcessesByName(kv.Key).Length > 0; } catch { }
            if (alive) continue;
            if (!File.Exists(kv.Value)) continue;
            try
            {
                var psi = new ProcessStartInfo(kv.Value);
                psi.UseShellExecute = true;
                psi.WorkingDirectory = Path.GetDirectoryName(kv.Value);
                Process.Start(psi);
            }
            catch { }
        }
    }

    public static void StopService()
    {
        SnapshotHelpers();
        try
        {
            foreach (Process p in Process.GetProcessesByName("3DxService"))
            {
                try { p.Kill(); } catch { }
                try { p.WaitForExit(4000); } catch { }
            }
        }
        catch { }
    }

    public static void StartService(string exe)
    {
        if (exe == null || !File.Exists(exe)) return;
        if (ServiceRunning()) return;
        try
        {
            // -quiet is what 3DxWare's own HKLM\...\Run entry uses; match it so the
            // restarted service behaves the way it does at login.
            var psi = new ProcessStartInfo(exe, "-quiet");
            psi.UseShellExecute = true;
            psi.WorkingDirectory = Path.GetDirectoryName(exe);
            Process.Start(psi);
        }
        catch { }
    }

    /// Ask the shim to stop and wait for it. Never Kill(): a writer killed part-way
    /// through a payload leaves the device counting down bytes that never arrive, and
    /// then it reads the next frame's header as pixel data. The panel shows permanent
    /// noise and only re-enumerating the device clears it.
    /// Returns false if it was asked to stop but had not gone by the timeout.
    ///
    /// Stopping is not instant. The shim polls the signal at the top of its render loop,
    /// but it can be inside a frame submit when the signal arrives, and it finishes that
    /// frame and drains the writer before exiting. Measured at ~150 ms normally; it has
    /// taken seconds under USB backpressure. Waiting is correct; hurrying is not.
    public static bool StopShim(int timeoutMs)
    {
        Process p = Shim;
        Shim = null;
        try { SignalStop(); } catch { }
        if (p == null) return true;
        try { if (!p.HasExited) p.WaitForExit(timeoutMs); } catch { }
        // Intentionally no Kill() fallback, on any path. A writer killed part-way through
        // a payload leaves the device counting down bytes that never arrive, and only
        // re-enumerating clears it. A shim that outlives us is recoverable; a panel full
        // of noise needs the user to physically unplug the device.
        try { return p.HasExited; } catch { return true; }
    }

    const string StopEventName = @"Local\SmeShim.Stop.v1";

    public static void SignalStop()
    {
        EventWaitHandle h;
        try { h = EventWaitHandle.OpenExisting(StopEventName); }
        catch { return; }
        using (h) h.Set();
    }

    public static Process StartShim(string shimExe, string args)
    {
        var psi = new ProcessStartInfo(shimExe, args);
        psi.UseShellExecute = false;
        psi.CreateNoWindow = true;
        // Deliberately NOT redirecting stdout/stderr. This process is a winexe with no
        // console, so the child inherits no console either and its status writes land on
        // an invalid handle and return immediately - which is what we want. Redirecting
        // instead ties the child's writes to a pipe that dies with this process, and if
        // this process is killed rather than quit, the child is left writing into a
        // broken pipe while still holding the exclusive LCD interface.
        psi.WorkingDirectory = Path.GetDirectoryName(shimExe);
        return Process.Start(psi);
    }
}

/// A small rolling log, because a login failure leaves nothing to look at.
///
/// When this did not come back after a reboot there was no crash, no event, and no window
/// - just an absence, and no way to tell "never launched" from "launched and gave up".
/// Everything interesting now lands in %LOCALAPPDATA%\SpaceMouseDarkMode\log.txt.
static class Log
{
    static readonly object gate = new object();
    static string path;

    public static string Path_ { get { return path; } }

    public static void Init()
    {
        try
        {
            string dir = System.IO.Path.Combine(
                Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
                "SpaceMouseDarkMode");
            Directory.CreateDirectory(dir);
            path = System.IO.Path.Combine(dir, "log.txt");
            try
            {
                if (File.Exists(path) && new FileInfo(path).Length > 256 * 1024)
                    File.Copy(path, path + ".old", true);
                if (File.Exists(path) && new FileInfo(path).Length > 256 * 1024)
                    File.Delete(path);
            }
            catch { }
        }
        catch { path = null; }
    }

    public static void W(string fmt, params object[] a)
    {
        string line;
        try { line = a.Length == 0 ? fmt : string.Format(fmt, a); }
        catch { line = fmt; }
        line = DateTime.Now.ToString("yyyy-MM-dd HH:mm:ss.fff") + "  " + line;
        try { Console.WriteLine(line); } catch { }
        if (path == null) return;
        lock (gate)
        {
            try { File.AppendAllText(path, line + Environment.NewLine); } catch { }
        }
    }
}

static class Settings
{
    public static string Get(string name, string dflt)
    {
        try
        {
            using (RegistryKey k = Registry.CurrentUser.OpenSubKey(AppInfo.SettingsKey))
                if (k != null) { object v = k.GetValue(name); if (v != null) return v.ToString(); }
        }
        catch { }
        return dflt;
    }

    public static void Set(string name, string value)
    {
        try
        {
            using (RegistryKey k = Registry.CurrentUser.CreateSubKey(AppInfo.SettingsKey))
                if (k != null) k.SetValue(name, value);
        }
        catch { }
    }

    /// The exact command the Run entry should hold. --autostart tells the new process it
    /// is a login start and must be patient: 3DxWare's own autostart lives in HKLM\...\Run
    /// and takes its time, and the device may not be enumerated yet either.
    public static string RunCommand
    {
        get { return "\"" + Application.ExecutablePath + "\" --autostart"; }
    }

    public static string AutoStartValue
    {
        get
        {
            try
            {
                using (RegistryKey k = Registry.CurrentUser.OpenSubKey(AppInfo.RunKey))
                {
                    if (k == null) return null;
                    object v = k.GetValue(AppInfo.RunValue);
                    return v == null ? null : v.ToString();
                }
            }
            catch { return null; }
        }
    }

    public static bool AutoStart { get { return AutoStartValue != null; } }

    /// Returns null on success, or why it failed. This used to swallow every exception,
    /// which meant a toggle that silently did nothing looked exactly like one that worked
    /// - the value was simply never there after a reboot. Now it writes, reads back, and
    /// reports.
    public static string SetAutoStart(bool on)
    {
        try
        {
            using (RegistryKey k = Registry.CurrentUser.OpenSubKey(AppInfo.RunKey, true))
            {
                if (k == null) return "Could not open " + AppInfo.RunKey + " for writing.";
                if (on) k.SetValue(AppInfo.RunValue, RunCommand, RegistryValueKind.String);
                else if (k.GetValue(AppInfo.RunValue) != null) k.DeleteValue(AppInfo.RunValue, false);
            }
        }
        catch (Exception ex) { return ex.Message; }

        string now = AutoStartValue;
        if (on && now == null) return "The value did not stick - something is reverting it.";
        if (!on && now != null) return "The value is still present after deleting it.";
        return null;
    }
}

/// Draws the tray icon rather than shipping an .ico, so the program stays a single file.
/// A 640x150 panel is a wide letterbox; at 16x16 that reads as a dark bar with a lit row
/// of keys, which is close enough to be recognisable in the tray.
static class TrayArt
{
    public static Icon Make(bool active)
    {
        using (var bmp = new Bitmap(32, 32))
        {
            using (Graphics g = Graphics.FromImage(bmp))
            {
                g.SmoothingMode = SmoothingMode.AntiAlias;
                g.Clear(Color.Transparent);
                Color body = active ? Color.FromArgb(255, 13, 16, 23) : Color.FromArgb(255, 60, 64, 74);
                Color edge = active ? Color.FromArgb(255, 90, 190, 255) : Color.FromArgb(255, 110, 118, 132);
                using (var b = new SolidBrush(body)) g.FillRectangle(b, 2, 7, 28, 18);
                using (var p = new Pen(edge, 2f)) g.DrawRectangle(p, 3, 8, 26, 16);
                using (var b = new SolidBrush(edge))
                    for (int i = 0; i < 4; i++) g.FillRectangle(b, 6 + i * 6, 13, 4, 6);
            }
            return Icon.FromHandle(bmp.GetHicon());
        }
    }
}

class TrayApp : ApplicationContext
{
    readonly NotifyIcon tray = new NotifyIcon();
    readonly Preflight pre;
    string theme;
    bool stopping;
    bool loginStart;
    readonly System.Windows.Forms.Timer watchdog = new System.Windows.Forms.Timer();

    public TrayApp(Preflight p, bool fromLogin)
    {
        pre = p;
        loginStart = fromLogin;
        theme = Settings.Get("Theme", "dark");

        tray.Icon = TrayArt.Make(false);
        tray.Text = AppInfo.Title;
        tray.Visible = true;
        tray.ContextMenuStrip = BuildMenu();
        tray.DoubleClick += delegate { ShowStatus(); };

        // Logoff and shutdown have to go through the same graceful stop as the menu.
        SystemEvents.SessionEnding += delegate { Shutdown(); };
        Application.ApplicationExit += delegate { Shutdown(); };

        watchdog.Interval = 3000;
        watchdog.Tick += delegate { CheckShim(); };
        watchdog.Start();

        // Do NOT call Start() here. At login it can wait minutes for the device and the
        // driver, and doing that in the constructor means it happens before
        // Application.Run() - no message pump, no tray icon, a process that looks hung and
        // shows nothing. Hand it to a one-shot timer so the loop is already running: the
        // icon appears immediately and the waiting is visible.
        var kick = new System.Windows.Forms.Timer();
        kick.Interval = 200;
        kick.Tick += delegate
        {
            kick.Stop();
            kick.Dispose();
            try { Start(); }
            catch (Exception ex) { Log.W("start threw: {0}", ex); }
        };
        kick.Start();

        if (Settings.Get("SeenFirstRun", "") != "1")
        {
            Settings.Set("SeenFirstRun", "1");
            Notify("Dark mode is on.",
                   "Applications that were already open may need restarting to reconnect to the driver. " +
                   "For Onshape, reload the tab.");
        }
    }

    ContextMenuStrip BuildMenu()
    {
        var m = new ContextMenuStrip();
        m.Items.Add(new ToolStripMenuItem("Status...", null, delegate { ShowStatus(); }));
        m.Items.Add(new ToolStripSeparator());

        var themes = new ToolStripMenuItem("Theme");
        foreach (string t in ThemeNames())
        {
            string name = t;
            var mi = new ToolStripMenuItem(Pretty(name), null, delegate { SetTheme(name); });
            mi.Checked = string.Equals(name, theme, StringComparison.OrdinalIgnoreCase);
            themes.DropDownItems.Add(mi);
        }
        m.Items.Add(themes);
        m.Items.Add(new ToolStripMenuItem("Restart", null, delegate { Restart(); }));
        m.Items.Add(new ToolStripSeparator());

        // Toggle the item in place rather than replacing the whole ContextMenuStrip from
        // inside one of its own click handlers - swapping it while it is closing is a good
        // way to lose the event.
        var auto = new ToolStripMenuItem("Start with Windows");
        auto.Checked = Settings.AutoStart;
        auto.Click += delegate
        {
            bool want = !Settings.AutoStart;
            string err = Settings.SetAutoStart(want);
            if (err != null)
            {
                Error("Could not " + (want ? "enable" : "disable") + " Start with Windows.", err);
            }
            auto.Checked = Settings.AutoStart;
        };
        m.Items.Add(auto);

        m.Items.Add(new ToolStripMenuItem("Open log", null, delegate
        {
            try { if (Log.Path_ != null) Process.Start("notepad.exe", "\"" + Log.Path_ + "\""); }
            catch { }
        }));
        m.Items.Add(new ToolStripMenuItem("Panel is showing garbage...", null, delegate { ShowRecover(); }));
        m.Items.Add(new ToolStripSeparator());
        m.Items.Add(new ToolStripMenuItem("Quit and restore 3Dconnexion's panel", null, delegate
        {
            Shutdown();
            ExitThread();
        }));
        return m;
    }

    static string Pretty(string s)
    {
        if (s.Length == 0) return s;
        if (string.Equals(s, "native", StringComparison.OrdinalIgnoreCase)) return "Native (3Dconnexion's colours)";
        return char.ToUpperInvariant(s[0]) + s.Substring(1);
    }

    /// The built-ins, plus any extra section the user has added to theme.ini beside the
    /// exe - so a custom theme appears in the menu without touching this program.
    List<string> ThemeNames()
    {
        var names = new List<string>(new string[] { "dark", "light", "native" });
        try
        {
            string ini = Path.Combine(Path.GetDirectoryName(Application.ExecutablePath), "theme.ini");
            if (File.Exists(ini))
                foreach (string raw in File.ReadAllLines(ini))
                {
                    string line = raw.Trim();
                    if (!line.StartsWith("[") || !line.EndsWith("]")) continue;
                    string n = line.Substring(1, line.Length - 2).Trim();
                    if (n.Length == 0 || n.IndexOf('-') >= 0) continue;   // skip [extended-keys]
                    if (!names.Contains(n)) names.Add(n);
                }
        }
        catch { }
        return names;
    }

    /// At login this program and 3DxWare are both starting at once, and neither order is
    /// guaranteed: 3DxWare's autostart is an HKLM\...\Run entry ("3DxService.exe -quiet")
    /// while ours is under HKCU, and 3DxService takes a noticeable while to come up even
    /// after its process exists. The device may also not be enumerated yet.
    ///
    /// Doing the handover into that is how you get either a failed claim or a modal error
    /// dialog greeting the user at login. So when started with --autostart, wait for the
    /// world to settle first and only then take over.
    System.Windows.Forms.Timer readyTimer;
    DateTime readyDeadline;
    int settleTicks;

    /// Poll for the device and the driver on a timer rather than sleeping. This now runs
    /// on the message loop, and sleeping through it would freeze the tray icon for the
    /// whole wait - which at login can be minutes.
    void BeginWaitForReady()
    {
        Log.W("login start: waiting for device and driver");
        tray.Icon = TrayArt.Make(false);
        tray.Text = AppInfo.Title + " - waiting for the SpaceMouse";
        readyDeadline = DateTime.UtcNow.AddSeconds(180);
        settleTicks = 0;
        readyTimer = new System.Windows.Forms.Timer();
        readyTimer.Interval = 1500;
        readyTimer.Tick += ReadyTick;
        readyTimer.Start();
    }

    void StopReadyTimer()
    {
        if (readyTimer == null) return;
        readyTimer.Stop();
        readyTimer.Dispose();
        readyTimer = null;
    }

    void ReadyTick(object sender, EventArgs e)
    {
        bool dev = Preflight.DeviceReady();
        bool svc = Handover.ServiceRunning();

        if (dev && svc)
        {
            // The service process existing is not the same as it having finished claiming
            // the device, so let it settle before taking the interface away.
            if (++settleTicks < 4) return;
            StopReadyTimer();
            Log.W("device and driver present; proceeding with handover");
            DoHandover();
            return;
        }
        settleTicks = 0;

        if (DateTime.UtcNow <= readyDeadline) return;
        StopReadyTimer();
        Log.W("timed out waiting: device={0} driver={1}", dev, svc);
        if (dev) { DoHandover(); return; }   // no driver is survivable; no device is not

        tray.Icon = TrayArt.Make(false);
        tray.Text = AppInfo.Title + " - no SpaceMouse found";
        Notify("SpaceMouse not found.",
               "Dark mode did not start because the device never appeared. Plug it in, " +
               "then choose Restart from this icon's menu.");
    }

    void Start()
    {
        if (loginStart)
        {
            loginStart = false;             // patience is for the first attempt only
            BeginWaitForReady();
            return;
        }
        DoHandover();
    }

    void DoHandover()
    {
        Log.W("handover: theme={0} driverRunning={1}", theme, Handover.ServiceRunning());
        // 1. release the LCD, 2. claim it, 3. give the driver everything else back.
        bool hadDriver = Handover.ServiceRunning();
        if (hadDriver) { Handover.StopService(); Thread.Sleep(1200); }

        try { Handover.Shim = Handover.StartShim(pre.ShimExe, "--theme=" + theme); }
        catch (Exception ex)
        {
            Handover.StartService(pre.ServiceExe);
            Error("Could not start the renderer.", ex.Message);
            return;
        }

        Thread.Sleep(2500);
        if (Handover.Shim != null && Handover.Shim.HasExited)
        {
            int code = -1;
            try { code = Handover.Shim.ExitCode; } catch { }
            Handover.Shim = null;
            Handover.StartService(pre.ServiceExe);
            tray.Icon = TrayArt.Make(false);
            Error("Could not take over the LCD.",
                  code == 2
                    ? "Something else is still holding the device's vendor interface.\n\n" +
                      "Usually that means another copy of the shim is running, or 3DxService did not " +
                      "release it. Quit any other copy and try Restart from the tray menu."
                    : "The renderer exited immediately (code " + code + ").");
            return;
        }

        Handover.StartService(pre.ServiceExe);
        // 3DxNLServer does not die with the service, it faults ~20 s later, so a single
        // restore here would run too early to see it. Keep watching for a while instead.
        healUntil = DateTime.UtcNow.AddSeconds(120);
        tray.Icon = TrayArt.Make(true);
        tray.Text = AppInfo.Title + " - " + Pretty(theme);
        Log.W("handover complete; renderer pid {0}", Handover.Shim == null ? -1 : Handover.Shim.Id);
    }

    DateTime healUntil = DateTime.MinValue;

    void CheckShim()
    {
        if (stopping) return;

        // Bounded, so this never fights a user who deliberately closed a 3Dx helper -
        // it only covers the window in which the handover's collateral damage shows up.
        if (DateTime.UtcNow < healUntil) Handover.RestoreHelpers();

        Process p = Handover.Shim;
        if (p == null) return;
        bool dead = false;
        try { dead = p.HasExited; } catch { }
        if (!dead) return;
        Handover.Shim = null;
        tray.Icon = TrayArt.Make(false);
        tray.Text = AppInfo.Title + " - stopped";
        Notify("Dark mode stopped.", "The renderer exited. 3Dconnexion's own panel is back. " +
                                     "Use Restart from the tray menu to try again.");
        Handover.StartService(pre.ServiceExe);
    }

    void SetTheme(string name)
    {
        theme = name;
        Settings.Set("Theme", name);
        Restart();
        tray.ContextMenuStrip = BuildMenu();
    }

    const int StopTimeoutMs = 20000;

    void Restart()
    {
        if (!Handover.StopShim(StopTimeoutMs)) { WarnStillRunning(); return; }
        Start();
    }

    void Shutdown()
    {
        if (stopping) return;
        stopping = true;
        watchdog.Stop();
        bool gone = Handover.StopShim(StopTimeoutMs);
        Handover.StartService(pre.ServiceExe);
        // On the way out there is no watchdog left to heal anything later, so give the
        // helpers a moment to fall over and then put them back before exiting.
        Thread.Sleep(2500);
        Handover.RestoreHelpers();
        if (!gone) WarnStillRunning();
        try { tray.Visible = false; } catch { }
    }

    /// Leaving a renderer holding the LCD is bad, but killing it is worse and not
    /// recoverable without unplugging the device. So say so rather than doing either
    /// silently.
    static void WarnStillRunning()
    {
        MessageBox.Show(
            "The renderer was asked to stop but has not finished yet.\n\n" +
            "It is deliberately never force-stopped: interrupting it part-way through a " +
            "frame would leave the panel showing noise until you unplug the SpaceMouse.\n\n" +
            "Give it a few more seconds. If the panel stays frozen, unplug and replug the " +
            "device - that always clears it.",
            AppInfo.Title, MessageBoxButtons.OK, MessageBoxIcon.Warning);
    }

    void ShowStatus()
    {
        bool running = false;
        try { running = Handover.Shim != null && !Handover.Shim.HasExited; } catch { }
        var sb = new StringBuilder();
        sb.AppendLine(running ? "Dark mode is ON." : "Dark mode is off - 3Dconnexion's own panel is showing.");
        sb.AppendLine();
        sb.AppendLine("Theme:      " + Pretty(theme));
        sb.AppendLine("Driver:     " + (Handover.ServiceRunning() ? "running" : "NOT running - the puck will not control anything"));
        // Show the value itself, not just on/off: a toggle that silently fails to write
        // looks identical to one that worked until the next reboot.
        string av = Settings.AutoStartValue;
        sb.AppendLine("Autostart:  " + (av == null ? "off" : "on"));
        if (av != null) sb.AppendLine("            " + av);
        sb.AppendLine();
        sb.AppendLine("The 3Dconnexion driver still handles motion, buttons and per-application");
        sb.AppendLine("profiles. This program only restyles what it puts on the LCD.");
        MessageBox.Show(sb.ToString(), AppInfo.Title, MessageBoxButtons.OK, MessageBoxIcon.Information);
    }

    void ShowRecover()
    {
        string msg =
            "If the panel is showing noise, the frame stream lost sync. It does not recover " +
            "on its own and no software reset clears it - the device has to re-enumerate.\n\n" +
            "Unplug the SpaceMouse and plug it back in. That is the whole fix, and it needs " +
            "no admin rights.\n\n" +
            "This normally only happens if the renderer was force-killed part-way through a " +
            "frame. Quitting from this menu never does that.";
        MessageBox.Show(msg, AppInfo.Title, MessageBoxButtons.OK, MessageBoxIcon.Warning);
    }

    void Notify(string title, string text)
    {
        try
        {
            tray.BalloonTipTitle = title;
            tray.BalloonTipText = text;
            tray.BalloonTipIcon = ToolTipIcon.Info;
            tray.ShowBalloonTip(9000);
        }
        catch { }
    }

    static void Error(string problem, string detail)
    {
        MessageBox.Show(problem + "\n\n" + detail, AppInfo.Title, MessageBoxButtons.OK, MessageBoxIcon.Error);
    }

    protected override void Dispose(bool disposing)
    {
        if (disposing) { try { tray.Dispose(); } catch { } }
        base.Dispose(disposing);
    }
}

static class AppMain
{
    /// A winexe has no console of its own, so anything printed here is only visible when
    /// it is launched from one that already exists (cmd, PowerShell). Good enough for the
    /// scriptable flags, and it keeps them testable without clicking a tray menu.
    static void Say(string s)
    {
        try { Console.WriteLine(s); } catch { }
    }

    [STAThread]
    static int Main(string[] args)
    {
        bool fromLogin = false;
        foreach (string a in args)
        {
            string k = a.TrimStart('-', '/').ToLowerInvariant();
            switch (k)
            {
                case "stop": Handover.SignalStop(); return 0;
                case "autostart": fromLogin = true; break;
                case "enable-autostart":
                {
                    string err = Settings.SetAutoStart(true);
                    Say(err == null ? "autostart enabled: " + Settings.AutoStartValue
                                    : "FAILED to enable autostart: " + err);
                    return err == null ? 0 : 1;
                }
                case "disable-autostart":
                {
                    string err = Settings.SetAutoStart(false);
                    Say(err == null ? "autostart disabled." : "FAILED to disable autostart: " + err);
                    return err == null ? 0 : 1;
                }
                case "autostart-status":
                {
                    string v = Settings.AutoStartValue;
                    Say(v == null ? "autostart is OFF" : "autostart is ON: " + v);
                    Say("expected value: " + Settings.RunCommand);
                    return v == null ? 1 : 0;
                }
            }
        }

        Log.Init();
        Log.W("--- start pid {0} fromLogin={1} exe={2}",
              Process.GetCurrentProcess().Id, fromLogin, Application.ExecutablePath);

        Application.EnableVisualStyles();
        Application.SetCompatibleTextRenderingDefault(false);

        // One owner of the LCD at a time. Without this, a second copy stops the driver,
        // fails to open the exclusive interface, and leaves the first copy's panel frozen.
        bool fresh;
        using (var mutex = new Mutex(true, @"Local\SpaceMouseDarkMode.Instance", out fresh))
        {
            if (!fresh)
            {
                Log.W("another instance already owns the mutex; exiting");
                if (!fromLogin)
                    MessageBox.Show(AppInfo.Title + " is already running.\n\nLook for its icon in the " +
                                    "notification area, next to the clock.",
                                    AppInfo.Title, MessageBoxButtons.OK, MessageBoxIcon.Information);
                return 0;
            }

            Preflight pre = Preflight.Run();
            Log.W("preflight: shim={0} driver={1} device={2}{3}",
                  pre.ShimOk, pre.ServiceInstalled, pre.DeviceOk,
                  pre.Ok ? "" : "  problem=" + pre.Problem);

            // At login, "no device yet" and "no driver yet" are not failures, they are
            // timing - the SpaceMouse may not be enumerated and 3DxWare autostarts from
            // HKLM while this starts from HKCU. Exiting here is what stopped autostart
            // working: all the patient waiting lives in TrayApp, and this gate returned
            // before TrayApp was ever built. Only a missing renderer is fatal, because
            // no amount of waiting produces one.
            if (!pre.ShimOk)
            {
                Log.W("fatal: {0}", pre.Problem);
                if (!fromLogin)
                    MessageBox.Show(pre.Problem + "\n\n" + pre.Detail, AppInfo.Title,
                                    MessageBoxButtons.OK, MessageBoxIcon.Warning);
                return 1;
            }
            if (!pre.Ok && !fromLogin)
            {
                MessageBox.Show(pre.Problem + "\n\n" + pre.Detail, AppInfo.Title,
                                MessageBoxButtons.OK, MessageBoxIcon.Warning);
                return 1;
            }

            // A stale set state would stop the shim the instant it starts.
            try
            {
                bool created;
                using (var h = new EventWaitHandle(false, EventResetMode.ManualReset,
                                                   @"Local\SmeShim.Stop.v1", out created))
                    h.Reset();
            }
            catch { }

            var ctx = new TrayApp(pre, fromLogin);
            Application.Run(ctx);
            GC.KeepAlive(mutex);
        }
        return 0;
    }
}
