# 12/30: "Ray-traced moving shadows" (rt_dynamic_shadows) off and on, v9g. It is a line of the settings file, not a variable: written into the flights' own copy before each start and put back at the end. -Pics: stand3d (16 h, sun), bursts of 8. Otherwise the scenes: off on on off after one to warm up.
param([switch]$Pics)
$ErrorActionPreference = 'Stop'
$v = '@WORK@\GTA6\PrivateBuildV8'; $w = "$v\cache\loop-fly"; $l = "$v\prs\ports\scripts\improve"; $ini = "$w\work\settings\7952987A\settings.ini"
$all = ((& "$w\long-fly.ps1" -Name v9g -Show) -join ' ').Trim(); $before = [IO.File]::ReadAllBytes($ini)
function Set-Moving([string]$On) {
    $t = [IO.File]::ReadAllText($ini); $n = [regex]::Matches($t, '(?m)^rt_dynamic_shadows\s*=\s*\w+').Count; if ($n -ne 1) { throw "rt_dynamic_shadows stands $n times in $ini" }
    [IO.File]::WriteAllText($ini, [regex]::Replace($t, '(?m)^rt_dynamic_shadows\s*=\s*\w+', "rt_dynamic_shadows = $On"), (New-Object Text.UTF8Encoding $false))
}
function Start-One([string]$On, [string]$Track, [string]$Out) {
    Set-Moving $On
    $p = Start-Process powershell -WindowStyle Hidden -PassThru -Wait -RedirectStandardOutput $Out -ArgumentList "-NoProfile -ExecutionPolicy Bypass -File `"$l\loop.ps1`" ab `"x:$all`" `"moving-${On}:$all`" -Starts 0 -Track $Track"
    $r = (Get-ChildItem "$w\work\runs" -Directory | Sort-Object Name | Select-Object -Last 1); $said = (Select-String -LiteralPath "$($r.FullName)\data\7952987A\settings.ini" -Pattern '^rt_dynamic_shadows.*').Line
    "$(Get-Date -Format HH:mm:ss) $On | $($r.Name): $said | $((Select-String -LiteralPath $Out -Pattern 'fps,' | Select-Object -Last 1).Line)"
}
try {
    if ($Pics) {
        foreach ($on in 'off', 'on') {
            $o = "$w\moving-$on"; New-Item -ItemType Directory -Force $o | Out-Null
            $s = Start-Process powershell -WindowStyle Hidden -PassThru -ArgumentList '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "$w\shots-window.ps1", '-Out', $o, '-Every', '4', '-Skip', '45', '-Max', '34', '-Burst', '8', '-Process', 'larp-134-v6'
            Start-One $on 'stand3d' "$w\moving-$on.out"; if (-not $s.HasExited) { Stop-Process -Id $s.Id }
        }
    } else { foreach ($on in 'off', 'off', 'on', 'on', 'off') { Start-One $on 'scenes' "$w\moving-lap.out" } }
} finally { [IO.File]::WriteAllBytes($ini, $before) }
