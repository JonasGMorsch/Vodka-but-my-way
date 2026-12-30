# 12/26: one picture of the main screen in its real pixels. usage: hunt_shot.ps1 -Out <file.jpg>
param([Parameter(Mandatory)][string]$Out)
Add-Type -AssemblyName System.Drawing
Add-Type -Namespace H -Name U -MemberDefinition '[DllImport("user32.dll")] public static extern bool SetProcessDPIAware(); [DllImport("user32.dll")] public static extern int GetSystemMetrics(int i);'
[void][H.U]::SetProcessDPIAware(); $w=[H.U]::GetSystemMetrics(0); $h=[H.U]::GetSystemMetrics(1)
$b=New-Object System.Drawing.Bitmap $w,$h; $g=[System.Drawing.Graphics]::FromImage($b); $g.CopyFromScreen(0,0,0,0,$b.Size)
$b.Save($Out,[System.Drawing.Imaging.ImageFormat]::Jpeg); $g.Dispose(); $b.Dispose(); "$w x $h"
