# 12/30: another program takes 3 GB of the card while the game flies, twice for a minute, as a browser would (hold-card). One drive of four laps (laps4), v9d; stops inside against outside. -Show starts nothing.
param([switch]$Show, [int]$MiB = 3000)
$ErrorActionPreference = 'Stop'
$v = '@WORK@\GTA6\PrivateBuildV8'; $w = "$v\cache\loop-fly"; $l = "$v\prs\ports\scripts\improve"; $h = '@WORK@\victory-cache\tools\hold-card\target\release\hold-card.exe'
foreach ($f in $h, "$w\fly-v9d\vodka.exe") { if (-not (Test-Path $f)) { throw "missing: $f" } }
$all = (((& "$w\results-fly.ps1" -Show | Where-Object { $_ -like 'NATIVE*' }) -replace '^NATIVE\s+', '') -replace 'exe=\S+', "exe=$w\fly-v9d\vodka.exe") + ' LARP_LOG=info'
if ($Show) { $all; return }
New-Item -ItemType Directory -Force "$w\browser" | Out-Null; Remove-Item "$w\browser\*" -ErrorAction SilentlyContinue
"started $([DateTime]::UtcNow.ToString('HH:mm:ss')) UTC"
$g = foreach ($at in 150, 270) { Start-Process $h -ArgumentList $MiB, $at, 60 -WindowStyle Hidden -PassThru -RedirectStandardOutput "$w\browser\hold-$at.txt" -RedirectStandardError "$w\browser\hold-$at.err" }
$p = Start-Process powershell -WindowStyle Hidden -PassThru -Wait -RedirectStandardOutput "$w\browser\fly.out" -ArgumentList "-NoProfile -ExecutionPolicy Bypass -File `"$l\loop.ps1`" ab `"other:$all`" `"browser:$all`" -Starts 0 -Track laps4"
$g | Where-Object { -not $_.HasExited } | Stop-Process -Force
"$([DateTime]::UtcNow.ToString('HH:mm:ss')) UTC exit $($p.ExitCode)"
