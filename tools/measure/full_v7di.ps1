# 12/27: full build v7di: v7/092 with views made once, sizes remembered, only the new bytes of the frames' data and of rewritten buffers; fat LTO, one unit, native, NO PGO
$r = '@WORK@'; $b = "$r\GTA6\PrivateBuildV6\bin"; $s = "$r\victory-cache\scripts"; $t0 = Get-Date
$env:RUSTFLAGS = '-C target-cpu=native'
$env:CARGO_TARGET_DIR = "$r\runners\vodka077v5\target-nopgo"
$x = "$env:CARGO_TARGET_DIR\release\vodka.exe"; $was = (Get-FileHash $x -EA 0).Hash
& "$s\larp_build_watched.ps1" -Tag v7di -Jobs 34 -Repo "$r\runners\vodka077v5-build" | Select-Object -Last 6
$h = (Get-FileHash $x).Hash
"built in $([int]((Get-Date) - $t0).TotalMinutes) min: $($h.Substring(0,8))"
if ($h -eq $was -or (Get-Item $x).LastWriteTime -lt $t0) { 'no new exe: stopped'; exit 1 }
$w = @(Get-WinEvent -FilterHashtable @{LogName='System'; ProviderName='Microsoft-Windows-WHEA-Logger'; StartTime=$t0} -EA 0).Count; "memory/CPU errors reported by Windows: $w"
if ($w) { 'stopped'; exit 1 }
Copy-Item $x "$b\larp-134-v7di.exe"; Copy-Item $x "@WORK@/old\larp-134-v7di-$($h.Substring(0,8)).exe"
$d = "$r\victory-cache\xperf\pdb-v7di-$($h.Substring(0,8))"; New-Item -ItemType Directory -Force $d | Out-Null; Copy-Item $x, ($x -replace '\.exe$', '.pdb') $d
Remove-Item Env:RUSTFLAGS, Env:CARGO_TARGET_DIR
Remove-Item Env:CC_PREFER_CLANG_CL_OVER_MSVC, Env:CARGO_BUILD_JOBS -EA 0
'full build ready'
exit 0
