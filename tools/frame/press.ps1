# press.ps1 -Keys "ESC,RIGHT" -Shot name : brings the test game's window to the front, presses keys by scan code (each 90 ms), takes a picture
param([string]$Keys='', [string]$Shot='', [int]$Gap=700, [int]$Wait=1500)
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System; using System.Runtime.InteropServices; using System.Threading;
public static class KeyIn { [StructLayout(LayoutKind.Explicit, Size=40)] struct IN { [FieldOffset(0)] public int type; [FieldOffset(8)] public ushort vk; [FieldOffset(10)] public ushort scan; [FieldOffset(12)] public uint flags; }
 [DllImport("user32.dll")] static extern uint SendInput(uint n, IN[] i, int size); [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h); [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow(); [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
 [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint p);
 public static void Press(ushort scan, bool ext, int ms) { var a=new IN[1]; a[0].type=1; a[0].scan=scan; a[0].flags=(uint)(8|(ext?1:0)); SendInput(1,a,40); Thread.Sleep(ms); a[0].flags|=2; SendInput(1,a,40); } }
'@
[void][KeyIn]::SetProcessDPIAware(); $g=Get-Process larp-134-v6 | ? { $_.MainWindowHandle -ne 0 } | select -First 1; if(-not $g){ 'no game window'; exit 1 }
$codes=@{ESC=1;ENTER=0x1C;SPACE=0x39;UP=0x148;DOWN=0x150;LEFT=0x14B;RIGHT=0x14D;Q=0x10;E=0x12;TAB=0x0F;BACK=0x0E;P=0x19;W=0x11;S=0x1F;A=0x1E;D=0x20;F=0x21;M=0x32;F5=0x3F;F10=0x44}
if($Keys){ (New-Object -ComObject WScript.Shell).AppActivate($g.Id) | Out-Null; [void][KeyIn]::SetForegroundWindow($g.MainWindowHandle); Start-Sleep -Milliseconds 400; $p=0; [void][KeyIn]::GetWindowThreadProcessId([KeyIn]::GetForegroundWindow(),[ref]$p); if($p -ne $g.Id){ "the game is not in front ($p): no key sent"; exit 1 }
 foreach($k in $Keys -split ','){ $c=$codes[$k]; [KeyIn]::Press([uint16]($c -band 0xFF),($c -ge 0x100),90); Start-Sleep -Milliseconds $Gap } }
Start-Sleep -Milliseconds $Wait
if($Shot){ Add-Type @"
using System; using System.Runtime.InteropServices; public static class Rc { public struct R { public int l,t,r,b; } [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r); }
"@
 $r=New-Object Rc+R; [void][Rc]::GetWindowRect($g.MainWindowHandle,[ref]$r); $w=$r.r-$r.l; $h=$r.b-$r.t; $m=New-Object Drawing.Bitmap $w,$h; [Drawing.Graphics]::FromImage($m).CopyFromScreen($r.l,$r.t,0,0,$m.Size); $q=New-Object Drawing.Bitmap $m,1280,([int](1280*$h/$w)); $q.Save("@WORK@\GTA6\PrivateBuildV8\cache\loop-fly\shots\$Shot.png"); $m.Save("@WORK@\GTA6\PrivateBuildV8\cache\loop-fly\shots\$Shot-full.jpg",[Drawing.Imaging.ImageFormat]::Jpeg); "picture $Shot ($w x $h at $($r.l),$($r.t))" }
