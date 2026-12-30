# 12/30: the first flight with VIrage 1.0.0: v9d (records the camera behind the place VIrage needs), same route (scenes) as camera\off.csv with 0.7.3. Own work folder; the loop of prs\fixes. -Show starts nothing.
param([switch]$Show, [string]$Pics = '')     # -Pics <folder>: a picture of the window every 2 s
$ErrorActionPreference = 'Stop'
$v = '@WORK@\GTA6\PrivateBuildV8'; $w = "$v\cache\loop-fly"; $old = "$v\prs\ports\scripts\improve"; $new = "$v\prs\fixes\scripts\improve"; $work = "$w\work100"
New-Item -ItemType Directory -Force $work, "$work\runs", "$work\logs", "$work\mods", "$w\camera" | Out-Null
if (-not (Test-Path "$work\settings")) { Copy-Item "$w\work\settings" "$work\settings" -Recurse; Copy-Item "$w\work\*.toml", "$w\work\live.txt" $work }
$c = Get-Content "$old\config.local.json" -Raw | ConvertFrom-Json; $c.virage = "$v\tools-virage\v1.0.0\virage-v1.0.0-win-x64"; $c.work = $work
[IO.File]::WriteAllText("$new\config.local.json", ($c | ConvertTo-Json -Depth 8))
$all = (((& "$w\results-fly.ps1" -Show | Where-Object { $_ -like 'NATIVE*' }) -replace '^NATIVE\s+', '') -replace 'exe=\S+', "exe=$w\fly-v9d\vodka.exe") + ' LARP_LOG=info LARP_FRAME_PACING=1 LARP_PC_STEPS=0'
if ($Show) { $all; $c.virage; $c.work; return }
if ($Pics) { New-Item -ItemType Directory -Force "$w\$Pics" | Out-Null; $s = Start-Process powershell -WindowStyle Hidden -PassThru -ArgumentList '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "$w\shots-window.ps1", '-Out', "$w\$Pics", '-Every', '2', '-Skip', '60', '-Max', '60', '-Process', 'larp-134-v6' }
$p = Start-Process powershell -WindowStyle Hidden -PassThru -Wait -RedirectStandardOutput "$w\camera\v100.out" -ArgumentList "-NoProfile -ExecutionPolicy Bypass -File `"$new\loop.ps1`" ab `"other:$all`" `"v100:$all LARP_PC_TICKS_FILE=$w\camera\v100.csv`" -Starts 0 -Track scenes"
"$(Get-Date -Format HH:mm:ss) exit $($p.ExitCode)"
if ($Pics -and -not $s.HasExited) { Stop-Process -Id $s.Id }
