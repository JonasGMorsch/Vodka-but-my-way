// What loop.ps1 and trace.ps1 need from Windows and what would be slow in PowerShell. Built by Add-Type when a script starts (C# 5, the compiler every Windows has).
// SPDX-License-Identifier: GPL-3.0-or-later
using System; using System.Collections.Generic; using System.Diagnostics; using System.Globalization; using System.IO; using System.Linq; using System.Runtime.InteropServices; using System.Text; using System.Threading;
namespace ImproveLoop {
public static class Native {
    [DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)] static extern IntPtr CreateJobObjectW(IntPtr a, string name);
    [DllImport("kernel32.dll", SetLastError = true)] static extern bool SetInformationJobObject(IntPtr job, int kind, byte[] info, uint length);
    [DllImport("kernel32.dll", SetLastError = true)] static extern bool AssignProcessToJobObject(IntPtr job, IntPtr process);
    [DllImport("kernel32.dll")] static extern IntPtr GetCurrentProcess();
    [DllImport("kernel32.dll")] static extern bool GetProcessAffinityMask(IntPtr process, out UIntPtr own, out UIntPtr system);
    [DllImport("kernel32.dll")] static extern bool SetProcessAffinityMask(IntPtr process, UIntPtr mask);
    [DllImport("kernel32.dll")] static extern bool SetPriorityClass(IntPtr process, uint priority);
    [DllImport("kernel32.dll")] public static extern uint SetThreadExecutionState(uint flags);

    // This process and all it starts end together: if the loop is killed (a time limit, a closed window), Windows closes the game, VIrage and the sensors too.
    public static bool Together() {
        IntPtr job = CreateJobObjectW(IntPtr.Zero, null); byte[] limits = new byte[144];       // JOBOBJECT_EXTENDED_LIMIT_INFORMATION
        BitConverter.GetBytes(0x2000).CopyTo(limits, 16);                                       // JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
        return job != IntPtr.Zero && SetInformationJobObject(job, 9, limits, 144) && AssignProcessToJobObject(job, GetCurrentProcess());
    }

    // The game inherits priority and threads from whoever starts it, and an agent may be held to a few of them: 7 fps here once.
    public static void Whole() {
        UIntPtr own, system; IntPtr me = GetCurrentProcess(); SetPriorityClass(me, 0x20);
        if (GetProcessAffinityMask(me, out own, out system) && own != system) SetProcessAffinityMask(me, system);
    }

    // What a log that another program is still writing says since the last look
    public static string Tail(string path, ref long at) {
        using (var f = new FileStream(path, FileMode.Open, FileAccess.Read, FileShare.ReadWrite | FileShare.Delete)) {
            if (f.Length <= at) return ""; f.Seek(at, SeekOrigin.Begin); var b = new byte[f.Length - at]; int n = 0, k;
            while (n < b.Length && (k = f.Read(b, n, b.Length - n)) > 0) n += k;
            at += n; return Encoding.UTF8.GetString(b, 0, n);
        }
    }
}

// The moments pictures were handed over, and what frame times follow from them
public class Presents {
    readonly List<KeyValuePair<long, string>> rows = new List<KeyValuePair<long, string>>();
    public Presents(string path) {
        using (var r = new StreamReader(new FileStream(path, FileMode.Open, FileAccess.Read, FileShare.ReadWrite))) {
            var head = (r.ReadLine() ?? "").Split(','); int t = Array.IndexOf(head, "qpc_ticks"), c = Array.IndexOf(head, "swap_chain"); string l; long v;
            while ((l = r.ReadLine()) != null) { var p = l.Split(','); if (t >= 0 && c >= 0 && p.Length > Math.Max(t, c) && long.TryParse(p[t], out v)) rows.Add(new KeyValuePair<long, string>(v, p[c])); }
        }
    }
    public long[] Moments(long from, long to) { var g = rows.Where(x => x.Key >= from && x.Key < to).GroupBy(x => x.Value).OrderByDescending(x => x.Count()).FirstOrDefault(); return g == null ? new long[0] : g.Select(x => x.Key).ToArray(); }
    // ms between the pictures of the window that shows most of them
    public double[] Between(long from, long to, double hz) {
        var g = rows.Where(x => x.Key >= from && x.Key < to).GroupBy(x => x.Value).OrderByDescending(x => x.Count()).FirstOrDefault();
        if (g == null) return new double[0]; var t = g.Select(x => x.Key).ToArray(); return Enumerable.Range(1, Math.Max(0, t.Length - 1)).Select(i => (t[i] - t[i - 1]) * 1000.0 / hz).ToArray();
    }
    // Frame times of the game's own frames: with generated pictures two of them belong to one. generated: 1 yes, 0 look for the beat
    public static double[] Real(double[] v, int generated) {
        if (generated == 0) { int e = 0; for (int i = 1; i < v.Length - 1; i++) if (v[i] < .6 * v[i - 1] && v[i] < .6 * v[i + 1]) e++; if (e > .35 * v.Length) generated = 1; }
        return generated == 1 ? Enumerable.Range(0, v.Length / 2).Select(i => v[2 * i] + v[2 * i + 1]).ToArray() : v;
    }
    // 1000 / mean of the slowest share of frames in ms
    public static double Low(double[] v, double share) { int k = Math.Max(1, (int)(v.Length * share)); return 1000.0 / v.OrderByDescending(x => x).Take(k).Average(); }
}

// Names and processor time of a process' threads
public static class Threads {
    [DllImport("kernel32.dll")] static extern IntPtr OpenThread(uint access, bool inherit, uint id);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)] static extern int GetThreadDescription(IntPtr h, out IntPtr text);
    [DllImport("kernel32.dll")] static extern IntPtr LocalFree(IntPtr p);
    [DllImport("kernel32.dll")] static extern bool GetThreadTimes(IntPtr h, out long made, out long ended, out long kernel, out long user);
    static readonly Dictionary<int, string> known = new Dictionary<int, string>(); static int process;            // of one process: Windows gives a number again to a thread of the next
    public struct One { public int Id; public double Ms; public string Name; }
    public static List<One> Of(Process p) {
        if (p.Id != process) { known.Clear(); process = p.Id; } var r = new List<One>();
        foreach (ProcessThread t in p.Threads) {
            IntPtr h = OpenThread(0x800, false, (uint)t.Id); if (h == IntPtr.Zero) continue; long a, b, k, u; string name;
            if (!known.TryGetValue(t.Id, out name) || name == "") { IntPtr s; name = ""; if (GetThreadDescription(h, out s) >= 0 && s != IntPtr.Zero) { name = Marshal.PtrToStringUni(s).Replace(',', ' ').Replace(';', ' '); LocalFree(s); } known[t.Id] = name; }
            if (GetThreadTimes(h, out a, out b, out k, out u)) r.Add(new One { Id = t.Id, Ms = (k + u) / 1e4, Name = name }); CloseHandle(h);
        }
        return r;
    }
}

// Windows' own counters, the same for every maker: the processor's clock, how busy each kind of the card's queues is with the game, and its memory there
public class Counters {
    [DllImport("pdh.dll")] static extern int PdhOpenQueryW(IntPtr source, IntPtr user, out IntPtr query);
    [DllImport("pdh.dll", CharSet = CharSet.Unicode)] static extern int PdhAddEnglishCounterW(IntPtr query, string path, IntPtr user, out IntPtr counter);
    [DllImport("pdh.dll")] static extern int PdhCollectQueryData(IntPtr query);
    [DllImport("pdh.dll", CharSet = CharSet.Unicode)] static extern int PdhGetFormattedCounterArrayW(IntPtr counter, uint format, ref uint bytes, out uint count, IntPtr items);
    [StructLayout(LayoutKind.Sequential)] struct Memory { public uint Size, Load; public ulong Total, Free, A, B, C, D, E; }
    [DllImport("kernel32.dll")] static extern bool GlobalMemoryStatusEx(ref Memory m);
    // GB of RAM in use on the whole PC. What a program adds to it is the honest figure: its working set leaves out memory in large pages
    public static double RamUsed() { var m = new Memory { Size = 64 }; GlobalMemoryStatusEx(ref m); return (m.Total - m.Free) / (double)(1 << 30); }
    readonly IntPtr query, clock, engines, memory;
    public Counters() {
        PdhOpenQueryW(IntPtr.Zero, IntPtr.Zero, out query); PdhAddEnglishCounterW(query, @"\Processor Information(*)\% Processor Performance", IntPtr.Zero, out clock);
        PdhAddEnglishCounterW(query, @"\GPU Engine(*)\Utilization Percentage", IntPtr.Zero, out engines); PdhAddEnglishCounterW(query, @"\GPU Process Memory(*)\Dedicated Usage", IntPtr.Zero, out memory); PdhCollectQueryData(query);
    }
    static List<KeyValuePair<string, double>> All(IntPtr counter) {
        var r = new List<KeyValuePair<string, double>>(); uint bytes = 0, n; if (counter == IntPtr.Zero) return r; PdhGetFormattedCounterArrayW(counter, 0x8200, ref bytes, out n, IntPtr.Zero); if (bytes == 0) return r;
        IntPtr m = Marshal.AllocHGlobal((int)bytes);
        if (PdhGetFormattedCounterArrayW(counter, 0x8200, ref bytes, out n, m) == 0)                                 // items of 24 bytes: name, status, value
            for (int i = 0; i < n; i++) if (Marshal.ReadInt32(m, 24 * i + 8) <= 1) r.Add(new KeyValuePair<string, double>(Marshal.PtrToStringUni(Marshal.ReadIntPtr(m, 24 * i)), BitConverter.Int64BitsToDouble(Marshal.ReadInt64(m, 24 * i + 16))));
        Marshal.FreeHGlobal(m); return r;
    }
    // clock in % of the nominal one, the card's drawing, compute and copy queues in %, its memory in GB. Several queues of a kind: the busiest
    public double[] Read(int process) {
        PdhCollectQueryData(query); var r = new double[5]; string mine = "pid_" + process + "_";
        foreach (var x in All(clock)) if (x.Key == "_Total") r[0] = x.Value;
        var by = new Dictionary<string, double>();
        foreach (var x in All(engines)) if (x.Key.StartsWith(mine)) { string k = x.Key.Substring(x.Key.IndexOf("_phys_")); double v; by.TryGetValue(k, out v); by[k] = v + x.Value; }
        foreach (var x in by) { string k = x.Key.Substring(x.Key.IndexOf("engtype_") + 8).ToLowerInvariant(); int i = k.Contains("3d") ? 1 : k.Contains("compute") || k.Contains("cuda") ? 2 : k.Contains("copy") ? 3 : 0; if (i > 0) r[i] = Math.Max(r[i], x.Value); }
        foreach (var x in All(memory)) if (x.Key.StartsWith(mine)) r[4] += x.Value / (1 << 30); return r;
    }
}

// Every switch between threads, who made which thread ready, and where the processor was 1,000 times a second, from Windows' own event tracing straight into memory.
// With the whole call path of each sample, and of the place where a thread goes on after a wait: who called what, and what was waited for.
public class Recorder {
    [DllImport("advapi32.dll", CharSet = CharSet.Unicode)] static extern int StartTraceW(out ulong session, string name, byte[] properties);
    [DllImport("advapi32.dll", CharSet = CharSet.Unicode)] static extern int ControlTraceW(ulong session, string name, byte[] properties, uint what);
    [DllImport("advapi32.dll", CharSet = CharSet.Unicode, SetLastError = true)] static extern ulong OpenTraceW(IntPtr logfile);
    [DllImport("advapi32.dll")] static extern int ProcessTrace(ulong[] handles, uint count, IntPtr from, IntPtr to);
    [DllImport("advapi32.dll")] static extern int CloseTrace(ulong handle);
    [DllImport("ntdll.dll")] static extern int RtlAdjustPrivilege(int privilege, bool on, bool thread, out bool was);
    [DllImport("advapi32.dll")] static extern int TraceSetInformation(ulong session, int what, byte[] information, int bytes);
    delegate void Callback(IntPtr record);
    const string Name = "Improvement loop";
    static readonly Guid Thread_ = new Guid("3d6fa8d1-fe05-11d0-9dda-00c04fd7ba7c"), Perf = new Guid("ce1dbfb4-137e-4da6-87b0-3f59aa102cbc"), Path_ = new Guid("def2fe46-7bd6-4b80-bd94-f57fe20d0ce3");
    public struct Row { public long T; public byte Kind; public int A, B; public ulong Ip; public int Path; }      // 0: thread A comes on, B goes off (Ip: why, 1 = it waits); 1: A made ready by B (0: not by a thread); 2: a sample of A at Ip; 3: the call path (B: its number) of what happened to A at T
    public readonly List<ulong[]> Paths = new List<ulong[]>(); readonly Dictionary<ulong, List<int>> byHash = new Dictionary<ulong, List<int>>(); readonly long[] frame = new long[256];     // innermost first, Windows' kernel left out
    public readonly List<Row> Rows = new List<Row>(1 << 22); public uint EventsLost; public string Failure;
    readonly HashSet<int> mine; readonly int process; readonly int[] on = new int[4096]; Callback keep; ulong session, reader = ulong.MaxValue; System.Threading.Thread loop;
    static byte[] Properties() {
        var b = new byte[120 + 512]; Action<int, uint> put = (at, v) => BitConverter.GetBytes(v).CopyTo(b, at);
        put(0, (uint)b.Length); put(40, 1); put(44, 0x20000);                                      // the clock of the presents (QPC); WNODE_FLAG_TRACED_GUID
        put(48, 1024); put(52, 128); put(56, 512); put(64, 0x02000100); put(68, 1);                // buffers of 1 MiB; real time, a kernel session of its own
        put(72, 0x2 | 0x10 | 0x800 | 0x01000000); put(116, 120); return b;                         // threads, switches, who made ready, samples
    }
    public Recorder(int process, IEnumerable<int> threads) { this.process = process; mine = new HashSet<int>(threads); }
    public bool Start() {
        bool was; RtlAdjustPrivilege(11, true, false, out was); ControlTraceW(0, Name, Properties(), 1);        // one of ours that was cut off
        int e = StartTraceW(out session, Name, Properties()); if (e != 0) { Failure = e == 5 ? "administrator rights are needed" : "Windows did not start the trace: error " + e; return false; }
        var which = new byte[48]; Perf.ToByteArray().CopyTo(which, 0); which[16] = 46; Thread_.ToByteArray().CopyTo(which, 24); which[40] = 36;                    // call paths for samples and switches
        e = TraceSetInformation(session, 3, which, which.Length); if (e != 0) { Failure = "Windows gives no call paths: error " + e; Stop(); return false; }
        keep = Take; IntPtr f = Marshal.AllocHGlobal(448); for (int i = 0; i < 448; i += 8) Marshal.WriteInt64(f, i, 0);     // EVENT_TRACE_LOGFILEW
        Marshal.WriteIntPtr(f, 8, Marshal.StringToHGlobalUni(Name)); Marshal.WriteInt32(f, 28, 0x10001100); Marshal.WriteIntPtr(f, 424, Marshal.GetFunctionPointerForDelegate(keep));
        reader = OpenTraceW(f); if (reader == ulong.MaxValue) { Failure = "Windows did not open the trace: error " + Marshal.GetLastWin32Error(); Stop(); return false; }
        loop = new System.Threading.Thread(() => ProcessTrace(new[] { reader }, 1, IntPtr.Zero, IntPtr.Zero)); loop.IsBackground = true; loop.Start(); return true;
    }
    public void Stop() {
        var p = Properties(); ControlTraceW(session, null, p, 1); EventsLost = BitConverter.ToUInt32(p, 88) + BitConverter.ToUInt32(p, 100); if (loop != null) loop.Join(20000); if (reader != ulong.MaxValue) CloseTrace(reader);
    }
    int Number(int from, int to) {                                                                 // the same path is kept once
        ulong h = 14695981039346656037; for (int i = from; i < to; i++) h = (h ^ (ulong)frame[i]) * 1099511628211; List<int> l; if (!byHash.TryGetValue(h, out l)) byHash[h] = l = new List<int>(1);
        foreach (int k in l) { var p = Paths[k]; if (p.Length != to - from) continue; int i = 0; while (i < p.Length && p[i] == (ulong)frame[from + i]) i++; if (i == p.Length) return k; }
        var n = new ulong[to - from]; for (int i = 0; i < n.Length; i++) n[i] = (ulong)frame[from + i]; Paths.Add(n); l.Add(Paths.Count - 1); return Paths.Count - 1;
    }
    void Take(IntPtr r) {
        try {
            byte op = Marshal.ReadByte(r, 45); if (op != 36 && op != 50 && op != 46 && op != 32 && op != 1) return; var g = (Guid)Marshal.PtrToStructure(new IntPtr(r.ToInt64() + 24), typeof(Guid));
            long t = Marshal.ReadInt64(r, 16); int cpu = (ushort)Marshal.ReadInt16(r, 80) & 4095, n = (ushort)Marshal.ReadInt16(r, 86); IntPtr d = Marshal.ReadIntPtr(r, 96);
            if (g == Thread_) {
                if (op == 36 && n >= 16) { int a = Marshal.ReadInt32(d, 0), b = Marshal.ReadInt32(d, 4); on[cpu] = a; if (mine.Contains(a) || mine.Contains(b)) Rows.Add(new Row { T = t, Kind = 0, A = a, B = b, Ip = Marshal.ReadByte(d, 14) == 5 ? 1ul : 0 }); }
                else if (op == 50 && n >= 7) { int a = Marshal.ReadInt32(d, 0); if (mine.Contains(a)) Rows.Add(new Row { T = t, Kind = 1, A = a, B = (Marshal.ReadByte(d, 6) & 1) != 0 ? 0 : on[cpu] }); }
                else if (op == 1 && n >= 8 && Marshal.ReadInt32(d, 0) == process) mine.Add(Marshal.ReadInt32(d, 4));
            } else if (op == 46 && g == Perf && n >= 12) { int a = Marshal.ReadInt32(d, 8); if (mine.Contains(a)) Rows.Add(new Row { T = t, Kind = 2, A = a, Ip = (ulong)Marshal.ReadInt64(d, 0) }); }
            else if (op == 32 && g == Path_ && n >= 24) {
                int a = Marshal.ReadInt32(d, 12); if (!mine.Contains(a)) return; int k = Math.Min(256, (n - 16) / 8); Marshal.Copy(new IntPtr(d.ToInt64() + 16), frame, 0, k); int first = 0; while (first < k && frame[first] < 0) first++;
                if (first < k) Rows.Add(new Row { T = Marshal.ReadInt64(d, 0), Kind = 3, A = a, B = Number(first, k) });
            }
        } catch (Exception e) { Failure = e.Message; }
    }
}

// Names for addresses, from the build's .pdb if it is there
public class Symbols : IDisposable {
    [DllImport("dbghelp.dll")] static extern uint SymSetOptions(uint o);
    [DllImport("dbghelp.dll", CharSet = CharSet.Unicode)] static extern bool SymInitializeW(IntPtr p, string path, bool all);
    [DllImport("dbghelp.dll", CharSet = CharSet.Unicode)] static extern ulong SymLoadModuleExW(IntPtr p, IntPtr file, string image, string module, ulong at, uint size, IntPtr data, uint flags);
    [DllImport("dbghelp.dll", CharSet = CharSet.Unicode)] static extern bool SymFromAddrW(IntPtr p, ulong at, out ulong off, byte[] symbol);
    [DllImport("dbghelp.dll")] static extern bool SymCleanup(IntPtr p);
    readonly IntPtr me = new IntPtr(0x4c4f4f50); readonly List<Tuple<ulong, ulong, string>> modules = new List<Tuple<ulong, ulong, string>>(); readonly Dictionary<ulong, string> known = new Dictionary<ulong, string>();
    public Symbols(string folders) { SymSetOptions(0x00000216); SymInitializeW(me, folders, false); }      // undecorated, loaded when needed, no message boxes
    public void Add(string file, ulong at, uint size) { modules.Add(Tuple.Create(at, at + size, Path.GetFileName(file))); SymLoadModuleExW(me, IntPtr.Zero, file, null, at, size, IntPtr.Zero, 0); }
    public string Of(ulong ip) {
        string s; if (known.TryGetValue(ip, out s)) return s; if (ip >= 0x8000000000000000ul) return known[ip] = "Windows' kernel"; var m = modules.FirstOrDefault(x => ip >= x.Item1 && ip < x.Item2);
        if (m == null || m.Item3.StartsWith("larp-image")) return known[ip] = "the game's own code"; var b = new byte[88 + 2048]; BitConverter.GetBytes(88).CopyTo(b, 0); BitConverter.GetBytes(1000).CopyTo(b, 80); ulong off;
        s = SymFromAddrW(me, ip, out off, b) ? Encoding.Unicode.GetString(b, 84, 2 * Math.Min(1000, BitConverter.ToInt32(b, 76))).TrimEnd('\0') : ""; if (off > 2048 && (BitConverter.ToInt32(b, 40) & 0x200) != 0) s = "";      // no .pdb: only what the file gives out has a name, and the nearest of those is far away
        return known[ip] = s == "" ? m.Item3 : m.Item3.EndsWith(".exe") ? s : m.Item3 + ": " + s;
    }
    public void Dispose() { SymCleanup(me); }
}

// The one chain of work the frames hang on: from the end of the window back to its beginning, through whoever woke each sleeper
public class Chain {
    public class Of { public string Name = ""; public int Id; public double OnChain, Sleeps, Runs, Ready; public int Switches; public Dictionary<string, double> What = new Dictionary<string, double>(); }
    public class Step { public long From, To; public int Thread; public string What; public int Path = -1; }     // Path: where it ran, or where it slept
    public List<Step> Steps = new List<Step>(); public Dictionary<int, double> RunPaths = new Dictionary<int, double>(), WaitPaths = new Dictionary<int, double>();
    static void Put(Dictionary<int, double> d, int k, double v) { double o; d.TryGetValue(k, out o); d[k] = o + v; }
    public double Runs, Ready, Outside, Taken, Begins; public int HandOvers; public Dictionary<int, Of> Threads = new Dictionary<int, Of>(); public int Start;
    struct Sw { public long T; public bool On, Waits; public int Path; } struct Rd { public long T; public int By; }
    static void Put(Dictionary<string, double> d, string k, double v) { double o; d.TryGetValue(k, out o); d[k] = o + v; }
    static int Before(IList<long> t, long x) { int a = 0, b = t.Count; while (a < b) { int m = (a + b) / 2; if (t[m] < x) a = m + 1; else b = m; } return a - 1; }      // the last one before x
    public static Chain Walk(IList<Recorder.Row> rows, Dictionary<int, string> names, Func<ulong, string> what, long from, long to, double hz, int start, bool steps) {
        var c = new Chain(); var sw = new Dictionary<int, List<Sw>>(); var rd = new Dictionary<int, List<Rd>>(); var sm = new Dictionary<int, List<Recorder.Row>>(); double ms = 1000 / hz;
        Func<int, Of> of = id => { Of o; if (!c.Threads.TryGetValue(id, out o)) { string s; names.TryGetValue(id, out s); c.Threads[id] = o = new Of { Id = id, Name = string.IsNullOrEmpty(s) ? "thread " + id : s }; } return o; };
        Action<int, Sw> add = (id, x) => { if (!names.ContainsKey(id)) return; List<Sw> l; if (!sw.TryGetValue(id, out l)) sw[id] = l = new List<Sw>(); l.Add(x); };
        foreach (var r in rows.OrderBy(x => x.T)) {
            if (r.T > to) break;
            if (r.Kind == 0) { add(r.A, new Sw { T = r.T, On = true, Path = r.Path }); add(r.B, new Sw { T = r.T, Waits = r.Ip == 1 }); }
            else if (r.Kind == 1) { List<Rd> l; if (!rd.TryGetValue(r.A, out l)) rd[r.A] = l = new List<Rd>(); l.Add(new Rd { T = r.T, By = r.B }); }
            else if (r.Kind == 2) { List<Recorder.Row> l; if (!sm.TryGetValue(r.A, out l)) sm[r.A] = l = new List<Recorder.Row>(); l.Add(r); }
        }
        var st = sw.ToDictionary(x => x.Key, x => (IList<long>)x.Value.Select(y => y.T).ToArray()); var rt = rd.ToDictionary(x => x.Key, x => (IList<long>)x.Value.Select(y => y.T).ToArray()); var mt = sm.ToDictionary(x => x.Key, x => (IList<long>)x.Value.Select(y => y.T).ToArray());
        foreach (var x in sw) {                                                                    // all threads, on the chain or not
            var o = of(x.Key); var l = x.Value;
            for (int i = 0; i < l.Count; i++) {
                if (!l[i].On) continue; long end = i + 1 < l.Count ? l[i + 1].T : to; if (end <= from) continue; o.Runs += (end - Math.Max(l[i].T, from)) * ms; if (l[i].T < from) continue; o.Switches++;
                IList<long> q; if (rt.TryGetValue(x.Key, out q)) { int k = Before(q, l[i].T + 1); if (k >= 0 && (i == 0 || q[k] >= l[i - 1].T)) o.Ready += (l[i].T - q[k]) * ms; }
            }
        }
        if (start == 0 || !sw.ContainsKey(start)) start = c.Threads.Values.OrderByDescending(x => x.Runs).Select(x => x.Id).FirstOrDefault(); c.Start = start;
        long t = to; int at = start; IList<long> none = new long[0];
        for (long guard = 0; t > from && guard < 20000000; guard++) {
            IList<long> T; if (!st.TryGetValue(at, out T)) { c.Begins += (t - from) * ms; break; } int i = Before(T, t); if (i < 0) { c.Begins += (t - from) * ms; break; } var e = sw[at][i];
            if (!e.On) { c.Taken += (t - Math.Max(e.T, from)) * ms; t = e.T; continue; }
            long lo = Math.Max(e.T, from); var o = of(at); double run = (t - lo) * ms; o.OnChain += run; c.Runs += run; IList<long> M; mt.TryGetValue(at, out M); M = M ?? none; int a = Before(M, lo) + 1, b = Before(M, t);
            if (b >= a) for (int k = a; k <= b; k++) { Put(o.What, what(sm[at][k].Ip), run / (b - a + 1)); Put(c.RunPaths, sm[at][k].Path, run / (b - a + 1)); } else { Put(o.What, "", run); Put(c.RunPaths, -2, run); }
            if (steps) c.Steps.Add(new Step { From = lo, To = t, Thread = at, What = "runs", Path = b >= a ? sm[at][(a + b) / 2].Path : -1 });
            if (e.T <= from) break; int j = i - 1; while (j >= 0 && sw[at][j].On) j--; if (j < 0) { c.Begins += (e.T - from) * ms; break; }
            var off = sw[at][j]; IList<long> R; rt.TryGetValue(at, out R); R = R ?? none; int p = Before(R, e.T + 1);
            if (off.Waits && p >= 0 && R[p] >= off.T) {
                long w = R[p]; int by = rd[at][p].By; c.HandOvers++; c.Ready += (e.T - Math.Max(w, from)) * ms; bool outside = by == 0 || by == at || !names.ContainsKey(by);
                if (steps && e.T > w) c.Steps.Add(new Step { From = Math.Max(w, from), To = e.T, Thread = at, What = "ready, not on a processor yet" });
                if (steps) c.Steps.Add(new Step { From = Math.Max(off.T, from), To = Math.Max(w, from), Thread = at, What = outside ? "sleeps until the card, a timer, a file or Windows wakes it" : "slept until " + of(by).Name + " woke it", Path = e.Path });
                if (outside) { double z = Math.Max(0, w - Math.Max(off.T, from)) * ms; c.Outside += z; o.Sleeps += z; Put(c.WaitPaths, e.Path, z); t = off.T; } else { t = w; at = by; }
            } else { c.Taken += (e.T - Math.Max(off.T, from)) * ms; t = off.T; }
        }
        return c;
    }
}

// A trace on disk, packed: only the game's own threads, a few MB a second
public static class TraceFile {
    // Each path under the row it belongs to: the same thread at the same moment
    public static List<Recorder.Row> Join(List<Recorder.Row> rows) {
        var at = new Dictionary<long, List<Recorder.Row>>(); foreach (var r in rows) if (r.Kind == 3) { List<Recorder.Row> l; if (!at.TryGetValue(r.T, out l)) at[r.T] = l = new List<Recorder.Row>(1); l.Add(r); }
        var o = new List<Recorder.Row>(rows.Count); foreach (var r in rows) { if (r.Kind == 3) continue; var x = r; x.Path = -1; List<Recorder.Row> l; if (r.Kind != 1 && at.TryGetValue(r.T, out l)) foreach (var p in l) if (p.A == r.A) x.Path = p.B; o.Add(x); }
        return o;
    }
    public static void Save(string path, Recorder r, IDictionary<int, string> names, Symbols symbols, long from, long to, double hz) { Save(path, Join(r.Rows), r.Paths, names, symbols.Of, from, to, hz); }
    public static void Save(string path, List<Recorder.Row> rows, List<ulong[]> paths, IDictionary<int, string> names, Func<ulong, string> symbol, long from, long to, double hz) {
        var ids = new Dictionary<string, int>(); Func<ulong, int> id = ip => { string s = symbol(ip); int k; if (!ids.TryGetValue(s, out k)) ids[s] = k = ids.Count; return k; };
        var at = new int[rows.Count]; for (int i = 0; i < at.Length; i++) if (rows[i].Kind == 2) at[i] = id(rows[i].Ip);
        var P = paths.Select(p => { var l = new List<int>(); foreach (ulong ip in p) { int k = id(ip); if (l.Count == 0 || l[l.Count - 1] != k) l.Add(k); } return l; }).ToArray();       // a function that calls itself is named once
        using (var w = new BinaryWriter(new BufferedStream(new System.IO.Compression.GZipStream(File.Create(path), System.IO.Compression.CompressionLevel.Fastest), 1 << 20), Encoding.UTF8)) {
            w.Write(0x32504f4c); w.Write(from); w.Write(to); w.Write(hz); w.Write(names.Count); foreach (var n in names) { w.Write(n.Key); w.Write(n.Value ?? ""); }
            w.Write(ids.Count); foreach (var s in ids.OrderBy(x => x.Value)) w.Write(s.Key); w.Write(P.Length); foreach (var p in P) { w.Write(p.Count); foreach (int k in p) w.Write(k); }
            w.Write(rows.Count); for (int i = 0; i < at.Length; i++) { var x = rows[i]; w.Write(x.T); w.Write(x.Kind); w.Write(x.A); w.Write(x.Kind == 2 ? at[i] : x.Kind == 0 && x.Ip == 1 ? x.B | int.MinValue : x.B); if (x.Kind != 1) w.Write(x.Path); }
        }
    }
    public class Read { public long From, To; public double Hz; public Dictionary<int, string> Names = new Dictionary<int, string>(); public string[] What; public int[][] Paths = new int[0][]; public List<Recorder.Row> Rows;
        static readonly System.Text.RegularExpressions.Regex Dull = new System.Text.RegularExpressions.Regex(@"^(std|core|alloc|\w+\.dll: |.*\.dll$|Windows' kernel|__scrt|_?mainCRT|invoke_main|<?(std|core|alloc)::)|closure_env\$|FnOnce|LocalKey|__rust_|catch_unwind|panicking|^BaseThreadInitThunk", System.Text.RegularExpressions.RegexOptions.IgnoreCase);
        static string Short(string f) { string q = null; while (q != f) { q = f; f = System.Text.RegularExpressions.Regex.Replace(f, @"<[^<>]*>", ""); } return f == "" ? q : f; }
        // The path in words, innermost first: the functions of the program, without those of Windows and of the language. All: every one of them
        public string Say(int path, int most, bool all) {
            if (path == -2) return "(stretches too short for a sample)"; if (path < 0 || path >= Paths.Length) return "(no path)"; var o = new List<string>(); foreach (int k in Paths[path]) { string f = What[k]; if (!all && Dull.IsMatch(f)) continue; f = Short(f); if (o.Count == 0 || o[o.Count - 1] != f) o.Add(f); }
            if (o.Count == 0) return all || Paths[path].Length == 0 ? "(no path)" : Say(path, most, true); return string.Join(" < ", o.Take(most)) + (o.Count > most ? " < ..." : "");
        }
        // The same paths, cut at so many functions, added up
        public List<KeyValuePair<string, double>> Sum(Dictionary<int, double> of, int most) { var d = new Dictionary<string, double>(); foreach (var x in of) { string k = Say(x.Key, most, false); double v; d.TryGetValue(k, out v); d[k] = v + x.Value; } return d.OrderByDescending(x => x.Value).ToList(); }
        // Every path through a function, over all threads: ms that ran (samples), and ms asleep in it
        public List<Tuple<double, double, string>> Through(string function, long from, long to, int most) {
            var hit = Paths.Select(p => p.Any(k => What[k].IndexOf(function, StringComparison.OrdinalIgnoreCase) >= 0)).ToArray(); var run = new Dictionary<int, double>(); var sleep = new Dictionary<int, double>(); var off = new Dictionary<int, long>(); double ms = 1000 / Hz;
            foreach (var r in Rows) {
                if (r.T < from || r.T > to) continue;
                if (r.Kind == 2 && r.Path >= 0 && hit[r.Path]) { double v; run.TryGetValue(r.Path, out v); run[r.Path] = v + 1; }
                if (r.Kind == 0) { long t; if (off.TryGetValue(r.A, out t)) { off.Remove(r.A); if (r.Path >= 0 && hit[r.Path]) { double v; sleep.TryGetValue(r.Path, out v); sleep[r.Path] = v + (r.T - t) * ms; } } if (r.Ip == 1) off[r.B] = r.T; }
            }
            var all = new Dictionary<string, double[]>(); foreach (var x in run) { string k = Say(x.Key, most, false); double[] v; if (!all.TryGetValue(k, out v)) all[k] = v = new double[2]; v[0] += x.Value; } foreach (var x in sleep) { string k = Say(x.Key, most, false); double[] v; if (!all.TryGetValue(k, out v)) all[k] = v = new double[2]; v[1] += x.Value; }
            return all.Select(x => Tuple.Create(x.Value[0], x.Value[1], x.Key)).OrderByDescending(x => x.Item1 + x.Item2).ToList();
        }
        // The thread that hands the game's own pictures over: its being on a processor at these moments stands out most from how much it works anyway.
        // Generated pictures come from a thread of the upscaler's, so the share of the moments that are the game's own is the second number. Thread 0: none stands out
        public Tuple<int, double> Presenter(long[] moments) {
            foreach (var x in Presenters(moments).Where(x => x.Item2 > .15 && x.Item2 - x.Item3 > .1)) { string n = Names[x.Item1] ?? ""; if (n.IndexOf("Presenter", StringComparison.OrdinalIgnoreCase) < 0 && !n.StartsWith("sl.")) return Tuple.Create(x.Item1, x.Item2 > .8 ? 1 : x.Item2); }
            return Tuple.Create(0, 0.0);
        }
        // Those of the moments at which this thread was on a processor: the pictures it handed over itself
        public long[] Own(long[] moments, int thread) {
            var o = new List<long>(); var m = moments.Where(x => x > From && x < To).OrderBy(x => x).ToArray(); int k = 0; bool on = false;
            foreach (var r in Rows) { for (; k < m.Length && m[k] < r.T; k++) if (on) o.Add(m[k]); if (r.Kind == 0) { if (r.B == thread) on = false; if (r.A == thread) on = true; } } return o.ToArray();
        }
        // thread, share of the moments it was on, share of the time it works
        public List<Tuple<int, double, double>> Presenters(long[] moments) {
            var m = moments.Where(x => x > From && x < To).OrderBy(x => x).ToArray(); var since = new Dictionary<int, long>(); var works = new Dictionary<int, long>(); var hits = new Dictionary<int, int>(); int k = 0;
            foreach (var r in Rows) {
                for (; k < m.Length && m[k] < r.T; k++) foreach (int x in since.Keys) { int h; hits.TryGetValue(x, out h); hits[x] = h + 1; }
                if (r.Kind != 0) continue; long s; if (since.TryGetValue(r.B, out s)) { long w; works.TryGetValue(r.B, out w); works[r.B] = w + r.T - s; since.Remove(r.B); } if (Names.ContainsKey(r.A)) since[r.A] = r.T;
            }
            return hits.Select(x => { long w; works.TryGetValue(x.Key, out w); return Tuple.Create(x.Key, x.Value / (double)Math.Max(1, m.Length), w / (double)(To - From)); }).OrderByDescending(x => x.Item2 - x.Item3).ToList();
        }
        public Chain Walk(long from, long to, int start) { return Walk(from, to, start, false); }
        public Chain Walk(long from, long to, int start, bool steps) { return Chain.Walk(Rows, Names, x => What[(int)x], Math.Max(from, From), Math.Min(to, To), Hz, start, steps); } }
    public static Read Load(string path) {
        using (var f = new BinaryReader(new BufferedStream(new System.IO.Compression.GZipStream(File.OpenRead(path), System.IO.Compression.CompressionMode.Decompress), 1 << 20), Encoding.UTF8)) {
            if (f.ReadInt32() != 0x32504f4c) throw new InvalidDataException("not a trace of this loop"); var r = new Read { From = f.ReadInt64(), To = f.ReadInt64(), Hz = f.ReadDouble() }; for (int n = f.ReadInt32(); n > 0; n--) { int k = f.ReadInt32(); r.Names[k] = f.ReadString(); }
            r.What = new string[f.ReadInt32()]; for (int i = 0; i < r.What.Length; i++) r.What[i] = f.ReadString(); r.Paths = new int[f.ReadInt32()][]; for (int i = 0; i < r.Paths.Length; i++) { var p = new int[f.ReadInt32()]; for (int k = 0; k < p.Length; k++) p[k] = f.ReadInt32(); r.Paths[i] = p; }
            int m = f.ReadInt32(); r.Rows = new List<Recorder.Row>(m);
            for (; m > 0; m--) { var x = new Recorder.Row { T = f.ReadInt64(), Kind = f.ReadByte(), A = f.ReadInt32(), B = f.ReadInt32(), Path = -1 }; if (x.Kind != 1) x.Path = f.ReadInt32(); if (x.Kind == 2) { x.Ip = (ulong)x.B; x.B = 0; } else if (x.Kind == 0 && x.B < 0) { x.B &= int.MaxValue; x.Ip = 1; } r.Rows.Add(x); }
            r.Rows = r.Rows.OrderBy(x => x.T).ToList(); if (r.Rows.Count > 0) { r.From = Math.Max(r.From, r.Rows.Min(x => x.T)); r.To = Math.Min(r.To, r.Rows.Max(x => x.T)); }      // starting and stopping a trace takes Windows a moment
            return r;
        }
    }
}}
