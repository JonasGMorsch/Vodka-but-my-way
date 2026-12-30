param([string]$Shot='')
Add-Type -AssemblyName System.Drawing,System.Windows.Forms
Add-Type @'
using System; using System.Text; using System.Runtime.InteropServices; using System.Collections.Generic;
public static class Wn { public delegate bool CB(IntPtr h, IntPtr l); [DllImport("user32.dll")] static extern bool EnumWindows(CB c, IntPtr l); [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint p); [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h); [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr h);
 public struct R { public int l,t,r,b; } [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r); [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int c); [DllImport("user32.dll")] public static extern bool SetProcessDPIAware(); [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
 public static List<string> Of(uint pid) { var o=new List<string>(); EnumWindows((h,l)=>{ uint p; GetWindowThreadProcessId(h,out p); if(p==pid){ R r; GetWindowRect(h,out r); var s=new StringBuilder(200); GetWindowText(h,s,200); o.Add(h+" visible "+IsWindowVisible(h)+" minimized "+IsIconic(h)+" "+r.l+","+r.t+" "+(r.r-r.l)+"x"+(r.b-r.t)+" "+s); } return true; },IntPtr.Zero); return o; } }
'@
[void][Wn]::SetProcessDPIAware(); $g=Get-Process larp-134-v6 | sort WorkingSet64 | select -Last 1; [Wn]::Of($g.Id)
[System.Windows.Forms.Screen]::AllScreens | % { "$($_.DeviceName) $($_.Bounds) primary $($_.Primary)" }
if($Shot){ $n=0; foreach($s in [System.Windows.Forms.Screen]::AllScreens){ $b=$s.Bounds; $m=New-Object Drawing.Bitmap $b.Width,$b.Height; [Drawing.Graphics]::FromImage($m).CopyFromScreen($b.Location,[Drawing.Point]::Empty,$b.Size); (New-Object Drawing.Bitmap $m,1280,([int](1280*$b.Height/$b.Width))).Save("@WORK@\GTA6\PrivateBuildV8\cache\loop-fly\shots\$Shot-$n.png"); $n++ } }
