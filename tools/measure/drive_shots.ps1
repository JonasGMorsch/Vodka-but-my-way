# Screen grabs of a drive every $Every s, counted from the first moment the game's window is up (12/24). Not for fps numbers.
# usage: drive_shots.ps1 -Out <folder> [-Every 4] [-Skip 60] [-Max 14] [-Burst 6: pictures in a row each time, for motion]   start it beside ab_interleave.ps1
param([Parameter(Mandatory)][string]$Out, [double]$Every = 4, [int]$Skip = 40, [int]$Max = 14, [string]$Proc = 'larp-134-v6', [int]$Burst = 1)
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
New-Item -ItemType Directory -Force $Out | Out-Null
while (-not (Get-Process $Proc -EA 0)) { Start-Sleep -Milliseconds 500 }
$t0 = (Get-Process $Proc | Select-Object -First 1).StartTime; $n = 0
while ((Get-Process $Proc -EA 0) -and $n -lt $Max) {
  $due = $Skip + $n * $Every; $now = ((Get-Date) - $t0).TotalSeconds
  if ($now -lt $due) { Start-Sleep -Milliseconds ([int](1000 * ($due - $now))) }
  try {
    $b = [Windows.Forms.Screen]::PrimaryScreen.Bounds; $all = @(); $w = [Diagnostics.Stopwatch]::StartNew()
    for ($k = 0; $k -lt $Burst; $k++) { $m = New-Object Drawing.Bitmap $b.Width, $b.Height; $g = [Drawing.Graphics]::FromImage($m); $g.CopyFromScreen($b.Location, [Drawing.Point]::Empty, $b.Size); $g.Dispose(); $all += , @($m, [int]$w.ElapsedMilliseconds) }
    $k = 0; foreach ($x in $all) { $tail = if ($Burst -gt 1) { "-$k-$($x[1])ms" } else { '' }; $x[0].Save("$Out\s$('{0:D3}' -f [int]$due)$tail.jpg", [Drawing.Imaging.ImageFormat]::Jpeg); $x[0].Dispose(); $k++ }
  } catch { "$due $_" | Add-Content "$Out\errors.txt" }
  $n++
}
