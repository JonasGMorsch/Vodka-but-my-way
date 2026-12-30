# Build the community branch and warm its own cache (#121 shader opt + #119 heap twin) at idle CPU
# priority while the game runs. Processes started from an idle-priority process inherit it.
$ErrorActionPreference = 'Continue'
$repo = '@WORK@\runners\revictory-community'
$log = '@WORK@\victory-cache\logs\community-build-warm.txt'
New-Item -ItemType Directory -Force (Split-Path $log) | Out-Null
"start $(Get-Date -Format HH:mm:ss)" | Set-Content $log
$me = Get-Process -Id $PID
$me.PriorityClass = 'Idle'
Set-Location $repo
$env:CARGO_BUILD_JOBS = '16'
& cargo build --release --locked -p victory *>&1 | Select-String -Pattern '^error|^warning|Finished|error\[' -Context 0,8 | Out-String | Add-Content $log
if (-not (Test-Path "$repo\target\release\victory.exe")) { "BUILD FAILED $(Get-Date -Format HH:mm:ss)" | Add-Content $log; exit 1 }
"built $(Get-Date -Format HH:mm:ss), warming cache-community" | Add-Content $log
$env:VICTORY_FIDELITYFX_DIR = "$repo\bin\fidelityfx-2.4.0"
$env:VICTORY_DATA_DIR = '@DATA@'
$env:VICTORY_CACHE_DIR = '@DATA@\cache-community'
& "$repo\scripts\play.ps1" -Build release -Warm -More @{VICTORY_THIN_SPLIT = '1'; VICTORY_WINDOWS_BAR_MB = '0'; VICTORY_SHADER_OPT = '2047'; VICTORY_MASK_RECIPES = '1'; VICTORY_HEAP_TWIN = '1'} *>&1 | Select-Object -Last 6 | Out-String | Add-Content $log
"warm end $(Get-Date -Format HH:mm:ss)" | Add-Content $log
