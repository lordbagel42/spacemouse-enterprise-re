// SmeBench - measure encoder payload size and CPU cost on real content, with no USB
// involved, so encoder changes can be evaluated quickly.
//
// Payload size is what limits frame rate: frame_time ~= 13.3 ms + payload / 270 kB/s.
//
// Build: csc /unsafe /main:BenchMain /out:SmeBench.exe
//          SmeBench.cs SmeDisplay.cs SmeToolLib.cs DeflateFixed.cs SmeWidget.cs
//          /r:System.Drawing.dll
using System;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Imaging;

class BenchMain
{
    const double FixedMs = 13.3, KBps = 270.0;

    static double FpsFor(int payload)
    {
        double ms = FixedMs + (payload + 512) / (KBps * 1024.0) * 1000.0;
        return 1000.0 / ms;
    }

    static Bitmap Grab(Rectangle rc)
    {
        var bmp = new Bitmap(rc.Width, rc.Height, PixelFormat.Format24bppRgb);
        using (var g = Graphics.FromImage(bmp))
            g.CopyFromScreen(rc.X, rc.Y, 0, 0, new Size(rc.Width, rc.Height), CopyPixelOperation.SourceCopy);
        return bmp;
    }

    static void Row(string label, byte[] fb, int chain, int rowCand, int posterize)
    {
        DeflateFixed.ChainLimit = chain;
        DeflateFixed.RowCandidates = rowCand;
        var sw = new Stopwatch();
        byte[] payload = null;
        int reps = 3;
        sw.Start();
        for (int i = 0; i < reps; i++) payload = Display.Payload(fb, "fixed");
        sw.Stop();
        double ms = sw.Elapsed.TotalMilliseconds / reps;
        bool ok = DeflateFixed.Verify(
            SliceDeflate(payload), fb);
        Console.WriteLine("{0,-34} {1,8} B  {2,6:f1}x  enc {3,6:f1} ms  -> {4,5:f1} fps{5}",
            label, payload.Length, (double)Display.RAW / payload.Length, ms,
            Math.Min(FpsFor(payload.Length), 1000.0 / Math.Max(ms, 0.01)),
            ok ? "" : "   *** INVALID ***");
    }

    /// strip the 4-byte adler32 that Payload() appends, leaving the raw deflate stream
    static byte[] SliceDeflate(byte[] payload)
    {
        var d = new byte[payload.Length - 4];
        Buffer.BlockCopy(payload, 0, d, 0, d.Length);
        return d;
    }

    static int Main(string[] args)
    {
        Rectangle rc = new Rectangle(0, 0, Display.W, Display.H);
        string what = args.Length > 0 ? args[0] : "screen";
        if (args.Length >= 5)
            rc = new Rectangle(int.Parse(args[1]), int.Parse(args[2]), int.Parse(args[3]), int.Parse(args[4]));

        Bitmap src;
        if (what == "widget") { src = SmeWidget.Render(); Display.Fit = Display.FitMode.Native; }
        else if (what == "file") { src = new Bitmap(args[1]); Display.Fit = Display.FitMode.Letterbox; }
        else { src = Grab(rc); Display.Fit = Display.FitMode.Native; }

        Console.WriteLine("source: {0}  ({1}x{2})   panel 640x150, framebuffer {3} B",
            what, src.Width, src.Height, Display.RAW);
        Console.WriteLine("model: frame_ms = {0} + payload/{1} kB/s ; 30 fps needs payload <= {2:f0} B\n",
            FixedMs, KBps, (1000.0 / 30 - FixedMs) * KBps * 1024.0 / 1000.0 - 512);

        Console.WriteLine("{0,-34} {1,10}  {2,7}  {3,13}      {4}", "variant", "payload", "ratio", "encode", "est fps");
        Console.WriteLine(new string('-', 96));

        foreach (int post in new[] { 0, 1, 2, 3 })
        {
            Display.Posterize = post;
            byte[] fb;
            using (var b = new Bitmap(src)) fb = Display.FromBitmap(b);
            string tag = post == 0 ? "posterize=0 (exact)" : "posterize=" + post;
            Row(tag + ", rows=0, chain=128", fb, 128, 0, post);
            Row(tag + ", rows=4, chain=128", fb, 128, 4, post);
            Row(tag + ", rows=4, chain=16 ", fb, 16, 4, post);
            Row(tag + ", rows=8, chain=32 ", fb, 32, 8, post);
            Console.WriteLine();
        }
        src.Dispose();
        return 0;
    }
}
