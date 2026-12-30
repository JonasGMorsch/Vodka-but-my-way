param([string]$Cap, [string]$Out, [int]$Th = 384)
# Bake-atlas dumps: per atlas resource its frames and LAST picture; contact sheets (16 per sheet) of those last pictures.
Add-Type -AssemblyName System.Drawing
$re = '^frame-(\d+)-(\d+)-(0x[0-9a-f]+)-2048x2048-f(\d+)\.png$'
$by = @{}
Get-ChildItem $Cap -Filter '*-2048x2048-*.png' | ForEach-Object {
  if ($_.Name -match $re) {
    $k = $Matches[3] + ' f' + $Matches[4]
    if (-not $by.ContainsKey($k)) { $by[$k] = New-Object System.Collections.ArrayList }
    [void]$by[$k].Add([pscustomobject]@{ F = [int]$Matches[1]; N = $_.FullName })
  }
}
$rows = foreach ($k in $by.Keys) { $l = $by[$k] | Sort-Object F; [pscustomobject]@{ K = $k; Frames = @($l.F); Last = $l[-1].N; LastF = $l[-1].F } }
$rows = @($rows | Sort-Object LastF)
foreach ($r in $rows) { "{0}: {1} frames {2}..{3}" -f $r.K, $r.Frames.Count, $r.Frames[0], $r.LastF }
$font = New-Object System.Drawing.Font('Arial', 10)
for ($s = 0; $s -lt $rows.Count; $s += 16) {
  $part = $rows[$s..([Math]::Min($s + 15, $rows.Count - 1))]
  $h = [Math]::Ceiling($part.Count / 4) * ($Th + 16)
  $bmp = New-Object System.Drawing.Bitmap (4 * $Th), $h
  $g = [System.Drawing.Graphics]::FromImage($bmp); $g.Clear([System.Drawing.Color]::FromArgb(40, 40, 40))
  for ($i = 0; $i -lt $part.Count; $i++) {
    $x = ($i % 4) * $Th; $y = [Math]::Floor($i / 4) * ($Th + 16)
    $im = [System.Drawing.Image]::FromFile($part[$i].Last)
    $g.DrawImage($im, $x, $y + 16, $Th, $Th); $im.Dispose()
    $g.DrawString(("{0} n{1} last{2}" -f $part[$i].K.Substring([Math]::Max(0, $part[$i].K.Length - 10)), $part[$i].Frames.Count, $part[$i].LastF), $font, [System.Drawing.Brushes]::Yellow, $x + 2, $y)
  }
  $p = "{0}_{1}.png" -f $Out, ($s / 16)
  $bmp.Save($p, [System.Drawing.Imaging.ImageFormat]::Png); $g.Dispose(); $bmp.Dispose()
  "sheet $p"
}
