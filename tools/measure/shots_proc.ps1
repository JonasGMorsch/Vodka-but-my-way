param([string]$Run, [int]$Every = 15, [int]$Max = 60, [string]$Proc = "victory")
# Grabs the whole screen every $Every s while victory runs (visual check without the diagnostics build).
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
$dir = Join-Path '@WORK@\victory-cache\logs' ($Run + '_shots')
New-Item -ItemType Directory -Force $dir | Out-Null
$t0 = Get-Date; $n = 0
Start-Sleep -Seconds 20
while ((Get-Process $Proc -ErrorAction SilentlyContinue) -and $n -lt $Max) {
  try {
    $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $bmp = New-Object System.Drawing.Bitmap $b.Width, $b.Height
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size)
    $s = [int]((Get-Date) - $t0).TotalSeconds
    $bmp.Save((Join-Path $dir ('t{0:D4}.jpg' -f $s)), [System.Drawing.Imaging.ImageFormat]::Jpeg)
    $g.Dispose(); $bmp.Dispose(); $n += 1
  } catch {}
  Start-Sleep -Seconds $Every
}
