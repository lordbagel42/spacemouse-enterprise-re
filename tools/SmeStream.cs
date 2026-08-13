// SmeStream - pipelined frame pump for the SpaceMouse Enterprise LCD.
//
// Encoding (~11-25 ms) and the USB write (~13 ms fixed + payload/270 kB/s) run on
// separate threads, so the two overlap instead of adding up. Without this, 30 fps is
// unreachable even with a small payload:
//
//   serial   : encode 11 + device 34 = 45 ms  -> 22 fps
//   pipelined: max(encode 11, device 34) = 34 ms -> 29 fps
//
// Both stages keep only the newest item, so a slow consumer drops stale frames rather
// than building latency - the right behaviour for a display.
using System;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Threading;

class Streamer
{
    // Windows' default timer resolution is 15.625 ms, so Thread.Sleep(1) really sleeps
    // ~15 ms. That silently caps any polling pipeline at ~21 fps regardless of how fast
    // the work is. Raise the resolution for the lifetime of the stream.
    [DllImport("winmm.dll")] static extern uint timeBeginPeriod(uint ms);
    [DllImport("winmm.dll")] static extern uint timeEndPeriod(uint ms);
    static bool timerRaised;

    byte[] pendingFb;          // newest framebuffer awaiting encode
    byte[] pendingPayload;     // newest payload awaiting USB write
    readonly object fbLock = new object(), plLock = new object();
    // event-driven handoff instead of polling sleeps
    readonly AutoResetEvent fbReady = new AutoResetEvent(false);
    readonly AutoResetEvent plReady = new AutoResetEvent(false);

    Thread encThread, wrThread;
    volatile bool running;
    volatile bool firstFrame = true;

    public double TargetFps = 30;     // 0 = uncapped
    public double MaxKBps = 0;        // 0 = no bandwidth cap (frame rate is the limiter)

    readonly Stopwatch sw = new Stopwatch();
    long framesSent, bytesSent, framesEncoded, framesDropped;
    double encMsAvg, wrMsAvg;

    public long FramesSent { get { return framesSent; } }
    public long FramesDropped { get { return framesDropped; } }
    public double Seconds { get { return Math.Max(sw.ElapsedMilliseconds, 1) / 1000.0; } }
    public double Fps { get { return framesSent / Seconds; } }
    public double KBps { get { return bytesSent / 1024.0 / Seconds; } }
    public double EncodeMs { get { return encMsAvg; } }
    public double WriteMs { get { return wrMsAvg; } }
    public volatile string LastError = null;

    public void Start()
    {
        running = true;
        if (!timerRaised) { try { timeBeginPeriod(1); timerRaised = true; } catch { } }
        sw.Start();
        encThread = new Thread(EncodeLoop); encThread.IsBackground = true;
        encThread.Priority = ThreadPriority.BelowNormal;   // never starve the UI
        wrThread = new Thread(WriteLoop); wrThread.IsBackground = true;
        encThread.Start();
        wrThread.Start();
    }

    public void Stop()
    {
        running = false;
        fbReady.Set(); plReady.Set();          // wake both loops so they can exit
        try { if (encThread != null) encThread.Join(1500); } catch { }
        try { if (wrThread != null) wrThread.Join(2500); } catch { }
        if (timerRaised) { try { timeEndPeriod(1); timerRaised = false; } catch { } }
    }

    /// Hand over a finished 0x2EE00-byte framebuffer. Replaces any frame not yet encoded.
    public void Submit(byte[] fb)
    {
        lock (fbLock)
        {
            if (pendingFb != null) framesDropped++;
            pendingFb = fb;
        }
        fbReady.Set();
    }

    /// True when the encoder is idle, i.e. it is worth capturing another frame.
    public bool WantsFrame { get { lock (fbLock) return pendingFb == null; } }

    void EncodeLoop()
    {
        var t = new Stopwatch();
        while (running)
        {
            byte[] fb;
            lock (fbLock) { fb = pendingFb; pendingFb = null; }
            if (fb == null) { fbReady.WaitOne(50); continue; }
            try
            {
                t.Restart();
                byte[] payload = Display.Payload(fb, "fixed");
                t.Stop();
                encMsAvg = encMsAvg == 0 ? t.Elapsed.TotalMilliseconds
                                         : encMsAvg * 0.8 + t.Elapsed.TotalMilliseconds * 0.2;
                lock (plLock) pendingPayload = payload;
                plReady.Set();
                framesEncoded++;
            }
            catch (Exception ex) { LastError = "encode: " + ex.Message; Thread.Sleep(100); }
        }
    }

    void WriteLoop()
    {
        var t = new Stopwatch();
        long nextFrameDue = 0, nextByteDue = 0;
        while (running)
        {
            byte[] payload;
            lock (plLock) { payload = pendingPayload; pendingPayload = null; }
            if (payload == null) { plReady.WaitOne(50); continue; }

            if (TargetFps > 0)
            {
                int w = (int)(nextFrameDue - sw.ElapsedMilliseconds);
                if (w > 0) Thread.Sleep(w);
            }
            if (MaxKBps > 0)
            {
                int w = (int)(nextByteDue - sw.ElapsedMilliseconds);
                if (w > 0) Thread.Sleep(w);
            }

            byte[] hdr = Display.Header(payload.Length, firstFrame);
            long t0 = sw.ElapsedMilliseconds;
            t.Restart();
            if (!Usb.Write(0x01, hdr, hdr.Length)) { LastError = "header write failed"; break; }
            if (!Usb.Write(0x01, payload, payload.Length)) { LastError = "payload write failed"; break; }
            t.Stop();
            wrMsAvg = wrMsAvg == 0 ? t.Elapsed.TotalMilliseconds
                                   : wrMsAvg * 0.8 + t.Elapsed.TotalMilliseconds * 0.2;
            firstFrame = false;
            framesSent++;
            bytesSent += payload.Length + 512;

            if (TargetFps > 0) nextFrameDue = t0 + (long)(1000.0 / TargetFps);
            if (MaxKBps > 0)
                nextByteDue = t0 + (long)((payload.Length + 512) / (MaxKBps * 1024.0) * 1000.0);
        }
    }

    public string StatusLine()
    {
        return string.Format("{0:f1} fps{1}  -  {2:f0} kB/s  -  enc {3:f0} ms  wr {4:f0} ms",
            Fps, TargetFps > 0 ? "/" + TargetFps.ToString("f0") : "", KBps, EncodeMs, WriteMs);
    }
}
