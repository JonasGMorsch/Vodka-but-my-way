# 12/30: grain while the camera moves: pan3d (slow pans at three places, by day), pictures without losses into -To (not on D:). Sets: base = as played, refl = full-detail reflections, nofg = without generated pictures. v9g.
param([Parameter(Mandatory)][string]$To, [string]$Sets = 'base,refl,nofg', [string]$Track = 'pan3d')
$ErrorActionPreference = 'Stop'
$v = '@WORK@\GTA6\PrivateBuildV8'; $w = "$v\cache\loop-fly"; $l = "$v\prs\ports\scripts\improve"; $ini = "$w\work\settings\7952987A\settings.ini"
$all = ((& "$w\long-fly.ps1" -Name v9g -Show) -join ' ').Trim(); $before = [IO.File]::ReadAllBytes($ini)
try {
    foreach ($n in $Sets -split ',') {
        [IO.File]::WriteAllBytes($ini, $before); $more = ''
        if ($n -eq 'refl') { $more = ' LARP_FULL_REFLECTIONS=1' }
        elseif ($n -eq 'nofg') { $t = [IO.File]::ReadAllText($ini); if ([regex]::Matches($t, '(?m)^frame_generation\s*=\s*\w+').Count -ne 1) { throw 'frame_generation' }; [IO.File]::WriteAllText($ini, [regex]::Replace($t, '(?m)^frame_generation\s*=\s*\w+', 'frame_generation = off'), (New-Object Text.UTF8Encoding $false)) }
        elseif ($n -ne 'base') { throw "no such set: $n" }
        $o = "$To\$n"; New-Item -ItemType Directory -Force $o | Out-Null
        $s = Start-Process powershell -WindowStyle Hidden -PassThru -ArgumentList '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "$w\shots-window.ps1", '-Out', $o, '-Every', '3', '-Skip', '45', '-Max', '45', '-Burst', '4', '-Process', 'larp-134-v6', '-Png'
        $p = Start-Process powershell -WindowStyle Hidden -PassThru -Wait -RedirectStandardOutput "$w\pan-$n.out" -ArgumentList "-NoProfile -ExecutionPolicy Bypass -File `"$l\loop.ps1`" ab `"other:$all`" `"${n}:$all$more`" -Starts 0 -Track $Track"
        if (-not $s.HasExited) { Stop-Process -Id $s.Id }
        $r = Get-ChildItem "$w\work\runs" -Directory | Sort-Object Name | Select-Object -Last 1; $g = "$($r.FullName)\victory.log"
        if (-not (Get-ChildItem $o -Filter *.png)) { throw "no pictures of $n" }
        "$(Get-Date -Format HH:mm:ss) $n $($r.Name) | $((Select-String -LiteralPath $g -Pattern 'reflections: full detail.*' | Select-Object -First 1).Matches.Value) | $((Select-String -LiteralPath "$($r.FullName)\data\7952987A\settings.ini" -Pattern '^frame_generation.*').Line) | errors $(@(Select-String -LiteralPath $g -Pattern ' ERROR ').Count) | $((Select-String -LiteralPath "$w\pan-$n.out" -Pattern 'fps,' | Select-Object -Last 1).Line)"
    }
} finally { [IO.File]::WriteAllBytes($ini, $before) }
