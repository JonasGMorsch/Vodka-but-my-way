# Pictures of the screen the game is on every few seconds while the game runs, to compare by eye. Start it in a second window beside loop.ps1; never during a run whose numbers count.
#   .\shots.ps1 -Out <folder> [-Every 4] [-Skip 60] [-Max 14] [-Burst 6]     Burst: so many in a row each time, for things that flicker or move
# Look through them before you share any: they show whatever is on the screen. SPDX-License-Identifier: GPL-3.0-or-later
param([Parameter(Mandatory)][string]$Out, [double]$Every = 4, [int]$Skip = 40, [int]$Max = 14, [int]$Burst = 1, [string]$Process = 'vodka-loop', [switch]$Png)
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
Add-Type 'using System.Runtime.InteropServices; public class Dpi { [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(System.IntPtr c); }'
[void][Dpi]::SetProcessDpiAwarenessContext([IntPtr]-4)
New-Item -ItemType Directory -Force $Out | Out-Null
while (-not ($p = Get-Process -Name $Process -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne 0 } | Select-Object -First 1)) { Start-Sleep -Milliseconds 500 }
$from = $p.StartTime
for ($n = 0; $n -lt $Max -and -not $p.HasExited; $n++) {
    $due = $Skip + $n * $Every; $wait = $due - ((Get-Date) - $from).TotalSeconds; if ($wait -gt 0) { Start-Sleep -Milliseconds ([int](1000 * $wait)) }
    $p.Refresh(); $h = $p.MainWindowHandle; if ($h -eq [IntPtr]::Zero) { continue }     # (No window: no picture, rather than one of something else.)
    $b = [Windows.Forms.Screen]::FromHandle($h).Bounds
    for ($k = 0; $k -lt $Burst; $k++) {
        $p.Refresh(); if ($p.HasExited -or $p.MainWindowHandle -ne $h) { break }     # (the game has closed: what is there now is somebody's desktop)
        $m = New-Object Drawing.Bitmap $b.Width, $b.Height; $g = [Drawing.Graphics]::FromImage($m); $g.CopyFromScreen($b.Location, [Drawing.Point]::Empty, $b.Size); $g.Dispose()
        if ($Png) { $c = $m.Clone((New-Object Drawing.Rectangle ([int]($b.Width * .3)), ([int]($b.Height * .3)), ([int]($b.Width * .6)), ([int]($b.Height * .6))), $m.PixelFormat); $c.Save((Join-Path $Out ('s{0:D3}-{1}.png' -f [int]$due, $k)), [Drawing.Imaging.ImageFormat]::Png); $c.Dispose(); $m.Dispose(); continue }     # (the middle, as it is: grain needs a picture without losses)
        $m.Save((Join-Path $Out ('s{0:D3}-{1}.jpg' -f [int]$due, $k)), [Drawing.Imaging.ImageFormat]::Jpeg); $m.Dispose()
    }
}
