# Warms cache-spec with VICTORY_SHADER_OPT=3327 (1279 + 2048 SPECULATE, the new early-load pass) using target-cbv\release\victory.exe.
$ErrorActionPreference = 'Continue'
$repo = '@WORK@\runners\revictory-community'
$log = '@WORK@\victory-cache\logs\spec-3327-warm.txt'
"start $(Get-Date -Format HH:mm:ss)" | Set-Content $log
Set-Location $repo
$env:VICTORY_FIDELITYFX_DIR = "$repo\bin\fidelityfx-2.4.0"
$env:VICTORY_DATA_DIR = '@DATA@'
$env:VICTORY_CACHE_DIR = '@DATA@\cache-spec'
& "$repo\scripts\play.ps1" -Victory "$repo\target-cbv\release\victory.exe" -Warm -More @{VICTORY_THIN_SPLIT = '1'; VICTORY_WINDOWS_BAR_MB = '0'; VICTORY_SHADER_OPT = '3327'; VICTORY_HEAP_TWIN = '1'} *>&1 | Select-Object -Last 8 | Out-String | Add-Content $log
"warm end $(Get-Date -Format HH:mm:ss)" | Add-Content $log
Get-Content $log
