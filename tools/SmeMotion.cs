// SmeMotion.exe - measure the timing of the puck's motion reports.
//
// Written to answer a specific question: a Linux client jitters where the Windows
// driver is smooth, so is the device's report timing itself uneven, or is the
// unevenness introduced further up? This opens HID input report 0x01 read-only and
// shared, so it runs alongside 3DxService without disturbing it, and reports the
// inter-arrival distribution rather than the axis values.
//
// What to look for: report 0x01 nominally arrives every 16 ms (~62 Hz). If the
// spread here is tight, the device and the USB stack are not the problem and a
// jittering client is integrating wrongly - see §7 of the protocol reference.
//
// Usage:  SmeMotion.exe [seconds]      default 20
//         SmeMotion.exe --csv out.csv  also dump per-report rows

using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Runtime.InteropServices;

static class MotionProbe
{
    const uint GENERIC_READ = 0x80000000, FILE_SHARE_READ = 1, FILE_SHARE_WRITE = 2, OPEN_EXISTING = 3;
    static Guid GUID_HID = new Guid("4D1E55B2-F16F-11CF-88CB-001111000030");

    // Reads are overlapped, not because concurrency is wanted but because a blocking
    // ReadFile on an idle device never returns - the probe would hang instead of
    // finishing its window when nobody touches the puck.
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool ReadFile(IntPtr h, byte[] b, int n, out int read, IntPtr ov);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);
    [DllImport("hid.dll")] static extern bool HidD_SetNumInputBuffers(IntPtr h, int n);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern IntPtr CreateEvent(IntPtr sec, bool manualReset, bool initial, string name);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern uint WaitForSingleObject(IntPtr h, uint ms);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool GetOverlappedResult(IntPtr h, byte[] ov, out int transferred, bool wait);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool CancelIo(IntPtr h);

    const uint WAIT_OBJECT_0 = 0, WAIT_TIMEOUT = 0x102;
    const int ERROR_IO_PENDING = 997;

    static int S16(byte[] b, int o) { return (short)(b[o] | (b[o + 1] << 8)); }

    /// One arrival: when it came, and how big the displacement was.
    struct Sample
    {
        public double Ms;        // since previous 0x01
        public double AtMs;      // since start
        public int Mag;          // max |axis|, to separate real motion from centring
        public bool Zero;        // the all-zero report that ends a gesture
    }

    static int Main(string[] args)
    {
        int seconds = 20;
        string csv = null;
        for (int i = 0; i < args.Length; i++)
        {
            if (args[i] == "--csv" && i + 1 < args.Length) { csv = args[++i]; continue; }
            int v;
            if (int.TryParse(args[i], NumberStyles.Integer, CultureInfo.InvariantCulture, out v)) seconds = v;
        }

        IntPtr h = IntPtr.Zero;
        foreach (var p in Usb.FindPaths(GUID_HID))
        {
            if (p.IndexOf("vid_256f&pid_c633", StringComparison.OrdinalIgnoreCase) < 0) continue;
            IntPtr t = W.CreateFile(p, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE,
                IntPtr.Zero, OPEN_EXISTING, W.FILE_FLAG_OVERLAPPED, IntPtr.Zero);
            if (t == (IntPtr)(-1)) continue;
            h = t; break;
        }
        if (h == IntPtr.Zero)
        {
            Console.Error.WriteLine("SpaceMouse Enterprise (256f:c633) not found, or its HID interface could not be opened.");
            return 1;
        }
        // A deep queue here would hide exactly the scheduling delay being measured.
        HidD_SetNumInputBuffers(h, 2);

        Console.WriteLine("Reading report 0x01 for {0}s. Move the puck continuously - smooth,", seconds);
        Console.WriteLine("sustained pressure gives the cleanest reading. Ctrl+C to stop early.");
        Console.WriteLine();

        var samples = new List<Sample>();
        var sw = Stopwatch.StartNew();
        double last = -1;
        var buf = new byte[13];
        int gestures = 0;
        bool inGesture = false;

        // OVERLAPPED is 32 bytes on x64: Internal, InternalHigh, Offset/Pointer union, hEvent.
        // Both buffers are pinned for the whole run: the kernel writes into them after
        // ReadFile returns ERROR_IO_PENDING, so letting the GC move them would corrupt
        // memory rather than merely fail.
        var ov = new byte[32];
        IntPtr hEvent = CreateEvent(IntPtr.Zero, true, false, null);
        BitConverter.GetBytes((long)hEvent).CopyTo(ov, 24);
        GCHandle pinOv = GCHandle.Alloc(ov, GCHandleType.Pinned);
        GCHandle pinBuf = GCHandle.Alloc(buf, GCHandleType.Pinned);
        IntPtr pOv = pinOv.AddrOfPinnedObject();

        while (sw.Elapsed.TotalSeconds < seconds)
        {
            int n;
            Array.Clear(ov, 0, 24);
            if (!ReadFile(h, buf, buf.Length, out n, pOv))
            {
                if (Marshal.GetLastWin32Error() != ERROR_IO_PENDING) break;
                // Wake up regularly so the window can expire even on a completely idle
                // device, and so Ctrl+C stays responsive.
                double leftMs = (seconds - sw.Elapsed.TotalSeconds) * 1000.0;
                if (leftMs < 1) { CancelIo(h); break; }
                uint waited = WaitForSingleObject(hEvent, (uint)Math.Min(leftMs, 250.0));
                if (waited == WAIT_TIMEOUT) { CancelIo(h); continue; }
                if (waited != WAIT_OBJECT_0) { CancelIo(h); break; }
                if (!GetOverlappedResult(h, ov, out n, false)) break;
            }
            if (n < 13 || buf[0] != 0x01) continue;

            double now = sw.Elapsed.TotalMilliseconds;
            int mag = 0;
            for (int o = 1; o <= 11; o += 2)
            {
                int a = Math.Abs(S16(buf, o));
                if (a > mag) mag = a;
            }
            bool zero = mag == 0;
            if (!zero && !inGesture) { inGesture = true; gestures++; }
            if (zero) inGesture = false;

            if (last >= 0)
            {
                var s = new Sample();
                s.Ms = now - last; s.AtMs = now; s.Mag = mag; s.Zero = zero;
                samples.Add(s);
            }
            last = now;
        }
        pinOv.Free(); pinBuf.Free();
        CloseHandle(hEvent);
        CloseHandle(h);

        // Only intervals between two live reports describe the stream's cadence. The gap
        // across a pause is the user's hand, not the device, and would swamp the spread.
        var live = new List<double>();
        for (int i = 1; i < samples.Count; i++)
            if (!samples[i].Zero && !samples[i - 1].Zero) live.Add(samples[i].Ms);

        Console.WriteLine("reports 0x01 : {0}   gestures: {1}   window: {2:F1}s",
            samples.Count + (samples.Count > 0 ? 1 : 0), gestures, sw.Elapsed.TotalSeconds);

        if (live.Count < 10)
        {
            Console.WriteLine();
            Console.WriteLine("Not enough sustained motion to measure ({0} usable intervals).", live.Count);
            Console.WriteLine("Re-run and keep the puck displaced for most of the window.");
            return 2;
        }

        live.Sort();
        double sum = 0;
        for (int i = 0; i < live.Count; i++) sum += live[i];
        double mean = sum / live.Count;
        double var2 = 0;
        for (int i = 0; i < live.Count; i++) { double d = live[i] - mean; var2 += d * d; }
        double sd = Math.Sqrt(var2 / live.Count);

        Console.WriteLine("usable intervals: {0}  (consecutive live reports only)", live.Count);
        Console.WriteLine();
        Console.WriteLine("  mean   {0,7:F2} ms   ->  {1,6:F1} Hz", mean, 1000.0 / mean);
        Console.WriteLine("  stddev {0,7:F2} ms", sd);
        Console.WriteLine("  min    {0,7:F2} ms", live[0]);
        Console.WriteLine("  p50    {0,7:F2} ms", live[live.Count / 2]);
        Console.WriteLine("  p95    {0,7:F2} ms", live[(int)(live.Count * 0.95)]);
        Console.WriteLine("  p99    {0,7:F2} ms", live[(int)(live.Count * 0.99)]);
        Console.WriteLine("  max    {0,7:F2} ms", live[live.Count - 1]);
        Console.WriteLine();

        // 2 ms buckets: fine enough to show whether arrivals cluster on one period or
        // smear across several.
        Console.WriteLine("interval histogram (2 ms buckets):");
        var hist = new SortedDictionary<int, int>();
        for (int i = 0; i < live.Count; i++)
        {
            int b = (int)(live[i] / 2) * 2;
            if (!hist.ContainsKey(b)) hist[b] = 0;
            hist[b]++;
        }
        foreach (var kv in hist)
        {
            int bars = (int)Math.Round(50.0 * kv.Value / live.Count);
            Console.WriteLine("  {0,3}-{1,-3} ms {2,6}  {3}", kv.Key, kv.Key + 2, kv.Value,
                new string('#', bars) + (bars == 0 && kv.Value > 0 ? "." : ""));
        }

        Console.WriteLine();
        double jitterPct = 100.0 * sd / mean;
        Console.WriteLine("relative jitter: {0:F1}% of the mean interval", jitterPct);
        if (jitterPct < 15)
            Console.WriteLine("Tight. The device's cadence is steady, so a client that jitters is");
        else
            Console.WriteLine("Loose. Some of the unevenness is already present at this layer, so");
        Console.WriteLine(jitterPct < 15
            ? "doing so in its own integration, not inheriting it from the device."
            : "a client cannot fix it by integration alone - check USB scheduling too.");

        if (csv != null)
        {
            using (var w = new StreamWriter(csv))
            {
                w.WriteLine("at_ms,interval_ms,max_axis,is_zero");
                for (int i = 0; i < samples.Count; i++)
                    w.WriteLine("{0},{1},{2},{3}",
                        samples[i].AtMs.ToString("F3", CultureInfo.InvariantCulture),
                        samples[i].Ms.ToString("F3", CultureInfo.InvariantCulture),
                        samples[i].Mag, samples[i].Zero ? 1 : 0);
            }
            Console.WriteLine();
            Console.WriteLine("wrote {0} ({1} rows)", csv, samples.Count);
        }
        return 0;
    }
}
