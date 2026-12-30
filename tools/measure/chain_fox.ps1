# Foxhound SOFT_VIEWS A/B (self-built foxhound tree, R194 env): run207 warm-up (copies, discard: cold driver/pipeline cache),
# then interleaved run208 off / run209 copies / run210 off / run211 copies. One victory.exe at a time; stops on device removal.
$S = '@WORK@\victory-cache\scripts'
$Log = '@WORK@\victory-cache\setup-log.txt'
function WaitFree { while (Get-Process victory -ErrorAction SilentlyContinue) { Start-Sleep -Seconds 5 }; Start-Sleep -Seconds 10 }
$plan = @(@('run212', 'copies', 330), @('run213', '0', 330), @('run214', 'copies', 330), @('run215', '0', 330))
# 212-215: fresh data dir per run (run209's save roll v28->v29 left 210/211 stuck in the menu).
Add-Content $Log ("[{0}] CHAIN fox2 start" -f (Get-Date -Format 'HH:mm:ss'))
foreach ($r in $plan) {
  WaitFree
  robocopy '@WORK@\victory-data' '@WORK@\foxhound-data' /MIR /NFL /NDL /NJH /NJS /NP | Out-Null
  & powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $S 'launch_fox.ps1') -Run $r[0] -Soft $r[1] -Cap $r[2]
  $end = Select-String -Path $Log -Pattern ("RUN {0} end why=" -f $r[0]) | Select-Object -Last 1
  if ($end -and $end.Line -match 'device-removed') { Add-Content $Log ("[{0}] CHAIN fox stopped: {1} device removed" -f (Get-Date -Format 'HH:mm:ss'), $r[0]); break }
}
Add-Content $Log ("[{0}] CHAIN fox2 done" -f (Get-Date -Format 'HH:mm:ss'))
