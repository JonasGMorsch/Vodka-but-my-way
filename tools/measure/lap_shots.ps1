# 12/28: pictures of a lap, counted from the moment it begins ("phase flight" in the loop's log), of the screen the game is on. usage: lap_shots.ps1 -Name <i or g> -Out <folder> [-At 5,15,...]
param([string]$Name, [string]$Out, [double[]]$At = @(4,12,20,28,36,44))
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
Add-Type 'using System.Runtime.InteropServices; public class Dpi { [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(System.IntPtr c); }'
[void][Dpi]::SetProcessDpiAwarenessContext([IntPtr]-4); New-Item -ItemType Directory -Force $Out | Out-Null
$logs = '@WORK@\GTA6\PrivateBuildV8\cache\loop-fly\work\logs'; $from = Get-Date
for ($i = 0; $i -lt 1200; $i++) {
  $f = Get-ChildItem $logs -Filter "t*-$Name.log" | Where-Object { $_.LastWriteTime -gt $from } | Sort-Object LastWriteTime | Select-Object -Last 1
  if ($f) { $s = [IO.File]::Open($f.FullName,'Open','Read','ReadWrite'); $t = (New-Object IO.StreamReader $s).ReadToEnd(); $s.Close(); if ($t -match 'phase flight') { break } }
  Start-Sleep -Milliseconds 200
}
$w = [Diagnostics.Stopwatch]::StartNew(); $h = (Get-Process larp-134-v6 | Where-Object { $_.MainWindowHandle -ne 0 } | Select-Object -First 1).MainWindowHandle; $b = [Windows.Forms.Screen]::FromHandle($h).Bounds
$q = New-Object Drawing.Imaging.EncoderParameters 1; $q.Param[0] = New-Object Drawing.Imaging.EncoderParameter ([Drawing.Imaging.Encoder]::Quality), 92L; $c = [Drawing.Imaging.ImageCodecInfo]::GetImageEncoders() | Where-Object MimeType -eq 'image/jpeg'
foreach ($a in $At) { $d = $a * 1000 - $w.ElapsedMilliseconds; if ($d -gt 0) { Start-Sleep -Milliseconds ([int]$d) }
  $m = New-Object Drawing.Bitmap $b.Width, $b.Height; $g = [Drawing.Graphics]::FromImage($m); $g.CopyFromScreen($b.Location, [Drawing.Point]::Empty, $b.Size); $g.Dispose(); $m.Save("$Out\$Name-$a.jpg", $c, $q); $m.Dispose() }
"$Name $($b.Width)x$($b.Height) $($At.Count) pictures"
