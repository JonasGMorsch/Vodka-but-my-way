# GPU-regression bisect, step 1: warm cache-bisect with VICTORY_SHADER_OPT=1279 (the pre-#162/#163/#164
# setting, no MASK_RECIPES) at idle CPU priority, using the already-built community victory.exe.
$ErrorActionPreference = 'Continue'
$repo = '@WORK@\runners\revictory-community'
$log = '@WORK@\victory-cache\logs\bisect-1279-warm.txt'
"start $(Get-Date -Format HH:mm:ss)" | Set-Content $log
(Get-Process -Id $PID).PriorityClass = 'Idle'
Set-Location $repo
$env:VICTORY_FIDELITYFX_DIR = "$repo\bin\fidelityfx-2.4.0"
$env:VICTORY_DATA_DIR = '@DATA@'
$env:VICTORY_CACHE_DIR = '@DATA@\cache-bisect'
& "$repo\scripts\play.ps1" -Build release -Warm -More @{VICTORY_THIN_SPLIT = '1'; VICTORY_WINDOWS_BAR_MB = '0'; VICTORY_SHADER_OPT = '1279'; VICTORY_HEAP_TWIN = '1'} *>&1 | Select-Object -Last 6 | Out-String | Add-Content $log
"warm end $(Get-Date -Format HH:mm:ss)" | Add-Content $log
