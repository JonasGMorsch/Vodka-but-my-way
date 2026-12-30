# Foxhound with its OWN switches (play-foxhound.ps1 -SeriesS -Dlss off -Fps 60): run216 fills the pipeline book,
# then `victory warm` (prep_fox_own.ps1), then run217 + run218 measured. Fresh data dir per run; one victory.exe at a time.
$S = '@WORK@\victory-cache\scripts'
$Log = '@WORK@\victory-cache\setup-log.txt'
function WaitFree { while (Get-Process victory -ErrorAction SilentlyContinue) { Start-Sleep -Seconds 5 }; Start-Sleep -Seconds 10 }
function Fresh { robocopy '@WORK@\victory-data' '@WORK@\foxhound-data' /MIR /NFL /NDL /NJH /NJS /NP | Out-Null }
Add-Content $Log ("[{0}] CHAIN fox-own start" -f (Get-Date -Format 'HH:mm:ss'))
foreach ($r in @('run216', 'warm', 'run217', 'run218')) {
  WaitFree; Fresh
  if ($r -eq 'warm') { & powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $S 'prep_fox_own.ps1') | ForEach-Object { Add-Content $Log ("[{0}] fox-own prep: {1}" -f (Get-Date -Format 'HH:mm:ss'), $_) }; continue }
  & powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $S 'launch_fox_own.ps1') -Run $r -Cap 330
  $end = Select-String -Path $Log -Pattern ("RUN {0} end why=" -f $r) | Select-Object -Last 1
  if ($end -and $end.Line -match 'device-removed') { Add-Content $Log ("[{0}] CHAIN fox-own: {1} device removed" -f (Get-Date -Format 'HH:mm:ss'), $r) }
}
Add-Content $Log ("[{0}] CHAIN fox-own done" -f (Get-Date -Format 'HH:mm:ss'))
