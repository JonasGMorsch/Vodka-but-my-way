# R243-R246 interleaved WIDE_WAKE off/on. One victory.exe at a time.
$S = '@WORK@\victory-cache\scripts'
$Log = '@WORK@\victory-cache\setup-log.txt'
function WaitFree { while (Get-Process victory -ErrorAction SilentlyContinue) { Start-Sleep -Seconds 5 }; Start-Sleep -Seconds 10 }
Add-Content $Log ("[{0}] CHAIN r243-246 start" -f (Get-Date -Format 'HH:mm:ss'))
foreach ($r in @('243', '244', '245', '246')) {
  WaitFree
  & powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $S ('launch_r' + $r + '.ps1'))
}
Add-Content $Log ("[{0}] CHAIN r243-246 done" -f (Get-Date -Format 'HH:mm:ss'))
