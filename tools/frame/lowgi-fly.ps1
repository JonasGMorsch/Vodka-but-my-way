# 12/30: the light's memory at low global illumination (low_gi_fix.py): was = as played, mark = the light 40 times as bright where the level is Low, fix. v9g. -Pics was,mark,fix: stand3d, bursts of 8. Otherwise the scenes, was fix fix was.
param([string]$Pics = '', [int]$Starts = 4, [string]$Track = 'stand3d')
$ErrorActionPreference = 'Stop'
$v = '@WORK@\GTA6\PrivateBuildV8'; $w = "$v\cache\loop-fly"; $l = "$v\prs\ports\scripts\improve"
$all = ((& "$w\long-fly.ps1" -Name v9g -Show) -join ' ').Trim(); $swap = @{ was = "$v\bin\direct\wide-nospill"; fix = "$w\swap-lowgi"; mark = "$w\swap-lowgi-mark" }
function Get-Set([string]$n) { if ($all -notmatch 'LARP_PC_RENDER_SWAP=\S+') { throw 'no swap folder' }; "${n}:" + ($all -replace 'LARP_PC_RENDER_SWAP=\S+', "LARP_PC_RENDER_SWAP=$($swap[$n])") }
if (-not $Pics) { $s = @((Get-Set 'was'), (Get-Set 'fix')); & "$l\loop.ps1" ab @s -Starts $Starts -Track scenes *> "$w\lowgi.out"; return }
foreach ($n in $Pics -split ',') {
    $o = "$w\lowgi-$n-$Track"; New-Item -ItemType Directory -Force $o | Out-Null; $other = $(if ($n -eq 'was') { 'fix' } else { 'was' })
    $s = Start-Process powershell -WindowStyle Hidden -PassThru -ArgumentList '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "$w\shots-window.ps1", '-Out', $o, '-Every', '4', '-Skip', '45', '-Max', '34', '-Burst', '8', '-Process', 'larp-134-v6'
    $p = Start-Process powershell -WindowStyle Hidden -PassThru -Wait -RedirectStandardOutput "$w\lowgi-$n.out" -ArgumentList "-NoProfile -ExecutionPolicy Bypass -File `"$l\loop.ps1`" ab `"$(Get-Set $other)`" `"$(Get-Set $n)`" -Starts 0 -Track $Track"
    if (-not $s.HasExited) { Stop-Process -Id $s.Id }
    $r = Get-ChildItem "$w\work\runs" -Directory | Sort-Object Name | Select-Object -Last 1
    "$(Get-Date -Format HH:mm:ss) $n $($r.Name) | swapped: $(@(Select-String -LiteralPath "$($r.FullName)\victory.log" -Pattern '34fb51b8a0312e82.compute.dxil').Count) | $((Select-String -LiteralPath "$w\lowgi-$n.out" -Pattern 'fps,' | Select-Object -Last 1).Line)"
}
