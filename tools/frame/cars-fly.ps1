# 12/30: grain on cars while the camera moves slowly and low (cars3d, noon, sun), with the USER'S OWN settings.ini (copied, never changed). Sets: play, nofg (no generated pictures), nofsr (the title's own upscaler). Pictures without losses into -To (not on D:).
param([Parameter(Mandatory)][string]$To, [string]$Sets = 'play,nofg,nofsr', [string]$Track = 'cars3d', [string]$Name = 'v9g', [int]$Every = 3, [int]$Most = 30, [int]$Burst = 3)
$ErrorActionPreference = 'Stop'
$v = '@WORK@\GTA6\PrivateBuildV8'; $w = "$v\cache\loop-fly"; $l = "$v\prs\ports\scripts\improve"; $ini = "$w\work\settings\7952987A\settings.ini"
$all = ((& "$w\long-fly.ps1" -Name $Name -Show) -join ' ').Trim(); $before = [IO.File]::ReadAllBytes($ini); $own = [IO.File]::ReadAllText('@DATA@\7952987A\settings.ini')
function Set-One([string]$T, [string]$K, [string]$V) { $r = "(?m)^$K\s*=\s*[^\r\n]*"; if ([regex]::Matches($T, $r).Count -ne 1) { throw $K }; [regex]::Replace($T, $r, "$K = $V") }
try {
    foreach ($n in $Sets -split ',') {
        $t = Set-One $own 'perf_overlay' 'off'
        if ($n -match 'nofg|nofsr') { $t = Set-One $t 'frame_generation' 'off' }
        if ($n -match 'nofsr') { $t = Set-One $t 'upscaler' 'off' }
        [IO.File]::WriteAllText($ini, $t, (New-Object Text.UTF8Encoding $false))
        $o = "$To\$n"; New-Item -ItemType Directory -Force $o | Out-Null
        $s = Start-Process powershell -WindowStyle Hidden -PassThru -ArgumentList '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "$w\shots-window.ps1", '-Out', $o, '-Every', "$Every", '-Skip', '45', '-Max', "$Most", '-Burst', "$Burst", '-Process', 'larp-134-v6', '-Png'
        $null = Start-Process powershell -WindowStyle Hidden -PassThru -Wait -RedirectStandardOutput "$w\cars-$n.out" -ArgumentList "-NoProfile -ExecutionPolicy Bypass -File `"$l\loop.ps1`" ab `"other:$all`" `"${n}:$all`" -Starts 0 -Track $Track"
        if (-not $s.HasExited) { Stop-Process -Id $s.Id }
        $r = Get-ChildItem "$w\work\runs" -Directory | Sort-Object Name | Select-Object -Last 1
        "$(Get-Date -Format HH:mm:ss) $n $($r.Name) pictures $(@(Get-ChildItem $o -Filter *.png).Count) | $(@(Select-String -LiteralPath "$($r.FullName)\data\7952987A\settings.ini" -Pattern '^(frame_generation|upscaler|taa) *=').Line -join '; ') | errors $(@(Select-String -LiteralPath "$($r.FullName)\victory.log" -Pattern ' ERROR ').Count) | $((Select-String -LiteralPath "$w\cars-$n.out" -Pattern 'fps,' | Select-Object -Last 1).Line)"
    }
} finally { [IO.File]::WriteAllBytes($ini, $before) }
