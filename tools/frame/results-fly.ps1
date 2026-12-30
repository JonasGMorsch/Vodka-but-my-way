# 12/29: the runs behind the chart and tables of the fork's RESULTS.md. About 55 minutes, nobody at the PC. -Show starts nothing.
#   1. v8o, a long drive (7 laps in one start) with info logs and pictures: errors, pauses, lost card
#   2. the official 1.1.3 with its own settings, cache and name: 4 laps, the first of them does not count
#   3. usual renderer and Radeon native renderer of v8o with the switches of play\switches.json, by turns: 7 starts
param([switch]$Show)
$ErrorActionPreference = 'Stop'
$v = '@WORK@\GTA6\PrivateBuildV8'; $w = "$v\cache\loop-fly"; $l = "$v\prs\ports\scripts\improve"; $off = '@WORK@\runners\vodka-continued-1.1.3\app'; $lo = "$w\improve-official"
$sw = [IO.File]::ReadAllText("$v\prs\myway\play\switches.json") | ConvertFrom-Json; $c = [IO.File]::ReadAllText("$l\config.local.json") | ConvertFrom-Json
$real = @{ LARP_PC_RENDER_PACK = "$v\bin\direct\v8o.pack"; LARP_PC_RENDER_SWAP = "$v\bin\direct\wide-nospill"; LARP_PC_RUNS_FILE = "$v\bin\direct\v7k-rows.runs"; LARP_DIRECT_CACHE = '@WORK@\runners\hustler\run\own\cache' }
$display = ([regex]'LARP_DISPLAY=\S+').Match($c.base).Value
function Words($parts) { $d = [ordered]@{}
    foreach ($m in [regex]::Matches($c.base, '(?:^|\s)((?:LARP)_\w+)=')) { if ($m.Groups[1].Value -ne 'LARP_DISPLAY') { $d[$m.Groups[1].Value] = '' } }     # nothing of our old test settings
    foreach ($p in $parts) { foreach ($q in $p.PSObject.Properties) { if ($q.Name -like 'LARP_*') { $d[$q.Name] = $(if ($real[$q.Name]) { $real[$q.Name] } else { [string]$q.Value }) } } }
    ($d.Keys | ForEach-Object { "$_=$($d[$_])" }) -join ' ' }
$exe = "exe=$w\full-v8o\vodka.exe"; $usual = "$exe $(Words @($sw.both, $sw.usual)) LARP_DIRECT=0"; $native = "$exe $(Words @($sw.both, $sw.native))"
$o = $c.PSObject.Copy(); $o.exe = "$w\official113\vodka-continued.exe"; $o.shaders = "$off\shader-replace"; $o.cache = "$v\cache\vc"; $o.name = 'larp-134-vo113'; $o.base = "$display LARP_CACHE_GC=0 LARP_PIPELINE_WORKERS=32 LARP_FSR_VERSION=4.1"
New-Item -ItemType Directory -Force $lo | Out-Null; Copy-Item "$l\*.ps1","$l\native.cs","$l\candidates.json" $lo -Force; [IO.File]::WriteAllText("$lo\config.local.json", ($o | ConvertTo-Json -Depth 5))
foreach ($f in "$w\full-v8o\vodka.exe", $o.exe, $o.shaders, $o.cache, $real.LARP_PC_RENDER_PACK, $real.LARP_PC_RENDER_SWAP, $real.LARP_PC_RUNS_FILE, $real.LARP_DIRECT_CACHE) { if (-not (Test-Path $f)) { throw "missing: $f" } }
if ($Show) { "USUAL  $usual"; "NATIVE $native"; "OFFICIAL $($o.base) name $($o.name) cache $($o.cache)"; return }
$p = Start-Process powershell -WindowStyle Hidden -PassThru -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File',"$l\shots.ps1",'-Out',"$w\v8o-long",'-Every','12','-Skip','66','-Max','30','-Process','larp-134-v6'
& "$l\loop.ps1" ab "a:$native" "b:$native LARP_LOG=info" -Starts 0 -Track laps *> "$w\results-long.out"; if (-not $p.HasExited) { Stop-Process -Id $p.Id }
# (1b. the pauses of the session of 12/29 21:29, 48 in 69 minutes: is it the new order of the shadows? Nine places with hard changes, on, off, and v8n)
$n = "exe=$w\full-v8n\vodka.exe $(Words @($sw.both, $sw.native)) LARP_PC_RENDER_PACK=$v\bin\direct\v7k.pack LARP_PC_SHADOWS_BESIDE=0"
[GC]::Collect(); [GC]::WaitForPendingFinalizers(); Start-Sleep 15; & "$l\loop.ps1" ab "on:$native" "off:$native LARP_PC_SHADOWS_BESIDE=0" "v8n:$n" -Starts 9 -Track scenes *> "$w\results-scenes.out"
[GC]::Collect(); [GC]::WaitForPendingFinalizers(); Start-Sleep 15; & "$lo\loop.ps1" ab "official:" "official2:LARP_LOG=info" -Starts 4 -Track lap-day *> "$w\results-official.out"
[GC]::Collect(); [GC]::WaitForPendingFinalizers(); Start-Sleep 15; & "$l\loop.ps1" ab "usual:$usual" "native:$native" -Starts 6 -Track lap-day *> "$w\results-ours.out"
