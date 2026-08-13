// SmeWidget - renders a 640x150 status dashboard natively, so text is pixel-crisp
// instead of being a downscaled screen capture.
using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Drawing.Text;
using System.Runtime.InteropServices;

static class SmeWidget
{
    [StructLayout(LayoutKind.Sequential)]
    struct MEMORYSTATUSEX
    {
        public uint dwLength, dwMemoryLoad;
        public ulong ullTotalPhys, ullAvailPhys, ullTotalPageFile, ullAvailPageFile,
                     ullTotalVirtual, ullAvailVirtual, ullAvailExtendedVirtual;
    }
    [StructLayout(LayoutKind.Sequential)]
    struct SYSTEM_POWER_STATUS
    {
        public byte ACLineStatus, BatteryFlag, BatteryLifePercent, Reserved1;
        public int BatteryLifeTime, BatteryFullLifeTime;
    }

    [DllImport("kernel32.dll")] static extern bool GlobalMemoryStatusEx(ref MEMORYSTATUSEX m);
    [DllImport("kernel32.dll")] static extern bool GetSystemTimes(out long idle, out long kernel, out long user);
    [DllImport("kernel32.dll")] static extern ulong GetTickCount64();
    [DllImport("kernel32.dll")] static extern bool GetSystemPowerStatus(out SYSTEM_POWER_STATUS s);

    static long prevIdle, prevKernel, prevUser;
    static double cpuPct = 0;

    /// Sample CPU load from system times (no PerformanceCounter, no permissions needed).
    static double Cpu()
    {
        long idle, kern, user;
        if (!GetSystemTimes(out idle, out kern, out user)) return cpuPct;
        if (prevKernel != 0)
        {
            double dIdle = idle - prevIdle, dKern = kern - prevKernel, dUser = user - prevUser;
            double total = dKern + dUser;           // kernel already includes idle
            if (total > 0) cpuPct = Math.Max(0, Math.Min(100, (total - dIdle) * 100.0 / total));
        }
        prevIdle = idle; prevKernel = kern; prevUser = user;
        return cpuPct;
    }

    static readonly Color Bg      = Color.FromArgb(8, 10, 14);
    static readonly Color Fg      = Color.FromArgb(236, 240, 248);
    static readonly Color Dim     = Color.FromArgb(120, 132, 150);
    static readonly Color Accent  = Color.FromArgb(90, 190, 255);
    static readonly Color Warn    = Color.FromArgb(255, 170, 70);
    static readonly Color Hot     = Color.FromArgb(255, 95, 95);

    static void Meter(Graphics g, Rectangle r, double frac, Color c, string label, string value)
    {
        using (var f = new Font("Segoe UI", 8.5f, FontStyle.Regular))
        using (var bDim = new SolidBrush(Dim))
        using (var bFg = new SolidBrush(Fg))
        {
            g.DrawString(label, f, bDim, r.X, r.Y - 15);
            var sz = g.MeasureString(value, f);
            g.DrawString(value, f, bFg, r.Right - sz.Width, r.Y - 15);
        }
        using (var back = new SolidBrush(Color.FromArgb(30, 34, 42)))
            g.FillRectangle(back, r);
        int w = (int)Math.Round(r.Width * Math.Max(0, Math.Min(1, frac)));
        if (w > 0)
            using (var br = new LinearGradientBrush(new Rectangle(r.X, r.Y, Math.Max(w, 2), r.Height),
                       Color.FromArgb(200, c), c, LinearGradientMode.Horizontal))
                g.FillRectangle(br, r.X, r.Y, w, r.Height);
    }

    public static Bitmap Render()
    {
        var bmp = new Bitmap(Display.W, Display.H, PixelFormat.Format24bppRgb);
        using (var g = Graphics.FromImage(bmp))
        {
            g.SmoothingMode = SmoothingMode.AntiAlias;
            g.TextRenderingHint = TextRenderingHint.ClearTypeGridFit;
            using (var bg = new SolidBrush(Bg)) g.FillRectangle(bg, 0, 0, Display.W, Display.H);

            var now = DateTime.Now;

            // ---- left block: clock ----
            using (var fTime = new Font("Segoe UI Light", 46f, FontStyle.Regular))
            using (var fSec  = new Font("Segoe UI", 15f, FontStyle.Regular))
            using (var fDate = new Font("Segoe UI", 11f, FontStyle.Regular))
            using (var bFg = new SolidBrush(Fg))
            using (var bAcc = new SolidBrush(Accent))
            using (var bDim = new SolidBrush(Dim))
            {
                string hhmm = now.ToString("HH:mm");
                g.DrawString(hhmm, fTime, bFg, 12, 14);
                float wTime = g.MeasureString(hhmm, fTime).Width;
                g.DrawString(now.ToString("ss"), fSec, bAcc, 12 + wTime - 8, 52);
                g.DrawString(now.ToString("dddd d MMMM"), fDate, bDim, 16, 100);
            }

            // ---- divider ----
            using (var p = new Pen(Color.FromArgb(38, 42, 52)))
                g.DrawLine(p, 262, 18, 262, Display.H - 18);

            // ---- right block: meters ----
            double cpu = Cpu();
            var mem = new MEMORYSTATUSEX();
            mem.dwLength = (uint)Marshal.SizeOf(typeof(MEMORYSTATUSEX));
            GlobalMemoryStatusEx(ref mem);
            double ramUsed = mem.ullTotalPhys > 0
                ? (mem.ullTotalPhys - mem.ullAvailPhys) / (double)mem.ullTotalPhys : 0;
            double gbUsed = (mem.ullTotalPhys - mem.ullAvailPhys) / 1073741824.0;
            double gbTot  = mem.ullTotalPhys / 1073741824.0;

            int x = 288, w = Display.W - 288 - 20;
            Meter(g, new Rectangle(x, 34, w, 12), cpu / 100.0,
                  cpu > 85 ? Hot : cpu > 55 ? Warn : Accent, "CPU", cpu.ToString("f0") + " %");
            Meter(g, new Rectangle(x, 78, w, 12), ramUsed,
                  ramUsed > 0.9 ? Hot : ramUsed > 0.75 ? Warn : Accent, "MEMORY",
                  gbUsed.ToString("f1") + " / " + gbTot.ToString("f0") + " GB");

            // ---- footer: uptime + battery ----
            var up = TimeSpan.FromMilliseconds(GetTickCount64());
            string upStr = up.Days > 0
                ? string.Format("up {0}d {1}h", up.Days, up.Hours)
                : string.Format("up {0}h {1}m", up.Hours, up.Minutes);
            SYSTEM_POWER_STATUS ps;
            string batStr = "";
            if (GetSystemPowerStatus(out ps) && ps.BatteryLifePercent <= 100)
                batStr = "  -  bat " + ps.BatteryLifePercent + "%" +
                         (ps.ACLineStatus == 1 ? " (AC)" : "");
            using (var fSm = new Font("Segoe UI", 8.5f, FontStyle.Regular))
            using (var bDim = new SolidBrush(Dim))
                g.DrawString(upStr + batStr, fSm, bDim, x, 112);
        }
        return bmp;
    }
}
