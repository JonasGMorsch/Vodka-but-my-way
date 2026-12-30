# 12/28: how much of the 6 GB block (LARP_LARGE_HEAP_MB) the running program ever wrote. The block begins as zeros, so a 64 KB slice with anything else in it was used.
# Reads only. Run it after the measured part: it reads the whole block (some seconds). usage: block_used.ps1 [-Name larp-134-v6] [-LeastMB 1024]
param([string]$Name = 'larp-134-v6', [int]$LeastMB = 1024)
Add-Type -TypeDefinition @'
using System; using System.Runtime.InteropServices; using System.Threading.Tasks;
public static class Block {
  [StructLayout(LayoutKind.Sequential)] public struct Mbi { public ulong Base, Alloc; public uint AllocProtect; public ushort Partition, Pad; public ulong Size; public uint State, Protect, Type, Pad2; }
  [DllImport("kernel32.dll", SetLastError=true)] static extern IntPtr OpenProcess(uint a, bool b, int id);
  [DllImport("kernel32.dll")] static extern IntPtr VirtualQueryEx(IntPtr h, ulong at, out Mbi m, IntPtr n);
  [DllImport("kernel32.dll", SetLastError=true)] static extern bool ReadProcessMemory(IntPtr h, ulong at, byte[] b, IntPtr n, out IntPtr got);
  public static string Look(int id, long least) {
    IntPtr h = OpenProcess(0x0410, false, id); if (h == IntPtr.Zero) return "cannot open: " + Marshal.GetLastWin32Error(); var r = ""; ulong at = 0; Mbi m;
    while (VirtualQueryEx(h, at, out m, (IntPtr)Marshal.SizeOf(typeof(Mbi))) != IntPtr.Zero) {
      if (m.State == 0x1000 && m.Type == 0x20000 && (m.Protect & 0xff) == 4 && (long)m.Size >= least) {
        int n = (int)(m.Size >> 21); long used = 0, bad = 0; var pages = 0; ulong b0 = m.Base; object l = new object();
        Parallel.For(0, n, new ParallelOptions { MaxDegreeOfParallelism = 8 }, i => { var b = new byte[2 << 20]; IntPtr got; if (!ReadProcessMemory(h, b0 + ((ulong)i << 21), b, (IntPtr)b.Length, out got)) { lock (l) bad++; return; }
          int u = 0; for (int s = 0; s < 32; s++) { bool any = false; for (int k = s << 16; k < (s + 1) << 16; k += 8) if (BitConverter.ToInt64(b, k) != 0) { any = true; break; } if (any) u++; } lock (l) { used += u; if (u > 0) pages++; } });
        r += string.Format("0x{0:x} {1} MB: written {2} MB in {3} of {4} large pages{5}\n", m.Base, m.Size >> 20, used >> 4, pages, n, bad > 0 ? ", unreadable " + bad : ""); }
      at = m.Base + m.Size; if (m.Size == 0) break; }
    return r == "" ? "no such block" : r; } }
'@
$g = Get-Process -Name $Name -ErrorAction Stop | Sort-Object WorkingSet64 | Select-Object -Last 1; $w = [Diagnostics.Stopwatch]::StartNew(); [Block]::Look($g.Id, [long]$LeastMB -shl 20); "read in $($w.ElapsedMilliseconds) ms"
