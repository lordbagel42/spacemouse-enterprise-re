// Fixed-Huffman (BTYPE=01) raw DEFLATE encoder with LZ77 matching.
// The SpaceMouse Enterprise firmware's inflate only accepts stored and
// fixed-Huffman blocks, which is why 3Dconnexion calls deflateInit2_ with
// strategy = Z_FIXED (4).
using System;
using System.IO;

static class DeflateFixed
{
    // ---- deflate length/distance tables ------------------------------------
    static readonly int[] LenBase = {
        3,4,5,6,7,8,9,10,11,13,15,17,19,23,27,31,35,43,51,59,67,83,99,115,131,163,195,227,258 };
    static readonly int[] LenExtra = {
        0,0,0,0,0,0,0,0,1,1,1,1,2,2,2,2,3,3,3,3,4,4,4,4,5,5,5,5,0 };
    static readonly int[] DistBase = {
        1,2,3,4,5,7,9,13,17,25,33,49,65,97,129,193,257,385,513,769,
        1025,1537,2049,3073,4097,6145,8193,12289,16385,24577 };
    static readonly int[] DistExtra = {
        0,0,0,0,1,1,2,2,3,3,4,4,5,5,6,6,7,7,8,8,9,9,10,10,11,11,12,12,13,13 };

    const int MinMatch = 3, MaxMatch = 258, WBits = 15, WSize = 1 << WBits;
    const int HashBits = 16, HashSize = 1 << HashBits;

    class BitW
    {
        MemoryStream ms = new MemoryStream();
        uint acc; int nbits;
        /// Write n bits of v, least-significant bit first (deflate bit order).
        public void Bits(int v, int n)
        {
            acc |= (uint)(v & ((1 << n) - 1)) << nbits;
            nbits += n;
            while (nbits >= 8) { ms.WriteByte((byte)(acc & 0xFF)); acc >>= 8; nbits -= 8; }
        }
        /// Write a Huffman code: its most-significant bit goes out first.
        public void Huff(int code, int len)
        {
            int r = 0;
            for (int i = 0; i < len; i++) { r = (r << 1) | ((code >> i) & 1); }
            Bits(r, len);
        }
        public void AlignByte() { if (nbits > 0) { ms.WriteByte((byte)(acc & 0xFF)); acc = 0; nbits = 0; } }
        public byte[] ToArray() { AlignByte(); return ms.ToArray(); }
    }

    static void LitLen(BitW w, int sym)
    {
        // fixed literal/length code table (RFC 1951 section 3.2.6)
        if (sym <= 143) w.Huff(0x30 + sym, 8);
        else if (sym <= 255) w.Huff(0x190 + sym - 144, 9);
        else if (sym <= 279) w.Huff(sym - 256, 7);
        else w.Huff(0xC0 + sym - 280, 8);
    }

    static int LenSym(int len)
    {
        for (int i = LenBase.Length - 1; i >= 0; i--) if (len >= LenBase[i]) return i;
        return 0;
    }
    static int DistSym(int d)
    {
        for (int i = DistBase.Length - 1; i >= 0; i--) if (d >= DistBase[i]) return i;
        return 0;
    }

    /// Encode as a single fixed-Huffman deflate block. chainLimit trades speed for ratio.
    public static int ChainLimit = ReadChainLimit();

    static int ReadChainLimit()
    {
        int c;
        if (int.TryParse(Environment.GetEnvironmentVariable("SME_CHAIN"), out c) && c > 0) return c;
        return 128;
    }

    public static byte[] Compress(byte[] data) { return Compress(data, ChainLimit); }

    public static byte[] Compress(byte[] data, int chainLimit)
    {
        var w = new BitW();
        w.Bits(1, 1);   // BFINAL = 1
        w.Bits(1, 2);   // BTYPE  = 01 (fixed Huffman)

        var head = new int[HashSize];
        var prev = new int[data.Length + 1];
        for (int i = 0; i < HashSize; i++) head[i] = -1;

        int pos = 0;
        while (pos < data.Length)
        {
            int bestLen, bestDist;
            FindMatch(data, head, prev, pos, chainLimit, out bestLen, out bestDist);
            Insert(data, head, prev, pos);        // each position is inserted exactly once

            // lazy matching: if a longer match starts one byte later, emit a literal now
            // and take the better match on the next iteration.
            if (bestLen >= MinMatch && bestLen < MaxMatch && pos + 1 < data.Length)
            {
                int nl, nd;
                FindMatch(data, head, prev, pos + 1, chainLimit, out nl, out nd);
                if (nl > bestLen) { LitLen(w, data[pos]); pos++; continue; }
            }

            if (bestLen >= MinMatch)
            {
                int ls = LenSym(bestLen);
                LitLen(w, 257 + ls);
                if (LenExtra[ls] > 0) w.Bits(bestLen - LenBase[ls], LenExtra[ls]);
                int ds = DistSym(bestDist);
                w.Huff(ds, 5);
                if (DistExtra[ds] > 0) w.Bits(bestDist - DistBase[ds], DistExtra[ds]);
                for (int i = 1; i < bestLen; i++) Insert(data, head, prev, pos + i);
                pos += bestLen;
            }
            else
            {
                LitLen(w, data[pos]);
                pos++;
            }
        }
        LitLen(w, 256);   // end of block
        return w.ToArray();
    }

    /// Scanline length in bytes. Screen content repeats vertically far more than a
    /// 3-byte hash chain will discover: flat-colour runs flood the chain with recent
    /// positions, so the candidate one row up (the most valuable one for UI content)
    /// is never reached. Try those distances explicitly.
    public static int RowStride = 1280;      // 640 px * 2 bytes
    public static int RowCandidates = 4;     // how many rows up to probe

    static void FindMatch(byte[] data, int[] head, int[] prev, int pos, int chainLimit,
                          out int bestLen, out int bestDist)
    {
        bestLen = 0; bestDist = 0;
        if (pos + MinMatch > data.Length) return;
        int maxLen = Math.Min(MaxMatch, data.Length - pos);

        // explicit vertical candidates first, so bestLen is already long and the
        // hash-chain loop's cheap-reject test rules most candidates out immediately
        if (RowStride > 0)
        {
            for (int k = 1; k <= RowCandidates; k++)
            {
                int d = RowStride * k;
                if (d > pos || d > WSize) break;
                int c = pos - d;
                int l = 0;
                while (l < maxLen && data[c + l] == data[pos + l]) l++;
                if (l > bestLen) { bestLen = l; bestDist = d; }
            }
            if (bestLen >= maxLen) return;
        }

        int cand = head[Hash(data, pos)];
        int chain = 0;
        while (cand >= 0 && chain++ < chainLimit)
        {
            int dist = pos - cand;
            if (dist <= 0 || dist > WSize) break;
            if (data[cand + bestLen] == data[pos + bestLen])       // cheap reject
            {
                int l = 0;
                while (l < maxLen && data[cand + l] == data[pos + l]) l++;
                if (l > bestLen) { bestLen = l; bestDist = dist; if (l >= maxLen) break; }
            }
            cand = prev[cand];
        }
    }

    static int Hash(byte[] d, int p)
    {
        return ((d[p] << 10) ^ (d[p + 1] << 5) ^ d[p + 2]) & (HashSize - 1);
    }

    static void Insert(byte[] d, int[] head, int[] prev, int p)
    {
        if (p + MinMatch > d.Length) return;
        int h = Hash(d, p);
        prev[p] = head[h];
        head[h] = p;
    }

    /// Round-trip the stream through .NET's inflater to prove it is valid deflate.
    public static bool Verify(byte[] deflated, byte[] original)
    {
        try
        {
            using (var ms = new MemoryStream(deflated))
            using (var ds = new System.IO.Compression.DeflateStream(ms, System.IO.Compression.CompressionMode.Decompress))
            using (var outp = new MemoryStream())
            {
                var buf = new byte[65536];
                int n;
                while ((n = ds.Read(buf, 0, buf.Length)) > 0) outp.Write(buf, 0, n);
                var got = outp.ToArray();
                if (got.Length != original.Length) { Console.WriteLine("  VERIFY: length {0} != {1}", got.Length, original.Length); return false; }
                for (int i = 0; i < got.Length; i++)
                    if (got[i] != original[i]) { Console.WriteLine("  VERIFY: mismatch at {0}", i); return false; }
                return true;
            }
        }
        catch (Exception e) { Console.WriteLine("  VERIFY: inflate threw " + e.Message); return false; }
    }
}
