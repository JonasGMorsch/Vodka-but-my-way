# 12/26: seconds since the last key or mouse, the program in front, and whether a game is open
Add-Type @"
using System; using System.Runtime.InteropServices;
public class LI { [StructLayout(LayoutKind.Sequential)] public struct I { public uint s; public uint t; } [DllImport("user32.dll")] public static extern bool GetLastInputInfo(ref I i);
[DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow(); [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint p); }
"@
$i=New-Object LI+I; $i.s=8; [void][LI]::GetLastInputInfo([ref]$i); $p=0; [void][LI]::GetWindowThreadProcessId([LI]::GetForegroundWindow(),[ref]$p)
"{0:HH:mm:ss} idle {1:n0} s, in front: {2}, game open: {3}" -f (Get-Date),(([Environment]::TickCount-$i.t)/1000),(Get-Process -Id $p -ErrorAction SilentlyContinue).ProcessName,[bool](Get-Process larp-134* -ErrorAction SilentlyContinue)
