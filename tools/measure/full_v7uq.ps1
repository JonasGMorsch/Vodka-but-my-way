# 12/25: full build v7uq (locks looking first, buffer fixes, upload heaps ready), then drives against the play build v7su; uqr = ray tracing's own buffers in our heaps
$r = '@WORK@'; $b = "$r\GTA6\PrivateBuildV6\bin"; $s = "$r\victory-cache\scripts"; $t0 = Get-Date
$env:RUSTFLAGS = '-C target-cpu=native -Cprofile-use=@WORK@\pgo\v7\vodka.profdata -Cllvm-args=-no-pgo-warn-mismatch'
$env:CARGO_TARGET_DIR = "$r\runners\vodka077v5\target-pgofat"
$x = "$env:CARGO_TARGET_DIR\release\vodka.exe"; $was = (Get-FileHash $x -EA 0).Hash
& "$s\larp_build_watched.ps1" -Tag v7uq -Jobs 24 -Repo "$r\runners\vodka077v5-build" | Select-Object -Last 6
$h = (Get-FileHash $x).Hash
"built in $([int]((Get-Date) - $t0).TotalMinutes) min: $($h.Substring(0,8))"
if ($h -eq $was -or (Get-Item $x).LastWriteTime -lt $t0) { 'no new exe: stopped'; exit 1 }
$w = @(Get-WinEvent -FilterHashtable @{LogName='System'; ProviderName='Microsoft-Windows-WHEA-Logger'; StartTime=$t0} -EA 0).Count; "memory/CPU errors reported by Windows: $w"
if ($w) { 'stopped'; exit 1 }
Copy-Item $x "$b\larp-134-v7uq.exe"; Copy-Item $x "@WORK@/old\larp-134-v7uq-$($h.Substring(0,8)).exe"
$d = "$r\victory-cache\xperf\pdb-v7uq-$($h.Substring(0,8))"; New-Item -ItemType Directory -Force $d | Out-Null; Copy-Item $x, ($x -replace '\.exe$', '.pdb') $d
Remove-Item Env:RUSTFLAGS, Env:CARGO_TARGET_DIR
if (Get-Process larp-134-v6, larp-134-v7su -EA 0) { 'game open: drives not started'; exit 0 }
& "$b\ab_interleave.ps1" -Order 'uq1,su1,uq1,uqr,uqr,uq1,su1,su1,uqr,uq1,uqr,su1,uq1' -Track fast-drive-short -Tag uq1x | Out-Null
py -3.11 -I @HOME@/AppData/Local/Temp/claude/s/283522513477/scratchpad/judge/improve_here.py --read uq1x; py -3.11 -I "$s\lows.py" uq1x
'installed exe: ' + (Get-FileHash "$b\larp-134-v6.exe").Hash.Substring(0, 8)
exit 0
