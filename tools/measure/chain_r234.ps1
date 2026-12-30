# R234 (ASK_SPREAD=1) then R235 (AHEAD_GAP_MB=64), after R233. One victory.exe at a time.
$S = '@WORK@\victory-cache\scripts'
$Log = '@WORK@\victory-cache\setup-log.txt'
function WaitFree { while (Get-Process victory -ErrorAction SilentlyContinue) { Start-Sleep -Seconds 5 }; Start-Sleep -Seconds 10 }
while (-not (Select-String -Path $Log -Pattern 'RUN#233 end why=' -Quiet)) { Start-Sleep -Seconds 5 }
Add-Content $Log ("[{0}] CHAIN r234-235 start" -f (Get-Date -Format 'HH:mm:ss'))
foreach ($r in @('234', '235')) {
  WaitFree
  & powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $S ('launch_r' + $r + '.ps1'))
}
Add-Content $Log ("[{0}] CHAIN r234-235 done" -f (Get-Date -Format 'HH:mm:ss'))
