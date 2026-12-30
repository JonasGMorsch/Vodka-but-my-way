# R327c: rdna3-tester 02-12 tree (target-diag, + our dump trigger) with his NEWEST profile Play-TEST-V51-RTOFF.cmd flags EXACT, except RELAY=0/RELAY_COPY=0 (R327 RELAY=2 = device removed in boot on RX 6800). + frame-info log + ped capture. No auto-kill.

$Repo = '@WORK@\rdna3-tester-src\victory-rdna3-tester-RX7900XTX-02-12-2026'
$Cache = '@WORK@\victory-cache'
$LogDir = Join-Path $Cache 'logs'
$Game = '@GAME@\game_scarlett_master.exe'
$Keys = @('VICTORY_CAPTURE','VICTORY_0218_PSO','VICTORY_BVH_BUILDER','VICTORY_COMMIT_GATE','VICTORY_FRAME_CSV','VICTORY_FRAME_CSV_PATH','VICTORY_INDIRECT_CARD_BUDGET','VICTORY_MEM_HEARTBEAT_SEC','VICTORY_SNAPSHOT_POOL_MB','VICTORY_WINDOW_RUNS','VICTORY_RAW_KEYS','VICTORY_ASK_REPEATS','VICTORY_TITLE_SUBMIT_MERGE','VICTORY_LOG','VICTORY_PIPELINE_BOOK','VICTORY_EARLY_DRAIN_MS','VICTORY_DSTORAGE_PRIORITY','VICTORY_RESIDENT_LEAN','VICTORY_PRELUDE_UPLOAD','VICTORY_GPU_BCPACK','VICTORY_CAPTURE_FRAMES','VICTORY_CAPTURE_WORLD','VICTORY_LIST_SLOTS','VICTORY_DUMP_TARGETS','VICTORY_MIMALLOC','VICTORY_AB','VICTORY_DSTORAGE_LOG','VICTORY_FAULT_FILTER','VICTORY_GUARD_PRIVATE','VICTORY_AB','VICTORY_WRITE_CENSUS','VICTORY_WIDE_WAKE','VICTORY_ASK_REUSE','VICTORY_ASK_REPEATS','VICTORY_ASK_RANGES','VICTORY_ASK_SPREAD','VICTORY_AHEAD_GAP_MB','VICTORY_CARD_DIRTY_SCAN','VICTORY_RIPE_BLOCKS','VICTORY_TEXTURE_CATCHUP','VICTORY_TEXTURE_STAGE_MS','VICTORY_SOFT_VIEWS','VICTORY_AMBIENT','VICTORY_CARD_ROOM_FOR_TARGETS_MB','VICTORY_WC_BAR','VICTORY_WINDOWS_BAR_PERCENT','VICTORY_AMBIENT_AIR','VICTORY_ASK_SPREAD','VICTORY_ASYNC_SUBMIT','VICTORY_BURY_LAG','VICTORY_CACHE_DIR','VICTORY_CARD_AWAKE','VICTORY_CARD_BUFFERS_MB','VICTORY_CARD_BUFFERS_MIN_KB','VICTORY_CARD_BUFFERS_MIN_MB','VICTORY_CARD_REHASH_RUNS','VICTORY_CARD_ROOM_FOR_BUFFERS','VICTORY_CARD_STEPS','VICTORY_COPY_BESIDE','VICTORY_D3D12_DRED','VICTORY_DATA_DIR','VICTORY_ENSURE_ONCE','VICTORY_FILL_TITLE','VICTORY_FRAME_INTERVAL_MS','VICTORY_GAME_DIR','VICTORY_INDIRECT_BATCH','VICTORY_INDIRECT_WINDOW','VICTORY_INPLACE','VICTORY_INPLACE_BIG','VICTORY_INPLACE_UAV','VICTORY_JOIN_COPIES','VICTORY_JOIN_PARTS','VICTORY_KEYS','VICTORY_LEVELS_ON_DEMAND','VICTORY_LIBRARY_LOCK','VICTORY_LIBRARY_TRIM','VICTORY_MADE_LOCKS','VICTORY_MAP_THREADS','VICTORY_MIRROR_FAST','VICTORY_NEUTRAL_EYES','VICTORY_OUTPUT','VICTORY_PIPELINE_SLOW','VICTORY_PIPELINE_WAIT_CAP_MS','VICTORY_PIPELINE_WAIT_MS','VICTORY_POOL_SECTIONS','VICTORY_POOL_SMALL','VICTORY_PORT_BUFFERS','VICTORY_PORT_CBV','VICTORY_PORT_CONSTANTS','VICTORY_PORT_CONSTANTS_ORDER','VICTORY_PORT_CONSTANTS_ORDER_ALONE','VICTORY_PORT_DESCRIPTORS','VICTORY_PORT_GUARD','VICTORY_PORT_JOURNAL','VICTORY_QUEUE2','VICTORY_REFRESH_ONCE','VICTORY_RELAY','VICTORY_RELAY_COPY','VICTORY_RESIDENCY','VICTORY_SHOW_AFTER','VICTORY_ALLOCATOR_TRIM','VICTORY_ALLOCATOR_TRIM_S','VICTORY_LIST_POOL_IDLE_S','VICTORY_SPARE_SCALE','VICTORY_SPARE_BLOCKS','VICTORY_MEMCOUNT','VICTORY_WINDOWS_BAR_MB','VICTORY_CARD_WINDOWS_MB','VICTORY_WINDOWS_OWN','VICTORY_POOL_SMALL','VICTORY_POOL_SMALL_APART','VICTORY_POOL_SMALL_AHEAD','VICTORY_SHOW_NEW_LATER','VICTORY_SYNC_IN_PLACE','VICTORY_SKIP_FAULTING','VICTORY_SLEEP_WAKE','VICTORY_SLEEP_ZERO','VICTORY_SLOT67_HR','VICTORY_SPARE_MB','VICTORY_SUBMIT_FRAMES','VICTORY_TEXTURE_ASIDE','VICTORY_TEXTURE_NO_WAIT','VICTORY_TEXTURE_ROOM_PERCENT','VICTORY_THIN','VICTORY_THIN_THREADS','VICTORY_TITLE_PRIORITIES','VICTORY_UNDER_FUSED','VICTORY_UPLOAD_AHEAD','VICTORY_UPSCALER','VICTORY_WC_NO_BACK','VICTORY_WIDE_BACK','VICTORY_WIDE_SPIN')
foreach ($k in $Keys) { Remove-Item -Path ("Env:\" + $k) -ErrorAction SilentlyContinue }
$E = @{
  VICTORY_GAME_DIR='@GAME@';
  VICTORY_CACHE_DIR='@WORK@\victory-cache-rdna3-tester';
  VICTORY_DATA_DIR='@WORK@\victory-data';
  VICTORY_0218_PSO='0';
  VICTORY_AMBIENT_AIR='1.5';
  VICTORY_AMBIENT='0.8';
  VICTORY_BVH_BUILDER='0';
  VICTORY_CARD_AWAKE='1';
  VICTORY_CARD_BUFFERS_MIN_KB='64';
  VICTORY_CARD_REHASH_RUNS='1';
  VICTORY_CARD_STEPS='2';
  VICTORY_COMMIT_GATE='0';
  VICTORY_DSTORAGE_PRIORITY='1';
  VICTORY_EARLY_DRAIN_MS='2000';
  VICTORY_FRAME_CSV='1';
  VICTORY_FRAME_CSV_PATH='@WORK@\victory-cache\logs\run327c.frames.csv';
  VICTORY_FRAME_INTERVAL_MS='16.667';
  VICTORY_GPU_BCPACK='0';
  VICTORY_INDIRECT_BATCH='2';
  VICTORY_INDIRECT_CARD_BUDGET='0';
  VICTORY_INDIRECT_WINDOW='1';
  VICTORY_INPLACE='2';
  VICTORY_JOIN_COPIES='1';
  VICTORY_LOG='warn,victory_gpu::pipeline=info,victory_gpu::frame=info,victory_gpu::capture=info';
  VICTORY_MAP_THREADS='1';
  VICTORY_MEM_HEARTBEAT_SEC='30';
  VICTORY_OUTPUT='1920x1080';
  VICTORY_PIPELINE_BOOK='1';
  VICTORY_POOL_SECTIONS='1';
  VICTORY_PRELUDE_UPLOAD='1';
  VICTORY_RELAY='0';
  VICTORY_RELAY_COPY='0';
  VICTORY_RESIDENT_LEAN='1';
  VICTORY_SHOW_AFTER='1';
  VICTORY_SNAPSHOT_POOL_MB='1024';
  VICTORY_TEXTURE_NO_WAIT='1';
  VICTORY_THIN_THREADS='4';
  VICTORY_THIN='1';
  VICTORY_UPLOAD_AHEAD='1';
  VICTORY_WIDE_BACK='1';
  VICTORY_WIDE_SPIN='0';
  VICTORY_WINDOW_RUNS='1';
  VICTORY_CAPTURE='@WORK@\victory-cache\logs\run327c_capture';
  VICTORY_LIST_SLOTS='94d281151ca58b4f,a0f0a3c97bd2074d,b15ba4896d650511';
  VICTORY_DUMP_TARGETS='1';
  VICTORY_KEYS='10:Enter,20:Enter,30:Enter,45:Enter,60:Enter,90:Enter,120:Enter,150:Enter,180:Enter,210:Enter,240:Enter,270:Enter,300:Enter,360:Enter,420:Enter,480:Enter,540:Enter,600:Enter,660:Enter,720:Enter'
}
foreach ($k in $E.Keys) { [System.Environment]::SetEnvironmentVariable($k, $E[$k], 'Process') }
Start-Process powershell -ArgumentList '-NoProfile -ExecutionPolicy Bypass -File "@WORK@\victory-cache\scripts\usageloop.ps1" -Run "run327c" -Every 10' -WindowStyle Hidden
Start-Process py -ArgumentList '"@WORK@\victory-cache\scripts\threadmon.py" run327c --every 1' -WindowStyle Hidden
Add-Content (Join-Path $Cache 'setup-log.txt') ("[{0}] RUN #327c start (rdna3-tester diag TRACE)" -f (Get-Date -Format 'HH:mm:ss'))
$p = Start-Process -FilePath (Join-Path $Repo 'target-diag\release\victory.exe') -ArgumentList ('run "' + $Game + '" --execute') -WorkingDirectory $Repo -RedirectStandardOutput (Join-Path $LogDir 'run327c.out') -RedirectStandardError (Join-Path $LogDir 'run327c.err') -PassThru
Add-Content (Join-Path $Cache 'setup-log.txt') ("RUN#327c pid={0}" -f $p.Id)
$t0 = Get-Date; $prevDraws = -1; $prevFps = -1.0; $stable = 0; $lastBand = ''; $prisonSamples = 0
$errf = Join-Path $LogDir 'run327c.err'
while (-not $p.HasExited) {
  Start-Sleep -Seconds 60
  $el = ((Get-Date) - $t0).TotalSeconds
  $txt = ''; try { $txt = Get-Content $errf -Tail 60 -ErrorAction Stop | Out-String } catch {}
  $ds = [regex]::Matches($txt, '(\d+) draws/frame') | ForEach-Object { [int]$_.Groups[1].Value }
  $mx = 0; if ($ds.Count -gt 0) { $mx = ($ds | Measure-Object -Maximum).Maximum }
  $fs = [regex]::Matches($txt, '(\d+\.\d+ fps)') | ForEach-Object { $_.Groups[1].Value } | Select-Object -Last 1
  if (-not $fs) { $fs = '?' }
  $prep = [regex]::Matches($txt, '(\d+\.\d+ prepar\w*)') | ForEach-Object { $_.Groups[1].Value } | Select-Object -Last 1
  if (-not $prep) { $prep = '?' }
  if ($mx -lt 20) { $b = 'boot/menu' } elseif ($mx -lt 4000) { $b = 'transit' } elseif ($mx -le 7500) { $b = 'prison' } else { $b = 'deep' }
  if ($b -eq 'prison') { $prisonSamples += 1 }
  
  if ($b -ne $lastBand) { Add-Content (Join-Path $Cache 'setup-log.txt') ("[{0}] RUN#327c SCENE {1} ({2} draws, {3}, prep {4})" -f (Get-Date -Format 'HH:mm:ss'), $b, $mx, $fs, $prep); $lastBand = $b }
  $fpsv = -1.0; if ($fs -match '([\d.]+) fps') { $fpsv = [double]$Matches[1] }
  if (($b -eq 'prison' -or $b -eq 'deep') -and $prevDraws -gt 0) {
    $drift = [math]::Abs($mx - $prevDraws) / [math]::Max($prevDraws, 1)
    $fdrift = if ($prevFps -gt 0) { [math]::Abs($fpsv - $prevFps) / $prevFps } else { 1 }
    if ($drift -lt 0.03 -and $fdrift -lt 0.15) { $stable += 1 } else { $stable = 0 }
    
  } else { $stable = 0 }
  $prevDraws = $mx; $prevFps = $fpsv
  if ($txt -match 'device removed') { $why = 'device-removed'; break }
  if ($el -ge 2400) { $why = 'cap'; break }
}
if (-not $p.HasExited) { try { Stop-Process -Id $p.Id -Force } catch {} }
Start-Sleep -Seconds 5
Add-Content (Join-Path $Cache 'setup-log.txt') ("RUN#327c end why={0}" -f $why)





