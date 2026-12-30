# community-next built for this CPU (Haswell-EP: AVX2, FMA3, BMI1/2, LZCNT, MOVBE) into target-hsw,
# at idle priority, beside the plain build the game may be running from.
$ErrorActionPreference = 'Continue'
$repo = '@WORK@\runners\revictory-cnext'
$log = '@WORK@\victory-cache\logs\next-hsw-build.txt'
"start $(Get-Date -Format HH:mm:ss)" | Set-Content $log
(Get-Process -Id $PID).PriorityClass = 'Idle'
Set-Location $repo
$env:CARGO_BUILD_JOBS = '16'
$env:CARGO_TARGET_DIR = "$repo\target-hsw"
$env:RUSTFLAGS = '-C target-cpu=haswell'
& cargo build --release --locked -p victory *>&1 | Select-String -Pattern '^error|^warning|Finished|error\[' -Context 0,8 | Out-String | Add-Content $log
if ($LASTEXITCODE -ne 0) { "BUILD FAILED $(Get-Date -Format HH:mm:ss)" | Add-Content $log; exit 1 }
"built $(Get-Date -Format HH:mm:ss)" | Add-Content $log
