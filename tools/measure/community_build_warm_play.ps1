# Build community, warm cache-community (OPT settings), then start the OPT launcher.
& '@WORK@\victory-cache\scripts\community_build_warm_low.ps1'
$log = '@WORK@\victory-cache\logs\community-build-warm.txt'
if (-not (Select-String -Path $log -Pattern 'warm end' -Quiet)) { "NOT STARTED: no warm end" | Add-Content $log; exit 1 }
if (Select-String -Path $log -Pattern 'BUILD FAILED' -Quiet) { exit 1 }
"play start $(Get-Date -Format HH:mm:ss)" | Add-Content $log
Start-Process -FilePath '@WORK@\runners\PLAY-REVICTORY-COMMUNITY-OPT-4K.cmd' -WorkingDirectory '@WORK@\runners'
