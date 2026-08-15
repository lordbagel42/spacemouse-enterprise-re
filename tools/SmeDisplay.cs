// SmeDisplay - drive the SpaceMouse Enterprise 640x150 LCD over its vendor bulk endpoint.
// Build: csc /out:SmeDisplay.exe SmeDisplay.cs SmeToolLib.cs /r:System.Drawing.dll
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Imaging;
using System.IO;
using System.IO.Compression;

static class Display
{
    public const int W = 640, H = 150;
    public const int RAW = 192512;          // 0x2F000: 640*150*2 = 192000 + 512 slack
    public const int PIXELS = W * H * 2;    // 192000

    // pixels trimmed off the source before scaling (e.g. to drop a watermark)
    public static int CropBottom = 0, CropTop = 0, CropLeft = 0, CropRight = 0;
    public static double Zoom = 1.0;

    /// How a source larger/differently-shaped than 640x150 is mapped onto the panel.
    public enum FitMode
    {
        Letterbox,  // scale to fit entirely, black bars (default)
        Width,      // scale to 640 wide, crop the overflow height (keeps text readable)
        Stretch,    // ignore aspect ratio
        Native      // no scaling: 1:1 pixels, centred, cropped if too big
    }
    public static FitMode Fit = FitMode.Letterbox;
    public static int NativeOffsetY = 0;   // for Width mode: which scanline to start at

    /// Bits to discard from each channel after 565 quantisation (0..3).
    /// Antialiased text and gradients produce dozens of near-identical shades, which
    /// fixed-Huffman deflate must spend 8-9 bits on per literal. Collapsing them into
    /// flat runs shrinks the payload a lot, which is what actually limits frame rate.
    public static int Posterize = 0;

    // ---- framebuffer construction ------------------------------------------
    // BGR565: v = ((B>>3)<<11) | ((G>>2)<<5) | (R>>3)   (little-endian in buffer)
    // Reused scratch surface: allocating a 640x150 bitmap per frame is a real cost at
    // 30 fps. ThreadStatic because each producer thread renders independently.
    [ThreadStatic] static Bitmap scratch;
    [ThreadStatic] static Graphics scratchG;

    public static byte[] FromBitmap(Bitmap src)
    {
        var fb = new byte[RAW];
        FromBitmapInto(src, fb);
        return fb;
    }

    /// Fill a caller-owned framebuffer, avoiding a 192 kB allocation per frame.
    /// Only the first PIXELS bytes are written; the 512-byte tail is don't-care.
    public static void FromBitmapInto(Bitmap src, byte[] fb)
    {
        var srcRect = new Rectangle(CropLeft, CropTop,
            Math.Max(1, src.Width - CropLeft - CropRight),
            Math.Max(1, src.Height - CropTop - CropBottom));
        if (scratch == null)
        {
            scratch = new Bitmap(W, H, PixelFormat.Format24bppRgb);
            scratchG = Graphics.FromImage(scratch);
        }
        var bmp = scratch;
        {
            {
                var g = scratchG;
                g.Clear(Color.Black);
                g.InterpolationMode = Fit == FitMode.Native
                    ? System.Drawing.Drawing2D.InterpolationMode.NearestNeighbor
                    : System.Drawing.Drawing2D.InterpolationMode.HighQualityBicubic;
                g.PixelOffsetMode = System.Drawing.Drawing2D.PixelOffsetMode.Half;
                switch (Fit)
                {
                    case FitMode.Stretch:
                        g.DrawImage(src, new Rectangle(0, 0, W, H), srcRect, GraphicsUnit.Pixel);
                        break;

                    case FitMode.Width:
                    {
                        // scale so the source width fills 640, then take a 150px tall slice
                        double s = (double)W / srcRect.Width * Zoom;
                        int dh = (int)Math.Round(srcRect.Height * s);
                        int srcSliceH = (int)Math.Round(H / s);
                        if (srcSliceH > srcRect.Height) srcSliceH = srcRect.Height;
                        int oy = Math.Max(0, Math.Min(NativeOffsetY, srcRect.Height - srcSliceH));
                        var sr = new Rectangle(srcRect.X, srcRect.Y + oy, srcRect.Width, srcSliceH);
                        int destH = Math.Min(H, dh);
                        g.DrawImage(src, new Rectangle(0, 0, W, destH), sr, GraphicsUnit.Pixel);
                        break;
                    }

                    case FitMode.Native:
                    {
                        // 1:1 pixels, centred; crop whatever does not fit
                        int cw = Math.Min(W, srcRect.Width), ch = Math.Min(H, srcRect.Height);
                        var sr = new Rectangle(srcRect.X + (srcRect.Width - cw) / 2,
                                               srcRect.Y + (srcRect.Height - ch) / 2, cw, ch);
                        g.DrawImage(src, new Rectangle((W - cw) / 2, (H - ch) / 2, cw, ch),
                                    sr, GraphicsUnit.Pixel);
                        break;
                    }

                    default:
                    {
                        double s = Math.Min((double)W / srcRect.Width, (double)H / srcRect.Height) * Zoom;
                        int dw = (int)Math.Round(srcRect.Width * s), dh = (int)Math.Round(srcRect.Height * s);
                        g.DrawImage(src, new Rectangle((W - dw) / 2, (H - dh) / 2, dw, dh),
                                    srcRect, GraphicsUnit.Pixel);
                        break;
                    }
                }
                // MUST flush before reading the pixels. GDI+ batches drawing, and this
                // Graphics is cached across frames rather than disposed, so nothing else
                // forces the batch out. Without this LockBits sees partially drawn or
                // stale content, which shows up as garbled pixels on the panel.
                g.Flush(System.Drawing.Drawing2D.FlushIntention.Sync);
            }
            var bd = bmp.LockBits(new Rectangle(0, 0, W, H), ImageLockMode.ReadOnly, PixelFormat.Format24bppRgb);
            try
            {
                unsafe
                {
                    int q = Math.Max(0, Math.Min(3, Posterize));
                    int m5 = (0x1F >> q) << q;          // keep the top 5-q bits
                    int m6 = (0x3F >> q) << q;
                    byte* p = (byte*)bd.Scan0;
                    for (int y = 0; y < H; y++)
                    {
                        byte* row = p + y * bd.Stride;
                        int o = y * W * 2;
                        for (int x = 0; x < W; x++)
                        {
                            byte b = row[x * 3 + 0], gg = row[x * 3 + 1], r = row[x * 3 + 2];
                            int v = (((b >> 3) & m5) << 11) | (((gg >> 2) & m6) << 5) | ((r >> 3) & m5);
                            fb[o + x * 2] = (byte)(v & 0xFF);
                            fb[o + x * 2 + 1] = (byte)(v >> 8);
                        }
                    }
                }
            }
            finally { bmp.UnlockBits(bd); }
        }
    }

    public static byte[] Solid(Color c)
    {
        var fb = new byte[RAW];
        int v = ((c.B >> 3) << 11) | ((c.G >> 2) << 5) | (c.R >> 3);
        for (int i = 0; i < PIXELS; i += 2) { fb[i] = (byte)(v & 0xFF); fb[i + 1] = (byte)(v >> 8); }
        return fb;
    }

    // ---- deflate variants ---------------------------------------------------
    public static uint Adler32(byte[] d)
    {
        uint a = 1, b = 0;
        foreach (byte x in d) { a = (a + x) % 65521; b = (b + a) % 65521; }
        return (b << 16) | a;
    }

    /// Raw deflate using only STORED blocks - decodable by any inflate.
    public static byte[] DeflateStored(byte[] data)
    {
        var ms = new MemoryStream();
        int off = 0;
        while (off < data.Length)
        {
            int n = Math.Min(65535, data.Length - off);
            bool last = (off + n) >= data.Length;
            ms.WriteByte((byte)(last ? 1 : 0));       // BFINAL, BTYPE=00, pad to byte
            ms.WriteByte((byte)(n & 0xFF)); ms.WriteByte((byte)(n >> 8));
            int nl = ~n & 0xFFFF;
            ms.WriteByte((byte)(nl & 0xFF)); ms.WriteByte((byte)(nl >> 8));
            ms.Write(data, off, n);
            off += n;
        }
        return ms.ToArray();
    }

    /// Raw deflate via .NET (dynamic Huffman blocks).
    public static byte[] DeflateNet(byte[] data)
    {
        var ms = new MemoryStream();
        using (var ds = new DeflateStream(ms, CompressionMode.Compress, true))
            ds.Write(data, 0, data.Length);
        return ms.ToArray();
    }

    public static bool VerifyFixed = false;

    /// Payload = raw deflate stream + adler32(BE), i.e. a zlib stream minus its 2-byte header.
    public static byte[] Payload(byte[] fb, string mode)
    {
        byte[] def;
        if (mode == "stored") def = DeflateStored(fb);
        else if (mode == "net") def = DeflateNet(fb);
        else
        {
            def = DeflateFixed.Compress(fb);
            if (VerifyFixed && !DeflateFixed.Verify(def, fb))
                throw new Exception("fixed-huffman stream failed self-verification");
        }
        uint ad = Adler32(fb);
        var outp = new byte[def.Length + 4];
        Buffer.BlockCopy(def, 0, outp, 0, def.Length);
        outp[def.Length + 0] = (byte)(ad >> 24);
        outp[def.Length + 1] = (byte)(ad >> 16);
        outp[def.Length + 2] = (byte)(ad >> 8);
        outp[def.Length + 3] = (byte)ad;
        return outp;
    }

    public static byte[] Header(int payloadLen, bool first)
    {
        var h = new byte[512];
        h[0] = (byte)(first ? 0x15 : 0x11);   // 0x01 = compressed, 0x04 = first frame after open
        h[1] = 0x0f;
        h[2] = (byte)(payloadLen & 0xFF);
        h[3] = (byte)((payloadLen >> 8) & 0xFF);
        h[4] = (byte)((payloadLen >> 16) & 0xFF);
        h[5] = (byte)((payloadLen >> 24) & 0xFF);
        h[11] = 0x3f; h[12] = 0x01;           // constants, identical on SpacePilot Pro
        h[13] = 0xef; h[14] = 0x00;
        h[15] = 0x0f;                         // 0x00 on SpacePilot Pro
        return h;
    }
}

class DisplayMain
{
    static bool first = true;

    static bool SendFrame(byte[] fb, string mode, bool verbose)
    {
        byte[] payload = Display.Payload(fb, mode);
        byte[] hdr = Display.Header(payload.Length, first);
        if (verbose)
            Console.WriteLine("  header[0]=0x{0:x2} payload={1} bytes (ratio {2:f1}x, mode={3})",
                hdr[0], payload.Length, (double)Display.RAW / payload.Length, mode);
        if (!Usb.Write(0x01, hdr, hdr.Length)) { Console.WriteLine("  header write FAILED"); return false; }
        if (!Usb.Write(0x01, payload, payload.Length)) { Console.WriteLine("  payload write FAILED"); return false; }
        first = false;
        return true;
    }

    static int Main(string[] args)
    {
        if (args.Length == 0)
        {
            Console.WriteLine("usage: SmeDisplay solid <rrggbb> [mode]");
            Console.WriteLine("       SmeDisplay img <file> [mode]");
            Console.WriteLine("       SmeDisplay gif <file> [loops] [mode] [fps]");
            Console.WriteLine("       SmeDisplay bars [mode]");
            Console.WriteLine("  mode = fixed (default) | stored | net (dynamic huffman)");
            return 1;
        }
        Display.VerifyFixed = Environment.GetEnvironmentVariable("SME_VERIFY") == "1";
        // leading --opt=value flags
        var rest = new List<string>();
        foreach (var a in args)
        {
            if (a.StartsWith("--"))
            {
                int eq = a.IndexOf('=');
                string k = (eq < 0 ? a.Substring(2) : a.Substring(2, eq - 2)).ToLower();
                string v = eq < 0 ? "" : a.Substring(eq + 1);
                switch (k)
                {
                    case "crop-bottom": Display.CropBottom = int.Parse(v); break;
                    case "crop-top": Display.CropTop = int.Parse(v); break;
                    case "crop-left": Display.CropLeft = int.Parse(v); break;
                    case "crop-right": Display.CropRight = int.Parse(v); break;
                    case "zoom": Display.Zoom = double.Parse(v); break;
                    default: Console.WriteLine("unknown option --" + k); return 1;
                }
            }
            else rest.Add(a);
        }
        args = rest.ToArray();
        if (args.Length == 0) { Console.WriteLine("no command given"); return 1; }
        if (!Usb.Open()) return 2;
        try
        {
            string mode = "fixed";
            switch (args[0])
            {
                case "solid":
                {
                    int rgb = Convert.ToInt32(args[1], 16);
                    if (args.Length > 2) mode = args[2];
                    var c = Color.FromArgb((rgb >> 16) & 0xFF, (rgb >> 8) & 0xFF, rgb & 0xFF);
                    Console.WriteLine("solid " + c);
                    return SendFrame(Display.Solid(c), mode, true) ? 0 : 3;
                }
                case "bars":
                {
                    if (args.Length > 1) mode = args[1];
                    using (var bmp = new Bitmap(Display.W, Display.H, PixelFormat.Format24bppRgb))
                    {
                        Color[] cols = { Color.White, Color.Yellow, Color.Cyan, Color.Lime,
                                         Color.Magenta, Color.Red, Color.Blue, Color.Black };
                        using (var g = Graphics.FromImage(bmp))
                            for (int i = 0; i < cols.Length; i++)
                                using (var br = new SolidBrush(cols[i]))
                                    g.FillRectangle(br, i * Display.W / cols.Length, 0,
                                        Display.W / cols.Length, Display.H);
                        Console.WriteLine("colour bars (left->right: white yellow cyan green magenta red blue black)");
                        return SendFrame(Display.FromBitmap(bmp), mode, true) ? 0 : 3;
                    }
                }
                case "bench":
                {
                    // alternate two solid colours: payload is tiny, so whatever fps this
                    // reaches is the device's own per-frame cost, not transfer time.
                    int reps = args.Length > 1 ? int.Parse(args[1]) : 100;
                    if (args.Length > 2) mode = args[2];
                    var a = Display.Payload(Display.Solid(Color.FromArgb(0, 0, 40)), mode);
                    var b = Display.Payload(Display.Solid(Color.FromArgb(40, 0, 0)), mode);
                    var ha = Display.Header(a.Length, false);
                    var hb = Display.Header(b.Length, false);
                    Console.WriteLine("bench: {0} frames, payload {1}/{2} bytes", reps, a.Length, b.Length);
                    var sw2 = new Stopwatch(); sw2.Start();
                    for (int i = 0; i < reps; i++)
                    {
                        var h = (i & 1) == 0 ? ha : hb; var p = (i & 1) == 0 ? a : b;
                        if (!Usb.Write(0x01, h, h.Length)) return 3;
                        if (!Usb.Write(0x01, p, p.Length)) return 3;
                    }
                    sw2.Stop();
                    Console.WriteLine("  {0} frames in {1} ms => {2:f1} fps ({3:f1} ms/frame)",
                        reps, sw2.ElapsedMilliseconds, reps * 1000.0 / Math.Max(sw2.ElapsedMilliseconds, 1),
                        sw2.ElapsedMilliseconds / (double)reps);
                    return 0;
                }
                case "img":
                {
                    if (args.Length > 2) mode = args[2];
                    using (var src = new Bitmap(args[1]))
                    {
                        Console.WriteLine("image {0} ({1}x{2})", args[1], src.Width, src.Height);
                        return SendFrame(Display.FromBitmap(src), mode, true) ? 0 : 3;
                    }
                }
                case "gif":
                {
                    int loops = args.Length > 2 ? int.Parse(args[2]) : 1;
                    if (args.Length > 3) mode = args[3];
                    double fps = args.Length > 4 ? double.Parse(args[4]) : 0;
                    using (var img = Image.FromFile(args[1]))
                    {
                        var dim = new FrameDimension(img.FrameDimensionsList[0]);
                        int n = img.GetFrameCount(dim);
                        // per-frame delays live in PropertyTagFrameDelay (0x5100), 1/100 s each
                        int[] delays = new int[n];
                        try
                        {
                            var pi = img.GetPropertyItem(0x5100);   // PropertyTagFrameDelay, 1/100 s per frame
                            int cnt = pi.Value.Length / 4;
                            for (int i = 0; i < n; i++)
                            {
                                int d = cnt > 0 ? BitConverter.ToInt32(pi.Value, (i % cnt) * 4) : 10;
                                delays[i] = d <= 0 ? 10 : d;
                            }
                        }
                        catch { for (int i = 0; i < n; i++) delays[i] = 10; }

                        Console.WriteLine("gif {0}: {1} frames, {2}x{3}", args[1], n, img.Width, img.Height);
                        // pre-render + pre-compress every frame so playback is transfer-bound only
                        var frames = new List<byte[]>();
                        var heads = new List<byte[]>();
                        for (int i = 0; i < n; i++)
                        {
                            img.SelectActiveFrame(dim, i);
                            using (var bmp = new Bitmap(img))
                            {
                                byte[] fb = Display.FromBitmap(bmp);
                                byte[] pl = Display.Payload(fb, mode);
                                frames.Add(pl);
                                // plain 0x11 header: setting the 0x04 "first frame" bit makes the
                                // device play its slide-in transition, which looks like a bar
                                // wiping up the panel. Only ever want that on the very first frame.
                                heads.Add(Display.Header(pl.Length, false));
                            }
                        }
                        long total = 0; foreach (var f in frames) total += f.Length;
                        Console.WriteLine("  pre-encoded, avg payload {0} bytes ({1:f1}x compression)",
                            total / n, (double)Display.RAW / (total / (double)n));

                        var sw = new Stopwatch(); sw.Start();
                        int sent = 0;
                        for (int l = 0; l < loops; l++)
                            for (int i = 0; i < n; i++)
                            {
                                var hdr = (l == 0 && i == 0)
                                    ? Display.Header(frames[i].Length, true) : heads[i];
                                if (!Usb.Write(0x01, hdr, hdr.Length)) return 3;
                                if (!Usb.Write(0x01, frames[i], frames[i].Length)) return 3;
                                sent++;
                                if (fps > 0)
                                {
                                    double due = sent * 1000.0 / fps;
                                    int wait = (int)(due - sw.ElapsedMilliseconds);
                                    if (wait > 0) System.Threading.Thread.Sleep(wait);
                                }
                                else if (delays[i] > 1)
                                    System.Threading.Thread.Sleep(delays[i] * 10);
                            }
                        sw.Stop();
                        Console.WriteLine("  sent {0} frames in {1} ms => {2:f1} fps",
                            sent, sw.ElapsedMilliseconds, sent * 1000.0 / Math.Max(sw.ElapsedMilliseconds, 1));
                        return 0;
                    }
                }
            }
        }
        finally { Usb.Close(); }
        return 0;
    }
}
