# Bisect R216-R218 (foxhound own switches -> device removed ~frame 2140 in every run): R194 env + SOFT_VIEWS=copies
# (survived R209/R214) + ONE foxhound switch group per run. Fresh data dir per run; one victory.exe at a time.
$S = '@WORK@\victory-cache\scripts'
$Log = '@WORK@\victory-cache\setup-log.txt'
function WaitFree { while (Get-Process victory -ErrorAction SilentlyContinue) { Start-Sleep -Seconds 5 }; Start-Sleep -Seconds 10 }
$groups = [ordered]@{
  run219 = 'TEXTURE_POOL=1;RIPE_BLOCKS=0;TEXTURE_CATCHUP=0;TEXTURE_STAGE_MS=16;LEVELS_ON_DEMAND=0;PRELUDE_UPLOADS=1;SHOW_NEW_LATER=1;POOL_SMALL=0;TABLED_REREAD=1;QUEUE_HOST_TEXTURES=0;TEXSPK_PASS_MS=8;PASSES_HOT=1'
  run220 = 'SUBMIT_SPLIT=1;ASK_FIRST=1;OFF_LINE=1;HEAP_SYNC_FIRST=1;SYNC_IN_PLACE=1;SPANS_QUICK=1;SYNC_FINE=1;HEAP_SYNC_AT_SUBMIT=1;HELPER_PRIORITY=1'
  run221 = 'FAULT_UNLOCKED=1;STORE_BESIDE=1;GUARD_HOT=50'
  run222 = 'WC_NO_BACK_MIN_KB=1024;AMBIENT_SPECULAR=1;EARLY_DEPTH=1;LEAVE_OUT=02384a60fda6f2d0,731a39171b568298;PIPELINE_BOOK=1'
}
Add-Content $Log ("[{0}] CHAIN fox-bisect start" -f (Get-Date -Format 'HH:mm:ss'))
foreach ($r in $groups.Keys) {
  WaitFree
  robocopy '@WORK@\victory-data' '@WORK@\foxhound-data' /MIR /NFL /NDL /NJH /NJS /NP | Out-Null
  & powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $S 'launch_fox.ps1') -Run $r -Soft copies -Cap 330 -Extra $groups[$r]
}
Add-Content $Log ("[{0}] CHAIN fox-bisect done" -f (Get-Date -Format 'HH:mm:ss'))
