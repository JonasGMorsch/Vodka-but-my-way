# community-next (community + #188 loop-exit/join-edges, #186 water LDS fix, #179 indirect-clamp ping-pong):
# build, test the touched crates, then warm cache-next, all at idle CPU priority.
$ErrorActionPreference = 'Continue'
$repo = '@WORK@\runners\revictory-cnext'
$log = '@WORK@\victory-cache\logs\next-build-warm.txt'
"start $(Get-Date -Format HH:mm:ss)" | Set-Content $log
(Get-Process -Id $PID).PriorityClass = 'Idle'
Set-Location $repo
$env:CARGO_BUILD_JOBS = '16'
& cargo build --release --locked -p victory *>&1 | Select-String -Pattern '^error|^warning|Finished|error\[' -Context 0,8 | Out-String | Add-Content $log
if ($LASTEXITCODE -ne 0) { "BUILD FAILED $(Get-Date -Format HH:mm:ss)" | Add-Content $log; exit 1 }
"built $(Get-Date -Format HH:mm:ss); tests" | Add-Content $log
foreach ($c in 'victory-shader', 'victory-dxil') {
    "-- $c" | Add-Content $log
    & cargo test --release --locked -p $c --lib *>&1 | Select-String -Pattern 'test result|FAILED|panicked|^error' | Out-String | Add-Content $log
}
"-- victory-gpu (single thread)" | Add-Content $log
& cargo test --release --locked -p victory-gpu --lib -- --test-threads=1 *>&1 | Select-String -Pattern 'test result|FAILED|panicked|^error|^    [a-z_:]+$' | Out-String | Add-Content $log
"tests end $(Get-Date -Format HH:mm:ss), warming cache-next" | Add-Content $log
$env:VICTORY_FIDELITYFX_DIR = "$repo\bin\fidelityfx-2.4.0"
$env:VICTORY_DATA_DIR = '@DATA@'
$env:VICTORY_CACHE_DIR = '@DATA@\cache-next'
& "$repo\scripts\play.ps1" -Build release -Warm -More @{VICTORY_THIN_SPLIT = '1'; VICTORY_WINDOWS_BAR_MB = '0'; VICTORY_SHADER_OPT = '2047'; VICTORY_MASK_RECIPES = '1'; VICTORY_HEAP_TWIN = '1'; VICTORY_JOIN_EDGES = '1'; VICTORY_LOOP_EXIT = '1'} *>&1 | Select-Object -Last 6 | Out-String | Add-Content $log
"warm end $(Get-Date -Format HH:mm:ss)" | Add-Content $log
