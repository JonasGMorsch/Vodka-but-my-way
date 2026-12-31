// What the shader files of the Radeon native renderer need beside the two pack makers: C# 5, which every Windows compiles by itself (Add-Type). make-pack.ps1 loads it.
// It takes the place of the Python scripts of before 30 December 2026 and writes the same files to the bit.
// SPDX-License-Identifier: GPL-3.0-or-later
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Runtime.InteropServices;
using System.Security.Cryptography;
using System.Text;
using System.Text.RegularExpressions;
using System.Threading;
using System.Threading.Tasks;

namespace VodkaPack
{
    // A program that has not the shape a step is for: it stays as it is
    public class No : Exception { public No(string why) : base(why) { } }
    // The assembler or the validator says no
    public class Refused : Exception { public Refused(string why) : base(why) { } }

    // The DirectX shader compiler's own libraries, called directly
    public class Dxc
    {
        [DllImport("kernel32", CharSet = CharSet.Unicode, SetLastError = true)] static extern IntPtr LoadLibraryEx(string name, IntPtr zero, uint flags);
        [DllImport("kernel32", CharSet = CharSet.Ansi)] static extern IntPtr GetProcAddress(IntPtr module, string name);
        [UnmanagedFunctionPointer(CallingConvention.StdCall)] delegate int Create(ref Guid c, ref Guid i, out IntPtr o);
        [UnmanagedFunctionPointer(CallingConvention.StdCall)] delegate uint Release(IntPtr o);
        [UnmanagedFunctionPointer(CallingConvention.StdCall)] delegate IntPtr GetPointer(IntPtr o);
        [UnmanagedFunctionPointer(CallingConvention.StdCall)] delegate UIntPtr GetSize(IntPtr o);
        [UnmanagedFunctionPointer(CallingConvention.StdCall)] delegate int FromMemory(IntPtr o, byte[] data, uint size, uint page, out IntPtr blob);
        [UnmanagedFunctionPointer(CallingConvention.StdCall)] delegate int OneIn(IntPtr o, IntPtr blob, out IntPtr result);
        [UnmanagedFunctionPointer(CallingConvention.StdCall)] delegate int Validate(IntPtr o, IntPtr blob, uint flags, out IntPtr result);
        [UnmanagedFunctionPointer(CallingConvention.StdCall)] delegate int GetStatus(IntPtr o, out int status);
        [UnmanagedFunctionPointer(CallingConvention.StdCall)] delegate int GetBlob(IntPtr o, out IntPtr blob);
        static Create compiler, signer;
        static Guid cLibrary = new Guid("6245d6af-66e0-48fd-80b4-4d271796748c"), iLibrary = new Guid("e5204dc7-d18c-4c3c-bdfb-851673980fe7"), cAssembler = new Guid("d728db68-f903-4f80-94cd-dccf76ec7151"), iAssembler = new Guid("091f7a26-1c1f-4948-904b-e6e3a8a771d5"),
            cValidator = new Guid("8ca3e215-f728-4cf3-8cdd-88af917587a1"), iValidator = new Guid("a6e82bd2-1fd7-4826-9811-2857e797f49a"), cCompiler = new Guid("73e22d93-e6ce-47f3-b5bf-f0664f39c1b0"), iCompiler = new Guid("8c210bf3-011f-4422-8d70-6f9acb8db617");

        public static void Open(string folder)
        {
            if (compiler != null) return;
            signer = Entry(Path.Combine(folder, "dxil.dll")); compiler = Entry(Path.Combine(folder, "dxcompiler.dll"));
        }
        static Create Entry(string file)
        {
            IntPtr m = LoadLibraryEx(file, IntPtr.Zero, 8); if (m == IntPtr.Zero) throw new IOException(file + " does not load (" + Marshal.GetLastWin32Error() + ")");
            return (Create)Marshal.GetDelegateForFunctionPointer(GetProcAddress(m, "DxcCreateInstance"), typeof(Create));
        }
        static T Method<T>(IntPtr o, int number) { return (T)(object)Marshal.GetDelegateForFunctionPointer(Marshal.ReadIntPtr(Marshal.ReadIntPtr(o), number * IntPtr.Size), typeof(T)); }
        static void Free(IntPtr o) { if (o != IntPtr.Zero) Method<Release>(o, 2)(o); }
        static void Good(int r, string what) { if (r != 0) throw new InvalidOperationException(what + " 0x" + r.ToString("x8")); }
        static IntPtr New(Create from, Guid c, Guid i) { IntPtr o; Good(from(ref c, ref i, out o), "DxcCreateInstance"); return o; }
        static byte[] Bytes(IntPtr blob) { var b = new byte[(int)Method<GetSize>(blob, 4)(blob)]; Marshal.Copy(Method<GetPointer>(blob, 3)(blob), b, 0, b.Length); return b; }
        // (A copy of its own, method 7. Method 6 only borrows the memory, and the garbage collector moves ours while it is read: programs that "cannot be read", and a crash.)
        static IntPtr Blob(byte[] data, uint page)
        {
            IntPtr lib = New(compiler, cLibrary, iLibrary), b; try { Good(Method<FromMemory>(lib, 7)(lib, data, (uint)data.Length, page, out b), "blob"); return b; } finally { Free(lib); }
        }
        static byte[] Result(IntPtr o, string who)
        {
            int status; Method<GetStatus>(o, 3)(o, out status); IntPtr x;
            if (status != 0) { Method<GetBlob>(o, 5)(o, out x); string s = Encoding.GetEncoding(28591).GetString(Bytes(x)); Free(x); throw new Refused(who + ": " + (s.Length > 1500 ? s.Substring(0, 1500) : s)); }
            Method<GetBlob>(o, 4)(o, out x); byte[] b = x == IntPtr.Zero ? null : Bytes(x); Free(x); return b;
        }
        // What `dxc -dumpbin` prints
        public static string Text(byte[] program)
        {
            IntPtr c = New(compiler, cCompiler, iCompiler), b = Blob(program, 0), t = IntPtr.Zero;
            try { Good(Method<OneIn>(c, 5)(c, b, out t), "disassembler"); return Encoding.UTF8.GetString(Bytes(t)).TrimEnd('\0').Replace("\r\n", "\n"); } finally { Free(t); Free(b); Free(c); }
        }
        public static byte[] Assemble(string text)
        {
            IntPtr a = New(compiler, cAssembler, iAssembler), b = Blob(new UTF8Encoding(false).GetBytes(text), 65001), o = IntPtr.Zero;
            try { Good(Method<OneIn>(a, 3)(a, b, out o), "assembler"); return Result(o, "assembler"); } finally { Free(o); Free(b); Free(a); }
        }
        // Validates, and signs in place
        public static byte[] Sign(byte[] program)
        {
            IntPtr v = New(signer, cValidator, iValidator), b = Blob(program, 0), o = IntPtr.Zero;
            try { Good(Method<Validate>(v, 3)(v, b, 1, out o), "validator"); Result(o, "validator"); return Bytes(b); } finally { Free(o); Free(b); Free(v); }
        }
        public static byte[] Make(string text) { return Sign(Assemble(text)); }
    }

    public class Row { public ulong Hash; public byte Stage, Form; public long At; public int Code, Data; public byte[] Raw; public string Name { get { return Hash.ToString("x16"); } } }

    // A pack of the renderer (HUSTLER2). Read whole: about 900 MB, once
    public class Pack
    {
        public string File; public List<Row> Rows = new List<Row>(); Dictionary<Tuple<ulong, byte, byte>, Row> by = new Dictionary<Tuple<ulong, byte, byte>, Row>(); FileStream f;
        public Pack(string file)
        {
            File = file; f = new FileStream(file, FileMode.Open, FileAccess.Read, FileShare.Read); byte[] h = Read(0, 16); if (Encoding.ASCII.GetString(h, 0, 8) != "HUSTLER2") throw new InvalidDataException(file + " is not a pack of this renderer");
            int n = BitConverter.ToInt32(h, 8); byte[] t = Read(16, 56 * n);
            for (int i = 0; i < n; i++)
            {
                var raw = new byte[56]; Buffer.BlockCopy(t, 56 * i, raw, 0, 56);
                var r = new Row { Hash = BitConverter.ToUInt64(raw, 0), Stage = raw[8], Form = raw[9], At = BitConverter.ToInt64(raw, 16), Code = BitConverter.ToInt32(raw, 12), Data = BitConverter.ToInt32(raw, 48), Raw = raw };
                Rows.Add(r); by[Tuple.Create(r.Hash, r.Stage, r.Form)] = r;
            }
        }
        public byte[] Read(long at, int size) { var b = new byte[size]; lock (f) { f.Position = at; for (int n = 0; n < size;) { int k = f.Read(b, n, size - n); if (k == 0) throw new EndOfStreamException(File); n += k; } } return b; }
        public Row Find(string hash, byte stage) { Row r; by.TryGetValue(Tuple.Create(Convert.ToUInt64(hash, 16), stage, (byte)0), out r); return r; }
        public byte[] Bindings(Row r) { return Read(r.At, r.Data); }
        public byte[] Program(Row r) { return Read(r.At + r.Data, r.Code); }
        public void Close() { f.Close(); }
    }

    // Small helps, so that the steps read like what they do
    static class X
    {
        const RegexOptions M = RegexOptions.Multiline | RegexOptions.CultureInvariant, O = RegexOptions.CultureInvariant;
        static readonly System.Collections.Concurrent.ConcurrentDictionary<string, Regex> known = new System.Collections.Concurrent.ConcurrentDictionary<string, Regex>();
        static Regex R(string p, RegexOptions o) { return known.GetOrAdd((int)o + p, _ => new Regex(p, o)); }
        public static Match At(string s, string p) { return R("^(?:" + p + ")", O).Match(s); }         // at the beginning
        public static Match In(string s, string p) { return R(p, O).Match(s); }
        public static Match Line(string s, string p) { return new Regex(p, M).Match(s); }                // ^ and $ of each line; these patterns are made for one program
        public static IEnumerable<Match> All(string s, string p) { return R(p, O).Matches(s).Cast<Match>(); }
        public static IEnumerable<Match> Lines(string s, string p) { return R(p, M).Matches(s).Cast<Match>(); }
        public static string Sub(string s, string p, string to) { return R(p, O).Replace(s, to); }
        public static string Sub(string s, string p, MatchEvaluator to) { return R(p, O).Replace(s, to); }
        public static string SubLine(string s, string p, MatchEvaluator to, int most = -1) { return new Regex(p, M).Replace(s, to, most); }
        public static string G(this Match m, int i) { return m.Groups[i].Value; }
        public static int N(this Match m, int i) { return m.Groups[i].Success && m.Groups[i].Length > 0 ? int.Parse(m.Groups[i].Value) : 0; }
        public static string Esc(string s) { return Regex.Escape(s); }
        public static int Count(string s, string what) { int n = 0; for (int i = s.IndexOf(what, StringComparison.Ordinal); i >= 0; i = s.IndexOf(what, i + what.Length, StringComparison.Ordinal)) n++; return n; }
        public static string First(string s, string what, string to) { int i = s.IndexOf(what, StringComparison.Ordinal); return i < 0 ? s : s.Substring(0, i) + to + s.Substring(i + what.Length); }
        public static bool Has(this string s, string what) { return s.IndexOf(what, StringComparison.Ordinal) >= 0; }
        public static string Cut(string s, int n) { return s.Length > n ? s.Substring(0, n) : s; }
    }

    public static class Steps
    {
        const byte PIXEL = 2, COMPUTE = 3, MESH = 4;

        // ---- one layout of the lighting's tile list ----------------------------------------------------------------------------------------------------
        // The programs that read the list in the game's own layout (column in 8 bits, row from bit 8) are made to read the wide one (column in 9 bits, row from bit 9), which
        // `shaders/replace/b8f3f7979d6bbc50` writes. Otherwise every second row of tiles gets no light: striped shadows. Three instructions a program.
        static readonly string[] Readers = "1250dc0656b3c091 17829ac71aab4e8d 221925bf9ed4e06e 22f3f0f74693bff9 534b3645dd344ab2 693d1d787d4a22eb 7ec122fc9eedf367 813783478ebb80e6 a1b20bc47e3c9597 a41f0b553a07e79d afeea48bbb9913ad e8c962358d862e3f fb515ca95d694c18 ffd9788ba9fec033".Split(' ');
        static string Widen(string t)
        {
            var A = new Dictionary<string, string>(); var B = new Dictionary<string, string>(); var D = new Dictionary<string, string>();
            foreach (var m in X.Lines(t, @"^  (%\d+) = and i32 (%\d+), 255\b.*$")) A[m.G(2)] = m.Value;
            foreach (var m in X.Lines(t, @"^  (%\d+) = call i32 @dx\.op\.tertiary\.i32\(i32 52, i32 8, i32 8, i32 (%\d+)\).*$")) B[m.G(2)] = m.Value;
            foreach (var m in X.Lines(t, @"^  (%\d+) = lshr i32 (%\d+), 16\b.*$")) D[m.G(2)] = m.Value;
            foreach (var m in X.Lines(t, @"^  (%\d+) = call i32 @dx\.op\.tertiary\.i32\(i32 52, i32 16, i32 16, i32 (%\d+)\).*$")) D[m.G(2)] = m.Value;
            var both = A.Keys.Where(k => B.ContainsKey(k) && D.ContainsKey(k)).ToList(); if (both.Count != 1) throw new No(both.Count + " places");
            string v = both[0], a = A[v], b = B[v], d = D[v]; foreach (var l in new[] { a, b, d }) if (X.Count(t, l + "\n") != 1) throw new No("a line twice");
            t = t.Replace(a, a.Replace(v + ", 255", v + ", 511")).Replace(b, b.Replace("i32 8, i32 8,", "i32 8, i32 9,"));
            string n = d.Split(new[] { " = " }, StringSplitOptions.None)[0].Trim();
            return t.Replace(d, X.First(d, n + " = ", "%tile_kind = ") + "\n  " + n + " = or i32 %tile_kind, 1");
        }
        public static string WidenTiles(Pack pack, string to)
        {
            Directory.CreateDirectory(to); var bad = new List<string>();
            foreach (var h in Readers)
            {
                var r = pack.Find(h, COMPUTE); if (r == null) { bad.Add(h + " is not in the pack"); continue; }
                try { File.WriteAllBytes(Path.Combine(to, h + ".compute.dxil"), Dxc.Make(Widen(Dxc.Text(pack.Program(r))))); File.WriteAllBytes(Path.Combine(to, h + ".compute.bindings"), pack.Bindings(r)); }
                catch (No e) { bad.Add(h + " refused: " + e.Message); }
            }
            if (bad.Count > 0) throw new InvalidDataException(string.Join("; ", bad)); return Readers.Length + " of " + Readers.Length + " made";
        }

        // ---- hair and its shadows, for upscalers that are not the console's ------------------------------------------------------------------------------
        // The game takes a part of a pattern in each frame and leaves the mean of many frames to its console's upscaler. Others show the pattern where something moves.
        // Both changes go by the shape of the program, not by its numbers, and refuse one that looks otherwise.
        static List<string> MainOf(byte[] program, out string head, out string tail)
        {
            string t = Dxc.Text(program); int a = t.IndexOf("define void @main", StringComparison.Ordinal), z = a < 0 ? -1 : t.IndexOf("\n}", a, StringComparison.Ordinal); if (z < 0) throw new No("no main");
            head = t.Substring(0, a); tail = t.Substring(z); return t.Substring(a, z - a).Split('\n').ToList();
        }
        // Strands thinner than a pixel are drawn by dice of pixel, strand and frame. The dice of pixel and strand stay; over the frames they go round evenly, by steps of the golden ratio and
        // its like, so a few frames have a strand's true share. order: which step each of the dice takes, in the order they are thrown (-1: none).
        public static byte[] EvenDice(byte[] program, int[] order)
        {
            string head, tail, t = string.Join("\n", MainOf(program, out head, out tail)); long[] step = { 3518319155, 3242174889, 2447445415, 2654435769 };
            var m = X.Line(t, @"^  (%\d+) = add i32 (%\d+), (%\d+)[^\n]*\n(?:[^\n]*\n)?  %\d+ = add i32 \1, 37\b"); if (!m.Success || X.Lines(t, @"^  %\d+ = add i32 %\d+, 37\b").Count() != 1) throw new No("where the frame comes into the dice");
            string sum = m.G(1), strand = m.G(2), frame = m.G(3); Func<string, string, Match> made = (v, how) => X.Line(t, @"^  " + X.Esc(v) + " = " + how);
            var w = made(frame, @"bitcast float (%\d+) to i32"); var e = made(w.G(1), @"extractvalue .* (%\d+), 0\b"); var at = made(e.G(1), @"call .*rawBufferLoad.*i32 (%\d+), i32 undef, i8 1\b"); if (!w.Success || !e.Success || !at.Success || !made(at.G(1), "add i32 1520,").Success) throw new No("it is not the frame's number");
            // (Each of the dice: a fraction, times 52.98, of which the fraction again, kept below 1. Where the arithmetic is the console's to the bit, as for RX 7000, 0 times anything is asked for apart.)
            var what = new Dictionary<string, string>(); foreach (var l in X.Lines(t, @"^  (%\d+) = (.*?)(?:\s+;.*)?$")) what[l.G(1)] = l.G(2); Func<string, string> of = v => { string r; return what.TryGetValue(v, out r) ? r : ""; };
            var dice = X.Lines(t, @"^  (%\d+) = (select i1 %\d+, float 0x3FEFFFFFE0000000, float (%\d+))").Where(d => { var g = X.At(of(d.G(3)), @"call float @dx\.op\.unary\.f32\(i32 22, float (%\d+)\)"); if (!g.Success) return false; string made1 = of(g.G(1)); var zero = X.At(made1, @"select i1 %\d+, float 0\.000000e\+00, float (%\d+)$"); if (zero.Success) made1 = of(zero.G(1)); return X.At(made1, "fmul (fast )?float 0x404A7DD040000000,").Success; }).ToList();
            if (dice.Count < order.Length) throw new No(dice.Count + " dice");
            string turn = string.Concat(order.Where(k => k >= 0).Distinct().OrderBy(k => k).Select(k => "  %own.a" + k + " = mul i32 " + frame + ", " + unchecked((int)step[k]) + "\n  %own.b" + k + " = lshr i32 %own.a" + k + ", 8\n  %own.c" + k + " = uitofp i32 %own.b" + k + " to float\n  %own.p" + k + " = fmul fast float %own.c" + k + ", 0x3E70000000000000\n"));
            for (int n = order.Length - 1; n >= 0; n--)         // (from the end: the places before stay)
            {
                if (order[n] < 0) continue; int k = order[n]; var d = dice[n]; string v = d.G(1); int i = d.Index, z = t.IndexOf('\n', i);
                t = t.Substring(0, i) + "  %own.r" + k + " = " + d.G(2) + "\n  %own.t" + k + " = fadd fast float %own.r" + k + ", %own.p" + k + "\n  %own.g" + k + " = fcmp fast oge float %own.t" + k + ", 1.000000e+00\n  %own.m" + k + " = fadd fast float %own.t" + k + ", -1.000000e+00\n  " + v + " = select i1 %own.g" + k + ", float %own.m" + k + ", float %own.t" + k + t.Substring(z);
            }
            int from = m.Index, to = t.IndexOf('\n', from) + 1; return Dxc.Make(head + t.Substring(0, from) + "  " + sum + " = add i32 " + strand + ", 0\n" + turn + t.Substring(to) + tail);
        }

        static Dictionary<string, int[]> Blocks(List<string> L)
        {
            var b = new Dictionary<string, int[]>(); string at = "entry"; int f = 0; for (int i = 0; i < L.Count; i++) { var m = X.At(L[i], @"; <label>:(\d+)"); if (m.Success) { b[at] = new[] { f, i }; at = m.G(1); f = i; } } b[at] = new[] { f, L.Count }; return b;
        }
        // A shadow's soft edge is three compares, turned by a ninth of a circle with each frame. Here they are taken at all nine turns in every frame, or at three where all agree, which is
        // where there is no edge; what goes on is the mean. (With a see-through shadow behind the first, both.)
        public static byte[] NineTurns(byte[] program)
        {
            string head, tail; var L = MainOf(program, out head, out tail); int done = 0; const string Compare = "sampleCmpLevelZero";
            while (true)
            {
                var B = Blocks(L); var order = B.OrderBy(x => x.Value[0]).Select(x => x.Key).ToList(); string first = null; Func<string, List<string>> code = b => L.GetRange(B[b][0], B[b][1] - B[b][0]);
                foreach (var b in order)
                {
                    var c = code(b); if (c.Count(l => l.Has(Compare)) < 3 || c.Any(l => l.Has("%own")) || Enumerable.Range(0, done).Any(n => c.Any(l => l.Has("label %own" + n + ".head")))) continue;
                    if (order.Any(p => p != b && code(p).Any(l => l.Has(Compare)) && code(p).Skip(Math.Max(0, code(p).Count - 3)).Any(l => l.Has("br i1") && X.In(l, "%" + b + @"\b").Success))) continue; first = b; break;
                }
                if (first == null) break;
                string o = "%own" + done; int f = B[first][0], e = B[first][1]; done++; Func<string, List<string>> phis = b => code(b).Where(l => l.Has(" = phi ")).ToList(); Func<string, string> name = l => X.At(l, @"  (%\d+)").G(1);
                var way = X.In(string.Join("\n", code(first)), @"br i1 %\w+, label %(\d+), label %(\d+)"); if (!way.Success) throw new No("the way behind the compares"); string mid = way.G(1), end = mid; bool two = code(mid).Count(l => l.Has(Compare)) >= 3; var give = new List<KeyValuePair<string, string>>();
                if (two)
                {
                    end = X.In(string.Join("\n", code(mid)), @"br i1 %\w+, label %(\d+), label").G(1); if (end == "") throw new No("the way behind the second compares");
                    give.AddRange(phis(mid).Where(l => X.In(l, @"phi float \[ 1\.000000e\+00, %" + first + @" \]").Success).Select(l => new KeyValuePair<string, string>(name(l), "float")));
                    give.AddRange(phis(end).Where(l => X.In(l, @"phi (i32 \[ 0|float \[ 0\.000000e\+00), %" + mid + @" \]").Success).Select(l => new KeyValuePair<string, string>(name(l), X.In(l, @"phi (\w+)").G(1))));
                }
                else give.AddRange(phis(end).Where(l => X.In(l, @"phi float \[ 0\.000000e\+00, %" + first + @" \]").Success).Select(l => new KeyValuePair<string, string>(name(l), "float")));
                if (give.Count != (two ? 4 : 1)) throw new No(give.Count + " results of a shadow");
                string body = string.Join("\n", code(first)); var trig = new List<KeyValuePair<string, string>>(); Func<string, bool> here = v => X.In(body, X.Esc(v) + @"\b").Success;
                foreach (var x in L.Take(e).Select(l => X.In(l, @"(%\d+) = call float @dx\.op\.unary\.f32\(i32 (1[23]),")).Where(x => x.Success))
                {
                    if (here(x.G(1))) { trig.Add(new KeyValuePair<string, string>(x.G(2), x.G(1))); continue; }        // (or behind a question for 0: the console's arithmetic to the bit)
                    var z = L.Take(e).Select(l => X.At(l, @"  (%\d+) = select i1 %\d+, float 0\.000000e\+00, float " + X.Esc(x.G(1)) + @"(?!\d)")).FirstOrDefault(q => q.Success && here(q.G(1))); if (z != null) trig.Add(new KeyValuePair<string, string>(x.G(2), z.G(1)));
                }
                if (trig.Count != 2 || trig[0].Key == trig[1].Key) throw new No("the turn of the pattern"); string sin = trig.First(x => x.Key == "13").Value, cos = trig.First(x => x.Key == "12").Value;
                int last = B[end][0], top = f + 1, bottom = last + 1; for (int i = f + 1; i < e; i++) if (L[i].Has(" = phi ")) top = i + 1; for (int i = last + 1; i < B[end][1]; i++) if (L[i].Has(" = phi ")) bottom = i + 1; int many = give.Count;
                var H = new List<string> { "  br label " + o + ".head", "", o.Substring(1) + ".head:", "  " + o + ".i = phi i32 [ 0, %" + first + " ], [ " + o + ".i1, %" + end + " ]" }; for (int n = 0; n < many; n++) H.Add("  " + o + ".s" + n + " = phi float [ 0.000000e+00, %" + first + " ], [ " + o + ".t" + n + ", %" + end + " ]");
                H.AddRange(new[] { ".m = urem i32 @.i, 3", ".d = udiv i32 @.i, 3", ".m3 = mul i32 @.m, 3", ".o = add i32 @.m3, @.d", ".f = uitofp i32 @.o to float", ".r = fmul fast float @.f, 0x3FE6571B80000000", ".sn = call float #dx.op.unary.f32(i32 13, float @.r)", ".cs = call float #dx.op.unary.f32(i32 12, float @.r)",
                    ".a = fmul fast float " + sin + ", @.cs", ".b = fmul fast float " + cos + ", @.sn", ".sin = fadd fast float @.a, @.b", ".c = fmul fast float " + cos + ", @.cs", ".e = fmul fast float " + sin + ", @.sn", ".cos = fsub fast float @.c, @.e" }.Select(l => "  " + o + l.Replace("@", o).Replace("#", "@")));
                var E = new List<string>(); var mean = new Dictionary<string, string>(); Action<string> add = l => E.Add("  " + l.Replace("@", o)); string agree = null;
                for (int n = 0; n < many; n++) { string x = give[n].Key; if (give[n].Value == "i32") { x = o + ".x" + n; add("@.x" + n + " = bitcast i32 " + give[n].Key + " to float"); } add("@.t" + n + " = fadd fast float @.s" + n + ", " + x); }
                add("@.i1 = add i32 @.i, 1"); add("@.n = uitofp i32 @.i1 to float"); add("@.z = icmp ult i32 @.i1, 9"); add("@.three = icmp eq i32 @.i1, 3");
                for (int n = 0; n < many; n++)
                {
                    add("@.lo" + n + " = fcmp fast ole float @.t" + n + ", 0x3F1A36E2E0000000"); add("@.hi" + n + " = fcmp fast oge float @.t" + n + ", 0x4007FF2E40000000"); add("@.ag" + n + " = or i1 @.lo" + n + ", @.hi" + n);
                    if (agree == null) agree = o + ".ag" + n; else { add("@.al" + n + " = and i1 " + agree + ", @.ag" + n); agree = o + ".al" + n; }
                }
                add("@.stop = and i1 @.three, " + agree); add("@.on = xor i1 @.stop, true"); add("@.more = and i1 @.z, @.on"); add("br i1 @.more, label @.head, label @.out"); E.Add(""); E.Add(o.Substring(1) + ".out:");
                for (int n = 0; n < many; n++) { add("@.mean" + n + " = fdiv fast float @.t" + n + ", @.n"); mean[give[n].Key] = o + ".mean" + n; if (give[n].Value == "i32") { add("@.bits" + n + " = bitcast float @.mean" + n + " to i32"); mean[give[n].Key] = o + ".bits" + n; } }
                Func<string, string, string, string> put = (l, was, now) => X.Sub(l, X.Esc(was) + @"(?!\d)", now); string h = o + ".head", u = o + ".out";
                var inner = L.GetRange(top, bottom - top).Select(l => l.Has(" = phi ") ? X.Sub(l, ", %" + first + @" \]", ", " + h + " ]") : put(put(l, sin, o + ".sin"), cos, o + ".cos")).ToList();
                var rest = L.Skip(bottom).Select(l => { if (l.Has(" = phi ")) l = X.Sub(l, ", %" + end + @" \]", ", " + u + " ]"); foreach (var v in mean) l = put(l, v.Key, v.Value); return l; }).ToList(); L = L.Take(top).Concat(H).Concat(inner).Concat(E).Concat(rest).ToList();
            }
            if (done == 0) throw new No("no soft shadow in it"); return Dxc.Make(head + string.Join("\n", L) + tail);
        }

        // ---- fewer threads that do more each -------------------------------------------------------------------------------------------------------------
        // AMD's driver keeps a whole group on one unit of the card: 1,024 threads leave each 64 registers, whatever a program needs, and the rest goes into the card's memory. So: a
        // quarter or half of the threads, each doing that of K one after the other between the barriers. Nothing that differs from thread to thread may go from one part into the next
        // but through the group's memory; that is checked, and otherwise the program is refused.
        class Block { public string Name; public List<string> Code = new List<string>(); public string Barrier; }
        static readonly Func<string, string> Named = l => X.Sub(Regex.Split(l, "  ; ")[0], @"%(\d+)\b", "%v$1");                // names in the place of numbers: nothing has to be counted anew
        static void Take(byte[] program, bool preds, out string head, out string first, out List<Block> blocks, out string tail)
        {
            string S = Dxc.Text(program); S = S.Substring(S.IndexOf("target datalayout", StringComparison.Ordinal)); int i = S.IndexOf("define void", StringComparison.Ordinal), j = S.IndexOf("\n}", i, StringComparison.Ordinal);
            head = S.Substring(0, i); tail = S.Substring(j); var L = S.Substring(i, j - i).Split('\n'); first = preds ? X.Sub(L[0], @"\s+; preds = .*", "") : L[0]; blocks = new List<Block> { new Block { Name = "v0" } };
            foreach (var l0 in L.Skip(1)) { var l = preds ? X.Sub(l0, @"\s+; preds = .*", "") : l0; var m = X.At(l, @"; <label>:(\d+)"); if (m.Success) blocks.Add(new Block { Name = "v" + m.G(1) }); else if (l.Trim().Length > 0) blocks[blocks.Count - 1].Code.Add(Named(l)); }
        }
        static List<string> Targets(string l) { return X.All(l, @"label %(\w+)").Select(m => m.G(1)).ToList(); }
        static byte[] Deep(Func<byte[]> work)       // (The steps below follow values back as far as they go.)
        {
            byte[] r = null; Exception e = null; var t = new Thread(() => { try { r = work(); } catch (Exception x) { e = x; } }, 256 << 20); t.Start(); t.Join(); if (e != null) throw new InvalidDataException(e.Message, e); return r;
        }
        // The shape of the game's hit tests: every thread looks at some triangles and writes its best hit into the group's memory; a knock-out round; thread 0 writes the result.
        public static byte[] FewerThreads(byte[] program, int K) { return Deep(() => Knockout(program, K)); }
        static byte[] Knockout(byte[] program, int K)
        {
            string head, first, tail; List<Block> B; Take(program, true, out head, out first, out B, out tail); Func<string, No> bad = w => new No("not of this shape: " + w);
            var at = new Dictionary<string, int>(); var code = new Dictionary<string, List<string>>(); for (int q = 0; q < B.Count; q++) { at[B[q].Name] = q; code[B[q].Name] = B[q].Code; }
            var bar = B.Where(b => b.Code.Any(l => l.Has("@dx.op.barrier"))).Select(b => b.Name).ToList(); if (bar.Count != 2) throw bad(bar.Count + " barriers"); string end = bar[0], latch = bar[1];
            var tids = code["v0"].Select(l => X.At(l, @"\s*%(\w+) = call i32 @dx.op.threadIdInGroup")).Where(x => x.Success).Select(x => x.G(1)).ToList(); if (tids.Count != 1 || B.Sum(b => b.Code.Count(l => l.Has("threadIdInGroup"))) != 1) throw bad("the thread number"); string tid = tids[0];
            var e = code[end]; if (!e[e.Count - 2].Has("@dx.op.barrier") || Targets(e[e.Count - 1]).Count != 1) throw bad("the end of the first part");
            string step = Targets(e[e.Count - 1])[0]; var names = B.Select(b => b.Name).ToList(); var body = names.GetRange(at[step], at[latch] - at[step]); var after = names.Skip(at[latch]).ToList(); var before = names.Take(at[end] + 1).ToList();
            if (names[at[end] + 1] != step || !Targets(code[latch].Last()).Skip(1).SequenceEqual(new[] { step }) || !code[latch][0].Has("@dx.op.barrier")) throw bad("the knock-out round");
            foreach (var part in new[] { before, body, after }) foreach (var b in part) if (Targets(code[b].Last()).Except(part).Except(new[] { part == body ? latch : step }).Any()) throw bad("a way out of a part: " + b);
            if (before.Concat(body).Any(b => code[b].Any(l => X.In(l, @"waveRead|waveActive|quad|atomic|@dx.op.(raw)?[bB]ufferStore|textureStore").Success))) throw bad("a part has effects of its own");
            var D = new Dictionary<string, Tuple<string, string>>(); foreach (var b in B) foreach (var l in b.Code) { var x = X.At(l, @"\s*%(\w+) = (.*)"); if (x.Success) D[x.G(1)] = Tuple.Create(b.Name, x.G(2)); }
            Func<string, List<string>> used = r => X.All(r, @"%(\w+)").Select(x => x.G(1)).Where(D.ContainsKey).ToList(); var memo = new Dictionary<string, bool>(); Func<string, bool> differs = null;
            differs = v => { bool k; if (memo.TryGetValue(v, out k)) return k; string r = D[v].Item2; memo[v] = true; return memo[v] = v == tid || r.Has("addrspace(3)*") && r.StartsWith("load") || r.StartsWith("phi") || used(r).Any(differs); };
            var chain = new List<string>(); Action<string> again = null;                                                       // addresses of the thread's own places, made again for the number it works for
            again = v => { if (v == tid || chain.Contains(v) || !differs(v)) return; var d = D[v]; if (d.Item1 != end || !X.At(d.Item2, @"(shl|add|sub|and|or|lshr|mul|getelementptr) ").Success) throw bad("%" + v + " goes from the first part into the round"); foreach (var u in used(d.Item2)) again(u); chain.Add(v); };
            Func<string, string> right = l => { int p = l.IndexOf(" = ", StringComparison.Ordinal); return p < 0 ? l : l.Substring(p + 3); };
            foreach (var b in body) foreach (var l in code[b]) { if (l.Has("= phi") && b == step) continue; foreach (var u in used(right(l))) if (before.Contains(D[u].Item1)) again(u); }
            foreach (var b in after) foreach (var l in code[b]) foreach (var u in used(right(l))) if ((before.Contains(D[u].Item1) || body.Contains(D[u].Item1)) && differs(u) && !(u == tid || D[u].Item1 == step && ("= " + D[u].Item2).Has("= phi"))) throw bad("%" + u + " goes into the last part");
            var zero = after.SelectMany(b => code[b]).Where(l => X.In(l, "%" + tid + @"\b").Success).ToList(); if (zero.Count != 1 || !X.In(zero[0], "icmp eq i32 (0, %" + tid + "|%" + tid + ", 0)$").Success) throw bad("the last part asks for other threads than the first");
            var m = X.In(tail, @"!\{i32 (\d+), i32 1, i32 1\}"); int n = m.N(1); if (n % K != 0 || (K & K - 1) != 0) throw bad(n + " threads");
            var O = new List<string> { first, "v0:", "  %lane = call i32 @dx.op.threadIdInGroup.i32(i32 95, i32 0)", "  %of = mul i32 %lane, " + K, "  br label %A", "", "A:", "  %k = phi i32 [ 0, %v0 ], [ %k1, %" + end + " ]", "  %" + tid + " = add i32 %of, %k" };
            Func<string, string, string, string> pred = (l, a, b) => l.Has("= phi") ? X.Sub(l, @"(\[ [^\]]*, )%" + a + @" \]", "$1%" + b + " ]") : l;
            foreach (var b in before)
            {
                if (b != "v0") { O.Add(""); O.Add(b + ":"); } var c = code[b].Where(l => !l.Has("threadIdInGroup")).Select(l => pred(l, "v0", "A")).ToList();
                if (b != end) O.AddRange(c); else { O.AddRange(c.Take(c.Count - 2)); O.AddRange(new[] { "  %k1 = add i32 %k, 1", "  %kd = icmp eq i32 %k1, " + K, "  br i1 %kd, label %A9, label %A", "", "A9:", c[c.Count - 2], c[c.Count - 1] }); }
            }
            Func<string, string> mine = l => X.Sub(l, @"%(\w+)\b", x => chain.Contains(x.G(1)) || x.G(1) == tid ? "%t" + x.G(1) : x.Value);
            foreach (var b in body)
            {
                var c = code[b];
                if (b == step)
                {
                    var phis = c.Where(l => l.Has("= phi")).ToList(); c = c.Skip(phis.Count).ToList(); O.Add(""); O.Add(step + ":"); O.AddRange(phis.Select(l => pred(l, end, "A9")));
                    O.AddRange(new[] { "  br label %B", "", "B:", "  %j = phi i32 [ 0, %" + step + " ], [ %j1, %B9 ]", "  %t" + tid + " = add i32 %of, %j" }); O.AddRange(chain.Select(v => mine("  %" + v + " = " + D[v].Item2)));
                }
                else { O.Add(""); O.Add(b + ":"); }
                O.AddRange(c.Select(l => mine(pred(l, step, "B")).Replace("label %" + latch, "label %B9")));
            }
            O.AddRange(new[] { "", "B9:", "  %j1 = add i32 %j, 1", "  %jd = icmp eq i32 %j1, " + K, "  br i1 %jd, label %" + latch + ", label %B" });
            foreach (var b in after) { O.Add(""); O.Add(b + ":"); O.AddRange(code[b].Select(l => X.Sub(l, "%" + tid + @"\b", "%lane"))); }
            return Dxc.Make(head + string.Join("\n", O) + tail.Substring(0, m.Index) + "!{i32 " + n / K + ", i32 1, i32 1}" + tail.Substring(m.Index + m.Length));
        }

        // The other shape: parts in a row, a barrier behind each. A thread does each part for K numbers, then goes to the barrier.
        public static byte[] FewerThreadsRow(byte[] program, int K) { return Deep(() => InARow(program, K)); }
        static byte[] InARow(byte[] program, int K)
        {
            string head, first, tail; List<Block> B; Take(program, false, out head, out first, out B, out tail); Func<string, No> bad = w => new No("not of this shape: " + w);
            var m = X.In(tail, @"!\{i32 (\d+), i32 1, i32 1\}"); int n = m.N(1); var E = B[0].Code; int k0 = -1; string f = "";
            for (int k = 0; k < E.Count; k++) if (X.In(E[k], @"op\.(threadIdInGroup|flattenedThreadIdInGroup)").Success) { k0 = k; f = X.At(E[k], @"\s*%(\w+)").G(1); }
            if (k0 < 0 || B.Sum(b => b.Code.Count(l => l.Has("hreadIdInGroup"))) != 1) throw bad("the thread number");
            string tid = f; int known = k0 + 1; var w0 = X.At(E[k0 + 1], @"\s*%(\w+) = call i32 @dx.op.waveReadLaneFirst.i32\(i32 118, i32 %" + f + @"\)");   // (as the translator makes it: its wave's first lane and its own lane)
            if (w0.Success)
            {
                var q = X.At(E[k0 + 2], @"\s*%(\w+) = and i32 %" + w0.G(1) + @", -(32|64)$"); var r = X.At(E[k0 + 3], @"\s*%(\w+) = call i32 @dx.op.waveGetLaneIndex"); if (!q.Success || !r.Success) throw bad("how the thread number is made");
                var t = X.At(E[k0 + 4], @"\s*%(\w+) = add i32 (%" + q.G(1) + ", %" + r.G(1) + "|%" + r.G(1) + ", %" + q.G(1) + ")$"); if (!t.Success) throw bad("how the thread number is made"); tid = t.G(1); known = k0 + 5;
            }
            var P = new List<List<Block>> { new List<Block>() }; var lastof = new Dictionary<string, string>();                     // cut behind each barrier
            for (int x = 0; x < B.Count; x++)
            {
                var c = B[x].Code; int c0 = x == 0 ? known : 0, z = 0; string name = x > 0 ? B[x].Name : "v0p";
                for (int k = 0; k < c.Count; k++) if (c[k].Has("@dx.op.barrier")) { P[P.Count - 1].Add(new Block { Name = name, Code = c.GetRange(c0, k - c0), Barrier = c[k] }); P.Add(new List<Block>()); c0 = k + 1; name = B[x].Name + "q" + z++; }
                P[P.Count - 1].Add(new Block { Name = name, Code = c.GetRange(c0, c.Count - c0) }); lastof[B[x].Name] = name;
            }
            var where = new Dictionary<string, int>(); var D = new Dictionary<string, Tuple<int, string>>();
            for (int r = 0; r < P.Count; r++) foreach (var b in P[r]) { where[b.Name] = r; foreach (var l in b.Code) { var d = X.At(l, @"\s*%(\w+) = (.*)"); if (d.Success) D[d.G(1)] = Tuple.Create(r, d.G(2)); } }
            for (int r = 0; r < P.Count; r++)
            {
                foreach (var b in P[r]) if (b.Barrier == null) foreach (var g in Targets(b.Code.Last())) if (where[g == "v0" ? "v0p" : g] != r) throw bad("a way from one part into another");
                if (r < P.Count - 1 && P[r].Last().Barrier == null) throw bad("part " + r + " does not end in a barrier");
            }
            Func<string, List<string>> used = s => X.All(s, @"%(\w+)").Select(x => x.G(1)).Where(u => D.ContainsKey(u) || u == tid).ToList(); var memo = new Dictionary<string, bool>(); Func<string, bool> differs = null;
            differs = v => { if (v == tid) return true; bool k; if (memo.TryGetValue(v, out k)) return k; string r = D[v].Item2; memo[v] = true; return memo[v] = X.At(r, "phi|load|atomicrmw").Success || X.In(r, @"@dx\.op\.(wave|quad|atomic|.*hreadId|bufferUpdate)").Success || used(r).Any(differs); };
            Action<string, List<string>> chain = null;
            chain = (v, all) => { if (v == tid || !differs(v) || all.Contains(v)) return; string r = D[v].Item2; if (!X.At(r, "(shl|add|sub|and|or|xor|lshr|mul|icmp|select|getelementptr) ").Success) throw bad("%" + v + " goes from one part into another"); foreach (var u in used(r)) chain(u, all); all.Add(v); };
            var O = new List<string> { first, "v0:" }; O.AddRange(E.Take(known)); O.Add("  br label %H0");
            for (int r = 0; r < P.Count; r++)
            {
                var need = new List<string>(); foreach (var b in P[r]) foreach (var l in b.Code) foreach (var u in used(X.At(l, @"\s*%\w+ = ").Success ? l.Substring(l.IndexOf(" = ", StringComparison.Ordinal) + 3) : l)) if (u != tid && D[u].Item1 != r) chain(u, need);
                int part = r; Func<string, string> mine = l => X.Sub(l, @"%(\w+)\b", x => x.G(1) == tid || need.Contains(x.G(1)) ? "%r" + part + x.G(1) : x.Value);
                O.AddRange(new[] { "", "H" + r + ":", "  %k" + r + " = phi i32 [ 0, %" + (r == 0 ? "v0" : "X" + (r - 1)) + " ], [ %k" + r + "n, %T" + r + " ]", "  %o" + r + " = mul i32 %k" + r + ", " + n / K, "  %r" + r + tid + " = add i32 %" + tid + ", %o" + r });
                O.AddRange(need.Select(v => mine("  %" + v + " = " + D[v].Item2))); O.Add("  br label %" + P[r][0].Name);
                foreach (var b in P[r])
                {
                    O.Add(""); O.Add(b.Name + ":");
                    foreach (var l0 in b.Code) { var l = l0.Has("= phi") ? X.Sub(l0, @"(, %)(\w+)( \])", x => x.G(1) + lastof[x.G(2)] + x.G(3)) : l0; l = X.Sub(l, @"label %v0\b", "label %v0p"); O.Add(l.Trim() == "ret void" ? "  br label %T" + r : mine(l)); }
                    if (b.Barrier != null) O.Add("  br label %T" + r);
                }
                O.AddRange(new[] { "", "T" + r + ":", "  %k" + r + "n = add i32 %k" + r + ", 1", "  %k" + r + "e = icmp eq i32 %k" + r + "n, " + K, "  br i1 %k" + r + "e, label %X" + r + ", label %H" + r, "", "X" + r + ":" });
                if (r < P.Count - 1) { O.Add(P[r].Last().Barrier); O.Add("  br label %H" + (r + 1)); } else O.Add("  ret void");
            }
            return Dxc.Make(head + string.Join("\n", O) + tail.Substring(0, m.Index) + "!{i32 " + n / K + ", i32 1, i32 1}" + tail.Substring(m.Index + m.Length));
        }

        // ---- the forms for joined draws ------------------------------------------------------------------------------------------------------------------
        // Many draws in one call. A draw's own values stand in a row of a raw buffer (space3), the layout beside the code: (what, register, word of the row) each.
        const int VIEW = 0, ADDRESS = 1, CONSTANTS = 2, TABLE = 3, DRAWS = 16, NUMBER = 30;                                     // NUMBER: the register both sides name for the draw's number
        struct Entry { public int What, Register, Word; }
        class Joined { public string Text; public byte[] Code; public List<Entry> Layout; public int RowBytes; public int Hands; }
        static readonly string[][] Types = {
            new[] { "%dx.types.Handle", "{ i8* }" }, new[] { "%dx.types.ResBind", "{ i32, i32, i32, i8 }" }, new[] { "%dx.types.ResourceProperties", "{ i32, i32 }" }, new[] { "%dx.types.ResRet.i32", "{ i32, i32, i32, i32, i32 }" },
            new[] { "%dx.types.ResRet.f32", "{ float, float, float, float, i32 }" }, new[] { "%struct.ByteAddressBuffer", "{ i32 }" } };
        static readonly string[][] Common = {
            new[] { "dx.op.createHandleFromBinding", "declare %dx.types.Handle @dx.op.createHandleFromBinding(i32, %dx.types.ResBind, i32, i1) #90" }, new[] { "dx.op.annotateHandle", "declare %dx.types.Handle @dx.op.annotateHandle(i32, %dx.types.Handle, %dx.types.ResourceProperties) #90" },
            new[] { "dx.op.createHandleFromHeap", "declare %dx.types.Handle @dx.op.createHandleFromHeap(i32, i32, i1, i1) #90" }, new[] { "dx.op.rawBufferLoad.i32", "declare %dx.types.ResRet.i32 @dx.op.rawBufferLoad.i32(i32, %dx.types.Handle, i32, i32, i8, i32) #91" },
            new[] { "dx.op.rawBufferLoad.f32", "declare %dx.types.ResRet.f32 @dx.op.rawBufferLoad.f32(i32, %dx.types.Handle, i32, i32, i8, i32) #91" } };
        static readonly string[][] MeshNeeds = new[] { new[] { "dx.op.groupId.i32", "declare i32 @dx.op.groupId.i32(i32, i32) #90" } }.Concat(Common).ToArray();
        static readonly string[][] PixelNeeds = new[] { new[] { "dx.op.loadInput.i32", "declare i32 @dx.op.loadInput.i32(i32, i32, i32, i8, i32) #90" }, new[] { "dx.op.waveReadLaneFirst.i32", "declare i32 @dx.op.waveReadLaneFirst.i32(i32, i32) #92" } }.Concat(Common).ToArray();
        static string Load(string n, string o) { return "  %" + n + " = call %dx.types.ResRet.i32 @dx.op.rawBufferLoad.i32(i32 139, %dx.types.Handle %jh, i32 " + o + ", i32 undef, i8 15, i32 4)"; }

        // What a program reads, taken apart: the same for mesh and pixel programs
        class Reading
        {
            public List<string> L, B; public string All, Res, Samplers; public int From, To, Words, RowBytes; public List<string> Keep = new List<string>(); public List<Entry> Layout = new List<Entry>();
            public Dictionary<string, int[]> Handles = new Dictionary<string, int[]>(); public HashSet<int> Any = new HashSet<int>();
            public Reading(string t)
            {
                L = t.Split('\n').ToList(); int i0 = L.FindIndex(l => l.StartsWith("target datalayout", StringComparison.Ordinal)); if (i0 < 0) throw new No("no text"); L = L.GetRange(i0, L.Count - i0); All = string.Join("\n", L);
                var md = new Dictionary<string, string>(); foreach (var m in X.Lines(All, @"^(!\d+) = (.*)$")) md[m.G(1)] = m.G(2); var res = X.Line(All, @"^!dx\.resources = !\{(!\d+)\}"); if (!res.Success) throw new No("reads nothing");
                Res = res.G(1); Func<string, string[]> split = x => md[x].Substring(2, md[x].Length - 3).Split(',').Select(y => y.Trim()).ToArray(); var four = split(Res); Samplers = four[3];
                Func<string, string[]> list = x => x == "null" ? new string[0] : split(x); Func<string, Match> parts = x => X.At(md[x], @"!\{i32 (\d+), (.*?) undef, !""[^""]*"", i32 (\d+), i32 (\d+), i32 (-?\d+), i32 (\d+)");
                var view = new List<int>(); var addr = new List<int>(); var cons = new List<int>(); if (four[1] != "null") throw new No("writes");
                foreach (var x in list(four[0]))
                {
                    var q = parts(x); int sp = q.N(3), lo = q.N(4); if (q.N(5) != 1) throw new No("an array of views");
                    if (sp == 1 && lo >= 252) Keep.Add(x); else if (sp == 2) view.Add(lo); else if (sp == 1 && lo < 248 && q.G(6) == "11") addr.Add(lo); else throw new No("t" + lo + " space " + sp + " kind " + q.G(6));
                }
                foreach (var x in list(four[2])) { var q = parts(x); int sp = q.N(3), lo = q.N(4); if (sp == 0 && lo == 0) Words = q.N(6) / 4; else if (sp == 1) cons.Add(lo); else throw new No("b" + lo + " space " + sp); }
                From = L.FindIndex(l => l.StartsWith("define void @main", StringComparison.Ordinal)); To = L.FindIndex(From, l => l == "}"); B = L.GetRange(From + 1, To - From - 1);
                var ann = new Dictionary<string, int[]>();
                foreach (var l in B)
                {
                    if (l.Has("createHandleFromBinding"))
                    {
                        var m = X.At(l, @"  (%\d+) = call %dx.types.Handle @dx.op.createHandleFromBinding\(i32 217, %dx.types.ResBind (?:\{ i32 (\d+), i32 (\d+), i32 (\d+), i8 (\d+) \}|zeroinitializer), i32 (\S+), i1 (\w+)\)");
                        if (!m.Success) throw new No("a handle: " + X.Cut(l, 120)); Handles[m.G(1)] = new[] { m.N(5), m.N(4), m.N(2) };
                    }
                    else if (l.Has("annotateHandle")) { var m = X.At(l, @"  (%\d+) = call %dx.types.Handle @dx.op.annotateHandle\(i32 216, %dx.types.Handle (%\d+),"); if (m.Success && Handles.ContainsKey(m.G(2))) ann[m.G(1)] = Handles[m.G(2)]; }
                    if (l.Has("@dx.op.createHandle(")) throw new No("old handles");
                }
                foreach (var l in B)                                                                                            // which constants are read at places worked out
                {
                    if (!l.Has("@dx.op.cbufferLoad")) continue; var m = X.In(l, @"@dx.op.cbufferLoad\w*\.\w+\(i32 \d+, %dx.types.Handle (%\d+), i32 (\S+?)[,)]"); int[] a; if (!m.Success || !ann.TryGetValue(m.G(1), out a) || a[0] != 2) continue;
                    bool legacy = X.In(l, @"@dx.op.cbufferLoadLegacy\.(i32|f32)\(").Success; if (a[1] == 1) { if (m.G(2)[0] == '%' || !legacy) Any.Add(a[2]); } else if (a[1] == 0 && !legacy) throw new No("words read otherwise");
                }
                int at = (Words + 3) / 4 * 4; Action<int, IEnumerable<int>, int> put = (what, which, size) => { foreach (int r in which.OrderBy(x => x)) { Layout.Add(new Entry { What = what, Register = r, Word = at }); at += size; } };
                put(VIEW, view, 1); put(ADDRESS, addr, 2); put(CONSTANTS, cons.Where(c => !Any.Contains(c)), 2); put(TABLE, Any, 1); RowBytes = (at + 3) / 4 * 16;
            }
        }
        // The body with every read of the draw's own values from its row
        class Body
        {
            public List<string> P = new List<string>(), N = new List<string>(); readonly Reading R; readonly Dictionary<int, string> val = new Dictionary<int, string>(); readonly Dictionary<int, int> where = new Dictionary<int, int>();
            readonly Dictionary<string, int[]> was = new Dictionary<string, int[]>(); readonly Dictionary<string, string> conv = new Dictionary<string, string>(); readonly int number; public int n; const int WORDS = 9;
            public Body(Reading r, int number) { R = r; this.number = number; }
            string Bind { get { return "@dx.op.createHandleFromBinding(i32 217, %dx.types.ResBind { i32 " + number + ", i32 " + number + ", i32 3, i8 0 }, i32 " + number + ", i1 false)"; } }
            public void Handle() { P.Add("  %jb = call %dx.types.Handle " + Bind); P.Add("  %jh = call %dx.types.Handle @dx.op.annotateHandle(i32 216, %dx.types.Handle %jb, %dx.types.ResourceProperties { i32 11, i32 0 })"); }
            void Word(int x) { if (!val.ContainsKey(x)) { val[x] = "%jv" + x; P.Add("  %jv" + x + " = extractvalue %dx.types.ResRet.i32 %jw" + x / 4 + ", " + x % 4); } }
            public void Row()
            {
                for (int v = 0; v < R.RowBytes / 16; v++) { P.Add("  %jp" + v + " = add i32 %jo, " + 16 * v); P.Add(Load("jw" + v, "%jp" + v)); }
                foreach (var e in R.Layout) { where[e.What << 24 | e.Register] = e.Word; Word(e.Word); if (e.What == ADDRESS || e.What == CONSTANTS) Word(e.Word + 1); }
            }
            public bool Line(string l)          // true: done with
            {
                if (l.Has("@dx.op.createHandleFromBinding("))
                {
                    var m = X.At(l, @"  (%\d+) = call %dx.types.Handle @dx.op.createHandleFromBinding\("); var h = R.Handles[m.G(1)]; int c = h[0], sp = h[1], r = h[2];
                    if (c == 0 && sp == 1 && r >= 252 || c == 3) { N.Add(l); return true; }                                      // (the shared views; a sampler of the signature's own)
                    if (c != 0 && sp == 0) { N.Add("  " + m.G(1) + " = call %dx.types.Handle " + Bind); was[m.G(1)] = new[] { WORDS, 0 }; return true; }
                    int what = c == 0 ? (sp == 2 ? VIEW : ADDRESS) : R.Any.Contains(r) ? TABLE : CONSTANTS, w = where[what << 24 | r];
                    N.Add("  " + m.G(1) + " = call %dx.types.Handle @dx.op.createHandleFromHeap(i32 218, i32 " + val[w] + ", i1 false, i1 false)"); was[m.G(1)] = new[] { what, w }; return true;
                }
                int[] k;
                if (l.Has("@dx.op.annotateHandle("))
                {
                    var m = X.At(l, @"  (%\d+) = call %dx.types.Handle @dx.op.annotateHandle\(i32 216, %dx.types.Handle (%\d+), (.*)$");
                    if (m.Success && was.TryGetValue(m.G(2), out k)) { was[m.G(1)] = k; N.Add(k[0] == VIEW || k[0] == ADDRESS || k[0] == TABLE ? l : "  " + m.G(1) + " = call %dx.types.Handle @dx.op.annotateHandle(i32 216, %dx.types.Handle " + m.G(2) + ", %dx.types.ResourceProperties { i32 11, i32 0 })"); return true; }
                }
                if (l.Has("@dx.op.cbufferLoadLegacy."))
                {
                    var m = X.At(l, @"  (%\d+) = call %dx.types.CBufRet.(i32|f32) @dx.op.cbufferLoadLegacy.(?:i32|f32)\(i32 59, %dx.types.Handle (%\d+), i32 (\S+)\)");
                    if (m.Success && was.TryGetValue(m.G(3), out k) && (k[0] == WORDS || k[0] == CONSTANTS))
                    {
                        string from = k[0] == WORDS ? "%jo" : val[k[1] + 1], place = m.G(4), ty = m.G(2);
                        if (place[0] == '%') { N.Add("  %jy" + n + " = shl i32 " + place + ", 4"); N.Add("  %jq" + n + " = add i32 " + from + ", %jy" + n); } else N.Add("  %jq" + n + " = add i32 " + from + ", " + 16 * int.Parse(place));
                        conv[m.G(1)] = ty; N.Add("  " + m.G(1) + " = call %dx.types.ResRet." + ty + " @dx.op.rawBufferLoad." + ty + "(i32 139, %dx.types.Handle " + m.G(3) + ", i32 %jq" + n + ", i32 undef, i8 15, i32 4)"); n++; return true;
                    }
                }
                if (l.Has("extractvalue %dx.types.CBufRet.")) { var m = X.At(l, @"  (%\d+) = extractvalue %dx.types.CBufRet.(?:i32|f32) (%\d+), (\d)"); string ty; if (m.Success && conv.TryGetValue(m.G(2), out ty)) { N.Add("  " + m.G(1) + " = extractvalue %dx.types.ResRet." + ty + " " + m.G(2) + ", " + m.G(3)); return true; } }
                if (l.Has("@dx.op."))
                {
                    var m = X.In(l, @"@dx.op.(\w+)\.\w+\(i32 (\d+), %dx.types.Handle (%\d+)");
                    if (m.Success && was.TryGetValue(m.G(3), out k) && k[0] == ADDRESS)
                    {
                        var q = X.At(l, @"(  %\d+ = call \S+ @dx.op.rawBufferLoad\.\w+\(i32 139, %dx.types.Handle %\d+, i32 )(\S+)(, i32 undef.*)$"); if (!q.Success) throw new No("an address used by " + m.G(1));
                        N.Add("  %jq" + n + " = add i32 " + q.G(2) + ", " + val[k[1] + 1]); N.Add(q.G(1) + "%jq" + n + q.G(3)); n++; return true;
                    }
                }
                return false;
            }
        }
        static string Finish(Reading R, string text, string outText, int number)           // what it reads now: the shared views, what stays, the run; no declaration nobody calls
        {
            for (int i = 0; i < R.Keep.Count; i++) { string m = R.Keep[i]; int at = i; outText = X.SubLine(outText, "^" + X.Esc(m) + @" = !\{i32 \d+,", _ => m + " = !{i32 " + at + ","); }
            outText = X.SubLine(outText, "^" + X.Esc(R.Res) + " = .*$", _ => R.Res + " = !{!9001, null, null, " + R.Samplers + "}");
            outText += "\n!9001 = !{" + string.Join(", ", R.Keep.Concat(new[] { "!9002" })) + "}\n!9002 = !{i32 " + R.Keep.Count + ", %struct.ByteAddressBuffer* undef, !\"\", i32 3, i32 " + number + ", i32 1, i32 11, i32 0, null}\n";
            var calls = new HashSet<string>(X.All(text, @"@(dx\.op\.[\w.]+)\(").Select(m => m.G(1)));
            return string.Join("\n", outText.Split('\n').Where(l => { if (!l.StartsWith("declare ", StringComparison.Ordinal)) return true; var m = X.At(l, @"declare .*@(dx\.op\.[\w.]+)\("); return !m.Success || calls.Contains(m.G(1)); }));
        }
        static string Flags(string o, string entry, long want)      // the program's properties, with these flags in them
        {
            string a = X.Line(o, "^" + X.Esc(entry) + " = .*$").Value, b = X.In(a, @"i32 0, i64 \d+").Success ? X.Sub(a, @"(!\{i32 0, i64 )(\d+)", q => q.G(1) + (long.Parse(q.G(2)) | want)) : X.First(a, "!{", "!{i32 0, i64 " + want + ", "); return o.Replace(a, b);
        }
        static IEnumerable<string> Missing(string[][] from, string text, string all) { return from.Where(d => text.Has("@" + d[0] + "(") && !X.Line(all, @"^declare .*@" + X.Esc(d[0]) + @"\(").Success).Select(d => d[1]); }

        static Joined JoinMesh(string t)
        {
            var R = new Reading(t); var th = X.In(t, @"NumThreads=\((\d+),"); if (!th.Success) throw new No("no size of a group"); int nt = th.N(1); var b = new Body(R, 0); var P = b.P; P.Add("  %jg = call i32 @dx.op.groupId.i32(i32 94, i32 0)"); b.Handle(); string k = "0", mx = "0";
            for (int i = 0; i < DRAWS; i++)
            {
                if (i % 4 == 0) P.Add(Load("je" + i / 4, (4 * i).ToString()));
                P.AddRange(new[] { "  %jx" + i + " = extractvalue %dx.types.ResRet.i32 %je" + i / 4 + ", " + i % 4, "  %jc" + i + " = icmp uge i32 %jg, %jx" + i, "  %jz" + i + " = zext i1 %jc" + i + " to i32", "  %jk" + i + " = add i32 " + k + ", %jz" + i, "  %jm" + i + " = select i1 %jc" + i + ", i32 %jx" + i + ", i32 " + mx }); k = "%jk" + i; mx = "%jm" + i;
            }
            P.Add("  %jl = sub i32 %jg, " + mx); P.Add("  %jr = mul i32 " + k + ", " + R.RowBytes); P.Add("  %jo = add i32 %jr, " + 4 * DRAWS); b.Row();
            foreach (var l in R.B)
            {
                if (b.Line(l)) continue; Match m;
                if (l.Has("@dx.op.groupId.i32(") && (m = X.At(l, @"  (%\d+) = call i32 @dx.op.groupId.i32\(i32 94, i32 (\d)\)")).Success && m.G(2) == "0") { b.N.Add("  " + m.G(1) + " = add i32 %jl, 0"); continue; }
                if (l.Has("@dx.op.threadId.i32(") && (m = X.At(l, @"  (%\d+) = call i32 @dx.op.threadId.i32\(i32 93, i32 (\d)\)")).Success && m.G(2) == "0") { b.N.Add("  %jt" + b.n + " = call i32 @dx.op.threadId.i32(i32 93, i32 0)"); b.N.Add("  %ju" + b.n + " = mul i32 " + mx + ", " + nt); b.N.Add("  " + m.G(1) + " = sub i32 %jt" + b.n + ", %ju" + b.n); b.n++; continue; }
                b.N.Add(l);
            }
            string text = string.Join("\n", P.Concat(b.N)); var add = Missing(MeshNeeds, text, R.All).ToList();
            string o = string.Join("\n", R.L.Take(R.From).Concat(Types.Where(x => !R.All.Has(x[0] + " = type")).Select(x => x[0] + " = type " + x[1])).Concat(new[] { R.L[R.From] }).Concat(P).Concat(b.N).Concat(new[] { "}", "" }).Concat(add).Concat(R.L.Skip(R.To + 1)));
            if (add.Count > 0) o += "\nattributes #90 = { nounwind readnone }\nattributes #91 = { nounwind readonly }\n"; o = Finish(R, text, o, 0);
            string ep = X.Line(o, @"^!dx\.entryPoints = !\{(!\d+)\}").G(1), e = X.Line(o, "^" + X.Esc(ep) + @" = !\{.*, (!\d+|null)\}$").G(1); if (e == "null") throw new No("no properties"); if (text.Has("@dx.op.createHandleFromHeap(")) o = Flags(o, e, 1L << 25);
            return new Joined { Text = o, Layout = R.Layout, RowBytes = R.RowBytes };
        }
        // One more element at the end of the input (0) or output (1) signature: the draw's number. Its place
        static string Signature(string o, int which, out int place)
        {
            string ep = X.Line(o, @"^!dx\.entryPoints = !\{(!\d+)\}").G(1), sg = X.Line(o, "^" + ep + @" = !\{void \(\)\* @main, !""main"", (!\d+|null)").G(1); if (sg == "null") throw new No("no signature");
            Func<string, List<string>> list = x => X.Line(o, "^" + X.Esc(x) + @" = !\{(.*)\}$").G(1).Split(new[] { ", " }, StringSplitOptions.None).ToList(); var parts = list(sg); string lst = parts[which]; place = 0;
            if (lst == "null") { parts[which] = "!9101"; o = X.SubLine(o, "^" + X.Esc(sg) + " = .*$", _ => sg + " = !{" + string.Join(", ", parts) + "}"); o += "\n!9101 = !{!9102}\n"; }
            else
            {
                var els = list(lst); place = els.Count;
                foreach (var x in els) { var m = X.Line(o, "^" + X.Esc(x) + @" = !\{i32 \d+, !""[^""]*"", i8 \d+, i8 (\d+), !\d+, i8 \d+, i32 (\d+), i8 \d+, i32 (-?\d+),"); if (m.N(3) + m.N(2) > NUMBER) throw new No("register " + NUMBER + " is taken"); }
                els.Add("!9102"); o = X.SubLine(o, "^" + X.Esc(lst) + " = .*$", _ => lst + " = !{" + string.Join(", ", els) + "}");
            }
            return o + "\n!9100 = !{i32 0}\n!9103 = !{i32 3, i32 1}\n!9102 = !{i32 " + place + ", !\"JOINED\", i8 5, i8 0, !9100, i8 1, i32 1, i8 1, i32 " + NUMBER + ", i8 0, !9103}\n";
        }
        static string NoState(string o) { return X.SubLine(o, @"^!dx\.viewIdState = .*\n", _ => ""); }                        // (of the old signature: the assembler makes it anew)
        static string HandOn(string joined)      // the mesh program gives the draw's number to the pixel program
        {
            int i; string o = Signature(NoState(joined), 1, out i), k = "%jk" + (DRAWS - 1); var O = new List<string>(); int n = 0;
            foreach (var l in o.Split('\n')) { O.Add(l); if (!l.StartsWith("  call void @dx.op.storeVertexOutput.f32(", StringComparison.Ordinal)) continue; var m = X.At(l, @"  call void @dx\.op\.storeVertexOutput\.f32\(i32 171, i32 0, i32 0, i8 0, float \S+, i32 (\S+?)\)"); if (m.Success) { O.Add("  call void @dx.op.storeVertexOutput.i32(i32 171, i32 " + i + ", i32 0, i8 0, i32 " + k + ", i32 " + m.G(1) + ")"); n++; } }
            if (n == 0) throw new No("no place of a vertex"); o = string.Join("\n", O);
            if (!X.Line(o, @"^declare void @dx\.op\.storeVertexOutput\.i32\(").Success) o = X.SubLine(o, @"^(declare void @dx\.op\.storeVertexOutput)\.f32\(i32, i32, i32, i8, float, i32\)", m => m.G(1) + ".i32(i32, i32, i32, i8, i32, i32)\n" + m.G(1) + ".f32(i32, i32, i32, i8, float, i32)", 1);
            return o;
        }
        // A wave may hold pixels of several draws, so all of it stands in a loop that takes one draw at a time; a quad is always of one draw. The way out hangs on a constant of memory
        // (`dx.break`, as DXC does it): else the compiler moves the work behind the loop. After 17 turns it ends whatever happens.
        static Joined JoinPixel(string t)
        {
            var R = new Reading(t); if (R.RowBytes == 0) throw new No("has nothing of its own"); var b = new Body(R, 1); var P = b.P;
            P.AddRange(new[] { "  %jnum = call i32 @dx.op.loadInput.i32(i32 4, i32 JSIG, i32 0, i8 0, i32 undef)", "  br label %jhead", "", "jhead:                                            ; preds = %jlatch, %0", "  %jturn = phi i32 [ 0, %0 ], [ %jnext, %jlatch ]",
                "  %jfirst = call i32 @dx.op.waveReadLaneFirst.i32(i32 118, i32 %jnum)", "  %jmine = icmp eq i32 %jnum, %jfirst", "  br i1 %jmine, label %jbody, label %jlatch", "", "jbody:                                            ; preds = %jhead" });
            b.Handle(); P.Add("  %jo = mul i32 %jfirst, " + R.RowBytes); b.Row();
            foreach (var l0 in R.B) { var l = l0.Has(" = phi ") ? X.Sub(l0, @"(\[ [^\[\]]+, )%0( \])", "$1%jbody$2") : l0; if (l.Trim() == "ret void") b.N.Add("  br label %jend"); else if (!b.Line(l)) b.N.Add(l); }
            var E = new[] { "", "jend:", "  %jcond = load i32, i32* getelementptr inbounds ([1 x i32], [1 x i32]* @dx.break.cond, i32 0, i32 0), align 4", "  %jbreak = icmp eq i32 %jcond, 0", "  br i1 %jbreak, label %jout, label %jlatch", "", "jlatch:", "  %jnext = add i32 %jturn, 1", "  %jmore = icmp ult i32 %jnext, 17", "  br i1 %jmore, label %jhead, label %jout", "", "jout:", "  ret void" };
            string text = string.Join("\n", P.Concat(b.N).Concat(E)); var add = Missing(PixelNeeds, text, R.All);
            string o = string.Join("\n", R.L.Take(R.From).Concat(Types.Where(x => !R.All.Has(x[0] + " = type")).Select(x => x[0] + " = type " + x[1])).Concat(new[] { "@dx.break.cond = internal constant [1 x i32] zeroinitializer", "", R.L[R.From], text, "}", "" }).Concat(add).Concat(R.L.Skip(R.To + 1)));
            o += "\nattributes #90 = { nounwind readnone }\nattributes #91 = { nounwind readonly }\nattributes #92 = { nounwind }\n"; o = Finish(R, text, o, 1); int i; o = Signature(NoState(o), 0, out i).Replace("i32 JSIG", "i32 " + i);
            long want = 1L << 19 | (text.Has("@dx.op.createHandleFromHeap(") ? 1L << 25 : 0); string ep = X.Line(o, @"^!dx\.entryPoints = !\{(!\d+)\}").G(1), e = X.Line(o, "^" + ep + @" = !\{.*, (!\d+|null)\}$").G(1);
            if (e == "null") o = X.SubLine(o, "^(" + ep + @" = !\{.*, )null\}$", m => m.G(1) + "!9200}") + "\n!9200 = !{i32 0, i64 " + want + "}\n"; else o = Flags(o, e, want);
            return new Joined { Text = o, Layout = R.Layout, RowBytes = R.RowBytes };
        }
        static byte[] Signed(string o)
        {
            try { return Dxc.Make(o); }
            catch (Refused e)       // (The validator says which flags the program needs. What it is told to do beside that is not in its numbers: only what differs is turned.)
            {
                var q = X.In(e.Message, @"Flags declared=(\d+), actual=(\d+)"); if (!q.Success) throw; string ep = X.Line(o, @"^!dx\.entryPoints = !\{(!\d+)\}").G(1), p = X.Line(o, "^" + ep + @" = !\{.*, (!\d+)\}$").G(1); int n = 0;
                o = X.SubLine(o, "^(" + p + @" = !\{.*?i32 0, i64 )(\d+)", x => { n++; return x.G(1) + (long.Parse(x.G(2)) ^ long.Parse(q.G(1)) ^ long.Parse(q.G(2))); }); if (n != 1) throw; return Dxc.Make(o);
            }
        }
        static Joined Join(byte stage, byte[] program, out string why)
        {
            why = ""; try
            {
                string t = Dxc.Text(program); Joined j; if (stage == PIXEL) { j = JoinPixel(t); j.Code = Signed(j.Text); j.Text = null; return j; }
                j = JoinMesh(t); try { j.Code = Signed(HandOn(j.Text)); j.Hands = 1; } catch (No e) { why = "does not hand it on: " + e.Message; } catch (Refused e) { why = "does not hand it on: " + e.Message; }
                if (j.Code == null) j.Code = Signed(j.Text); j.Text = null; return j;
            }
            catch (No e) { why = e.Message; } catch (Refused e) { why = "refused: " + e.Message; } catch (Exception e) { why = "fault: " + e.GetType().Name + " " + e.Message; } return null;
        }
        static void WriteRuns(string file, List<KeyValuePair<ulong, Joined>> all)
        {
            using (var w = new BinaryWriter(new FileStream(file + ".part", FileMode.Create)))
            {
                w.Write(Encoding.ASCII.GetBytes("RUNS1\0\0\0")); w.Write(all.Count); w.Write(0); long at = 16 + 32L * all.Count; foreach (var p in all) { var j = p.Value; w.Write(p.Key); w.Write(at); w.Write(j.Code.Length); w.Write(j.Layout.Count); w.Write(j.RowBytes); w.Write(j.Hands); at += j.Code.Length + 12 * j.Layout.Count; }
                foreach (var p in all) { w.Write(p.Value.Code); foreach (var e in p.Value.Layout) { w.Write(e.What); w.Write(e.Register); w.Write(e.Word); } }
            }
            if (File.Exists(file)) File.Delete(file); File.Move(file + ".part", file);
        }
        static ParallelOptions Many(int threads) { return new ParallelOptions { MaxDegreeOfParallelism = threads }; }
        public static string[] JoinDraws(Pack pack, string runs, string pixels, int threads)
        {
            var J = pack.Rows.Where(r => r.Stage == MESH && (r.Form == 0 || r.Form == 2) || r.Stage == PIXEL && r.Form == 0).ToArray(); var Z = new Joined[J.Length]; var W = new string[J.Length]; Parallel.For(0, J.Length, Many(threads), i => { Z[i] = Join(J[i].Stage, pack.Program(J[i]), out W[i]); }); var said = new List<string>();
            foreach (var s in new[] { MESH, PIXEL })
            {
                var mine = Enumerable.Range(0, J.Length).Where(i => J[i].Stage == s).ToList(); var ok = mine.Where(i => Z[i] != null).OrderBy(i => J[i].Hash).Select(i => new KeyValuePair<ulong, Joined>(J[i].Hash, Z[i])).ToList(); WriteRuns(s == MESH ? runs : pixels, ok);
                said.Add((s == MESH ? "mesh " : "pixel ") + ok.Count + " of " + mine.Count + "; hand it on: " + ok.Sum(p => p.Value.Hands)); said.AddRange(mine.Where(i => W[i] != "").GroupBy(i => X.Cut(X.Sub(W[i].Replace("\n", " | "), @"%?\d+", "#"), 120)).OrderByDescending(g => g.Count()).Take(8).Select(g => "   " + g.Count() + " " + g.Key));
            }
            return said.ToArray();
        }

        // ---- which entries of its tables a pixel program reads -------------------------------------------------------------------------------------------
        // Through a table's word (t252, space 1). A table written anew changes nothing for a program that reads none of what is new in it.
        // File: 'READS1\0\0', count, 0; each: hash u64, n u32 (0xffffffff: anything), 0; then n words slot<<24|entry
        const uint ZERO = 272;                                                           // `root_code` of the renderer's translated.rs: 6 + USER_ZERO
        struct Value { public int Kind; public long Word, Right, Left, Plus; }          // Kind 0: a number (Plus), 1: ((word >> Right) << Left) + Plus, 2: cannot be told
        // zeros: the words that always hold nought. For NVIDIA the translator adds one to each place in the constants (its `USER_ZERO`, against a fault of that driver)
        static SortedSet<long> Reads(string t, Dictionary<long, long> words, HashSet<long> zeros)            // null: cannot be told
        {
            var h = new HashSet<string>(); var cb = new HashSet<string>(); var R = new Dictionary<string, long>(); var V = new Dictionary<string, Value>(); var res = new SortedSet<long>(); var lines = t.Split('\n');
            Func<string, Value> val = x => { Value v; if (V.TryGetValue(x, out v)) return v; return X.In(x, @"^-?\d+$").Success ? new Value { Plus = long.Parse(x) } : new Value { Kind = 2 }; };
            foreach (var l in lines)
            {
                var m = X.At(l, @"\s+(%[\w.]+) = (.*)"); if (!m.Success) continue; string d = m.G(1), b = m.G(2); Match s;
                if (b.Has("createHandleFromBinding"))
                {
                    var q = X.In(b, @"ResBind \{ i32 (\d+), i32 (\d+), i32 (\d+), i8 (\d) \}"); if (q.Success && q.G(1) == "252" && q.G(3) == "1" && q.G(4) == "0") h.Add(d); else if (b.Has("zeroinitializer") || q.Success && q.G(1) == "0" && q.G(3) == "0" && q.G(4) == "2") cb.Add(d);
                }
                else if (b.Has("annotateHandle")) { string o = X.In(b, @"Handle (%[\w.]+)").G(1); if (h.Contains(o)) h.Add(d); if (cb.Contains(o)) cb.Add(d); }
                else if (b.Has("cbufferLoadLegacy.i32")) { s = X.In(b, @"Handle (%[\w.]+), i32 (\S+)\)"); if (s.Success && cb.Contains(s.G(1))) { var at = val(s.G(2)); if (at.Kind != 0 || at.Plus < 0) return null; R[d] = at.Plus * 4; } }
                else if (b.StartsWith("extractvalue %dx.types.CBufRet.i32", StringComparison.Ordinal)) { s = X.In(b, @"CBufRet.i32 (%[\w.]+), (\d)"); if (s.Success && R.ContainsKey(s.G(1))) { long w = R[s.G(1)] + s.N(2); V[d] = zeros.Contains(w) ? new Value() : new Value { Kind = 1, Word = w }; } }
                else if (X.At(b, @"(lshr|shl|and|or|add)\b").Success && (s = X.At(b.Split(new[] { "  ;" }, StringSplitOptions.None)[0], @"(\w+)(?: \w+)* i32 (\S+), (\S+)")).Success)
                {
                    string o = s.G(1); Value x = val(s.G(2)), y = val(s.G(3)); if (x.Kind == 0 && y.Kind == 1) { var z = x; x = y; y = z; }
                    if (x.Kind == 0 && y.Kind == 0 && zeros.Count > 0 && (o == "add" || o == "or")) V[d] = new Value { Plus = o == "add" ? x.Plus + y.Plus : x.Plus | y.Plus };
                    if (x.Kind == 1 && y.Kind == 0)
                    {
                        long k = y.Plus; if (o == "lshr" && x.Left == 0 && x.Plus == 0) { x.Right += k; V[d] = x; x.Right -= k; } else if (o == "shl") V[d] = new Value { Kind = 1, Word = x.Word, Right = x.Right, Left = x.Left + k, Plus = x.Plus << (int)k };
                        else if (o == "add" || o == "or" && 0 <= k && k < 1L << (int)Math.Min(x.Left, 62)) V[d] = new Value { Kind = 1, Word = x.Word, Right = x.Right, Left = x.Left, Plus = x.Plus + k };
                        else if (o == "and" && (k & 0xffffffffL) == (0xffffffffL << (int)x.Right & 0xffffffffL)) V[d] = x; else if (o == "and" && (k == 0xfffffff8L || k == -8 || k == 0x1ffffffcL || k == 0x7fffffcL) && x.Right == 3 && x.Left == 0 && x.Plus == 0) V[d] = new Value { Kind = 1, Word = x.Word, Right = 5, Left = 2 };
                    }
                }
                if (b.Has("ufferLoad") && (s = X.In(b, @"Handle (%[\w.]+), i32 (\S+?),")).Success && h.Contains(s.G(1)))
                {
                    var a = val(s.G(2)); if (a.Kind != 1 || a.Right != 5 || a.Left != 2 || a.Plus < 0 || a.Plus % 4 != 0) return null; var k = X.In(b, @"i8 (\d+)"); int mask = k.Success ? k.N(1) : 15; long slot; if (!words.TryGetValue(a.Word, out slot)) return null;
                    for (int i = 0; i < 4; i++) if ((mask >> i & 1) != 0) res.Add(slot << 24 | a.Plus / 4 + i);
                }
            }
            if (h.Count == 0) return res; var any = new Regex("(?:" + string.Join("|", h.Select(X.Esc)) + @")(?![\w.])");                 // any other use of the handle
            foreach (var l in lines) if (!l.Has("ufferLoad") && any.IsMatch(l) && !X.Cut(l.Substring(l.LastIndexOf('=') + 1), 60).Has("Handle")) return null;
            return res;
        }
        static Dictionary<long, long> Words(byte[] b, uint kind = 2)     // the words of a program's table that name a table; or those of another kind
        {
            int p = 8; p += 4 + BitConverter.ToInt32(b, p); int n = BitConverter.ToInt32(b, p); p += 4; var w = new Dictionary<long, long>(); for (int i = 0; i < n; i++, p += 16) if (BitConverter.ToUInt32(b, p + 8) == kind) w[BitConverter.ToUInt32(b, p)] = BitConverter.ToUInt32(b, p + 4); return w;
        }
        public static string TableReads(Pack pack, string file, int threads)
        {
            var J = pack.Rows.Where(r => r.Stage == PIXEL && r.Form == 0).ToArray(); var Z = new SortedSet<long>[J.Length]; Parallel.For(0, J.Length, Many(threads), i => { var b = pack.Bindings(J[i]); Z[i] = Reads(Dxc.Text(pack.Program(J[i])), Words(b), new HashSet<long>(Words(b, ZERO).Keys)); });
            using (var w = new BinaryWriter(new FileStream(file, FileMode.Create))) { w.Write(Encoding.ASCII.GetBytes("READS1\0\0")); w.Write(J.Length); w.Write(0); for (int i = 0; i < J.Length; i++) { w.Write(J[i].Hash); w.Write(Z[i] == null ? 0xffffffffu : (uint)Z[i].Count); w.Write(0); if (Z[i] != null) foreach (long x in Z[i]) w.Write((uint)x); } }
            return J.Length + " pixel programs, " + Z.Count(z => z == null) + " whose reads cannot be told";
        }

        // ---- a pack with programs added ------------------------------------------------------------------------------------------------------------------
        // The old file is only read; every old program is checked to be byte for byte what it was.
        public static string Add(Pack old, Pack small, string to)
        {
            Func<Row, Tuple<ulong, byte, byte>> key = r => Tuple.Create(r.Hash, r.Stage, r.Form); var have = new HashSet<Tuple<ulong, byte, byte>>(old.Rows.Select(key)); var fresh = small.Rows.Where(r => !have.Contains(key(r))).ToList(); if (fresh.Count == 0) return null;
            var all = old.Rows.Select(r => Tuple.Create(r, old)).Concat(fresh.Select(r => Tuple.Create(r, small))).OrderBy(x => x.Item1.Hash).ThenBy(x => x.Item1.Stage).ThenBy(x => x.Item1.Form).ToList(); if (File.Exists(to)) throw new IOException(to + " exists"); string part = to + ".partial";
            using (var w = new BinaryWriter(new FileStream(part, FileMode.Create, FileAccess.Write, FileShare.None, 8 << 20)))
            {
                w.Write(Encoding.ASCII.GetBytes("HUSTLER2")); w.Write(all.Count); w.Write(0); long pos = 16 + 56L * all.Count; var place = new List<long>(); foreach (var x in all) { pos = pos + 15 & ~15L; place.Add(pos); pos += x.Item1.Code + x.Item1.Data; }
                for (int i = 0; i < all.Count; i++) { var raw = (byte[])all[i].Item1.Raw.Clone(); Buffer.BlockCopy(BitConverter.GetBytes(place[i]), 0, raw, 16, 8); w.Write(raw); }
                long at = 16 + 56L * all.Count; for (int i = 0; i < all.Count; i++) { var r = all[i].Item1; w.Write(new byte[place[i] - at]); w.Write(all[i].Item2.Read(r.At, r.Code + r.Data)); at = place[i] + r.Code + r.Data; }
            }
            var made = new Pack(part); try { for (int i = 0; i < all.Count; i++) { var r = all[i].Item1; var q = made.Rows[i]; if (q.Hash != r.Hash || !made.Read(q.At, q.Code + q.Data).SequenceEqual(all[i].Item2.Read(r.At, r.Code + r.Data))) throw new InvalidDataException(r.Name + " is not what it was"); } } finally { made.Close(); }
            File.Move(part, to); return fresh.Count + " programs added to " + old.Rows.Count;
        }

        // ---- does it fit a card with 32 lanes at the most? -------------------------------------------------------------------------------------------------
        // The least size of a wave a program asks for stands in its part PSV0. NVIDIA's cards have 32 lanes, an Arc up to 32.
        static uint LeastWave(byte[] b)
        {
            int n = BitConverter.ToInt32(b, 28); for (int i = 0; i < n; i++) { int at = BitConverter.ToInt32(b, 32 + 4 * i); if (Encoding.ASCII.GetString(b, at, 4) == "PSV0") return BitConverter.ToInt32(b, at + 8) >= 24 ? BitConverter.ToUInt32(b, at + 12 + 16) : 0; } return 0;
        }
        public static string[] TooWide(Pack pack, string folder)
        {
            var bad = pack.Rows.Where(r => LeastWave(pack.Program(r)) > 32).Select(r => r.Name).ToList(); bad.AddRange(Directory.GetFiles(folder, "*.dxil").Where(f => LeastWave(File.ReadAllBytes(f)) > 32).Select(Path.GetFileName)); return bad.Distinct().ToArray();
        }

        // ---- the same as ours? ---------------------------------------------------------------------------------------------------------------------------
        // Counted in 256 parts by the first two digits of the hash, so that one program more or less spoils one part and not all. Hashes only.
        public static string[] Parts(Pack pack)
        {
            var P = Enumerable.Range(0, 256).Select(_ => new MemoryStream()).ToArray(); foreach (var r in pack.Rows.OrderBy(x => x.Hash).ThenBy(x => x.Stage).ThenBy(x => x.Form)) { var m = P[(int)(r.Hash >> 56)]; m.Write(r.Raw, 0, 10); m.Write(r.Raw, 12, 4); m.Write(r.Raw, 24, 28); }
            return P.Select(m => Sha(m.ToArray()).Substring(0, 12)).ToArray();
        }
        public static string Sha(byte[] b) { using (var s = SHA256.Create()) return BitConverter.ToString(s.ComputeHash(b)).Replace("-", "").ToLowerInvariant(); }
    }
}
