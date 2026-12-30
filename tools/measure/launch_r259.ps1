# R259: R258 rerun with setup-log unlocked: R256 env exact + prof259 xperf in prison. Was: R257 rerun (capture did not fire in R257): R256 env exact + prof259 xperf in prison. Was R259(=R257): R256 env exact + prof259 xperf in PRISON (prof_when_prison.ps1, 20 s after 45 s settle): fresh submit-lane profile on the current binary to design the lane split (prof241 was an older env). Was R256: R255 env exact + BC7 BCPACK FIX (guest bcpack.rs: pixel-0 index word read, 73% of BC7 blocks were wrong; SWAR decoder 2.5x BC7). Binary 12/01 03:07. Judge: texture flicker (user), BC7 MB/s in ds259.tsv (R255 ~10 MB/s), transit fps. Was R255: R254 env (R252 env, filter v3 verify) WITHOUT xperf + VICTORY_DSTORAGE_LOG=logs\ds259.tsv (per-request R/S/P lines). Goal: does DirectStorage completion latency (in-order status entries; title polls entry 0 in a SleepEx loop = tid 37368 in tprof254, presenter waits on it) separate fast vs slow transit? Repeat until one fast + one slow.
$Repo = '@WORK@\victory-fork-privado-AMD-BR-main'
$Cache = '@WORK@\victory-cache'
$LogDir = Join-Path $Cache 'logs'
$Game = '@GAME@\game_scarlett_master.exe'
$Keys = @('VICTORY_DSTORAGE_LOG','VICTORY_FAULT_FILTER','VICTORY_GUARD_PRIVATE','VICTORY_AB','VICTORY_WRITE_CENSUS','VICTORY_WIDE_WAKE','VICTORY_ASK_REUSE','VICTORY_ASK_REPEATS','VICTORY_ASK_RANGES','VICTORY_ASK_SPREAD','VICTORY_AHEAD_GAP_MB','VICTORY_CARD_DIRTY_SCAN','VICTORY_RIPE_BLOCKS','VICTORY_TEXTURE_CATCHUP','VICTORY_TEXTURE_STAGE_MS','VICTORY_SOFT_VIEWS','VICTORY_AMBIENT','VICTORY_CARD_ROOM_FOR_TARGETS_MB','VICTORY_WC_BAR','VICTORY_WINDOWS_BAR_PERCENT','VICTORY_AMBIENT_AIR','VICTORY_ASK_SPREAD','VICTORY_ASYNC_SUBMIT','VICTORY_BURY_LAG','VICTORY_CACHE_DIR','VICTORY_CARD_AWAKE','VICTORY_CARD_BUFFERS_MB','VICTORY_CARD_BUFFERS_MIN_KB','VICTORY_CARD_BUFFERS_MIN_MB','VICTORY_CARD_REHASH_RUNS','VICTORY_CARD_ROOM_FOR_BUFFERS','VICTORY_CARD_STEPS','VICTORY_COPY_BESIDE','VICTORY_D3D12_DRED','VICTORY_DATA_DIR','VICTORY_ENSURE_ONCE','VICTORY_FILL_TITLE','VICTORY_FRAME_INTERVAL_MS','VICTORY_GAME_DIR','VICTORY_INDIRECT_BATCH','VICTORY_INDIRECT_WINDOW','VICTORY_INPLACE','VICTORY_INPLACE_BIG','VICTORY_INPLACE_UAV','VICTORY_JOIN_COPIES','VICTORY_JOIN_PARTS','VICTORY_KEYS','VICTORY_LEVELS_ON_DEMAND','VICTORY_LIBRARY_LOCK','VICTORY_LIBRARY_TRIM','VICTORY_MADE_LOCKS','VICTORY_MAP_THREADS','VICTORY_MIRROR_FAST','VICTORY_NEUTRAL_EYES','VICTORY_OUTPUT','VICTORY_PIPELINE_SLOW','VICTORY_PIPELINE_WAIT_CAP_MS','VICTORY_PIPELINE_WAIT_MS','VICTORY_POOL_SECTIONS','VICTORY_POOL_SMALL','VICTORY_PORT_BUFFERS','VICTORY_PORT_CBV','VICTORY_PORT_CONSTANTS','VICTORY_PORT_CONSTANTS_ORDER','VICTORY_PORT_CONSTANTS_ORDER_ALONE','VICTORY_PORT_DESCRIPTORS','VICTORY_PORT_GUARD','VICTORY_PORT_JOURNAL','VICTORY_QUEUE2','VICTORY_REFRESH_ONCE','VICTORY_RELAY','VICTORY_RELAY_COPY','VICTORY_RESIDENCY','VICTORY_SHOW_AFTER','VICTORY_ALLOCATOR_TRIM','VICTORY_ALLOCATOR_TRIM_S','VICTORY_LIST_POOL_IDLE_S','VICTORY_SPARE_SCALE','VICTORY_SPARE_BLOCKS','VICTORY_MEMCOUNT','VICTORY_WINDOWS_BAR_MB','VICTORY_CARD_WINDOWS_MB','VICTORY_WINDOWS_OWN','VICTORY_POOL_SMALL','VICTORY_POOL_SMALL_APART','VICTORY_POOL_SMALL_AHEAD','VICTORY_SHOW_NEW_LATER','VICTORY_SYNC_IN_PLACE','VICTORY_SKIP_FAULTING','VICTORY_SLEEP_WAKE','VICTORY_SLEEP_ZERO','VICTORY_SLOT67_HR','VICTORY_SPARE_MB','VICTORY_SUBMIT_FRAMES','VICTORY_TEXTURE_ASIDE','VICTORY_TEXTURE_NO_WAIT','VICTORY_TEXTURE_ROOM_PERCENT','VICTORY_THIN','VICTORY_THIN_THREADS','VICTORY_TITLE_PRIORITIES','VICTORY_UNDER_FUSED','VICTORY_UPLOAD_AHEAD','VICTORY_UPSCALER','VICTORY_WC_NO_BACK','VICTORY_WIDE_BACK','VICTORY_WIDE_SPIN')
foreach ($k in $Keys) { Remove-Item -Path ("Env:\" + $k) -ErrorAction SilentlyContinue }
$E = @{
  VICTORY_GAME_DIR='@GAME@'; VICTORY_CACHE_DIR=$Cache; VICTORY_DATA_DIR='@WORK@\victory-data';
  VICTORY_TEXTURE_NO_WAIT='1'; VICTORY_ASK_REPEATS='1'; VICTORY_WRITE_CENSUS='1'; VICTORY_FAULT_FILTER='1'; VICTORY_DSTORAGE_LOG='@WORK@\victory-cache\logs\ds259.tsv'; VICTORY_WIDE_WAKE='0'; VICTORY_RELAY='1'; VICTORY_WIDE_BACK='1'; VICTORY_CARD_REHASH_RUNS='1';
  VICTORY_JOIN_COPIES='1'; VICTORY_INDIRECT_WINDOW='1'; VICTORY_CARD_STEPS='2'; VICTORY_INDIRECT_BATCH='2';
  VICTORY_MAP_THREADS='1'; VICTORY_TITLE_PRIORITIES='0'; VICTORY_CARD_AWAKE='1'; VICTORY_SHOW_AFTER='1';
  VICTORY_AMBIENT='0.8'; VICTORY_PIPELINE_SLOW='0'; VICTORY_PIPELINE_WAIT_MS='2000';
  VICTORY_PORT_CONSTANTS='1'; VICTORY_PORT_CONSTANTS_ORDER='1'; VICTORY_PORT_CONSTANTS_ORDER_ALONE='0';
  VICTORY_PORT_DESCRIPTORS='1'; VICTORY_PORT_CBV='0'; VICTORY_PORT_GUARD='1'; VICTORY_PORT_JOURNAL='1';
  VICTORY_INPLACE='2'; VICTORY_TEXTURE_ROOM_PERCENT='90'; VICTORY_CARD_ROOM_FOR_TARGETS_MB='1024'; VICTORY_SKIP_FAULTING='1'; VICTORY_JOIN_PARTS='8';
  VICTORY_UPLOAD_AHEAD='1'; VICTORY_THIN='1'; VICTORY_WC_NO_BACK='1'; VICTORY_RELAY_COPY='1'; VICTORY_TEXTURE_ASIDE='1'; VICTORY_MIRROR_FAST='1'; VICTORY_MADE_LOCKS='1'; VICTORY_WINDOWS_BAR_MB='4096'; VICTORY_POOL_SMALL='1'; VICTORY_TEXTURE_CATCHUP='0'; VICTORY_TEXTURE_STAGE_MS='16'; VICTORY_WINDOWS_BAR_PERCENT='90'; VICTORY_WC_BAR='1'; VICTORY_BURY_LAG='4'; VICTORY_NEUTRAL_EYES='1';
  VICTORY_POOL_SECTIONS='1'; VICTORY_CARD_BUFFERS_MIN_KB='64'; VICTORY_AMBIENT_AIR='1.5';
  VICTORY_OUTPUT='1280x720'; VICTORY_UPSCALER='6'; VICTORY_FRAME_INTERVAL_MS='16.667'; VICTORY_KEYS='10:Enter,20:Enter,30:Enter,45:Enter,60:Enter,90:Enter,120:Enter,150:Enter,180:Enter,210:Enter,240:Enter,270:Enter,300:Enter,360:Enter,420:Enter,480:Enter,540:Enter,600:Enter,660:Enter,720:Enter,780:Enter,840:Enter,900:Enter,960:Enter,1020:Enter,1080:Enter,1140:Enter,1200:Enter,1260:Enter'
}
foreach ($k in $E.Keys) { [System.Environment]::SetEnvironmentVariable($k, $E[$k], 'Process') }
Start-Process powershell -ArgumentList '-NoProfile -ExecutionPolicy Bypass -File "@WORK@\victory-cache\scripts\usageloop.ps1" -Run "run259" -Every 10' -WindowStyle Hidden
Start-Process py -ArgumentList '"@WORK@\victory-cache\scripts\threadmon.py" run259 --every 1' -WindowStyle Hidden
Add-Content (Join-Path $Cache 'setup-log.txt') ("[{0}] RUN #259 start (fault filter v3 verify + transit trace)" -f (Get-Date -Format 'HH:mm:ss'))
$p = Start-Process -FilePath (Join-Path $Repo 'target\release\victory.exe') -ArgumentList ('run "' + $Game + '" --console series-s --execute') -WorkingDirectory $Repo -RedirectStandardOutput (Join-Path $LogDir 'run259.out') -RedirectStandardError (Join-Path $LogDir 'run259.err') -PassThru
Add-Content (Join-Path $Cache 'setup-log.txt') ("RUN#259 pid={0}" -f $p.Id)
$t0 = Get-Date; $prevDraws = -1; $prevFps = -1.0; $stable = 0; $lastBand = ''; $prisonSamples = 0
$errf = Join-Path $LogDir 'run259.err'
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
  if ($prisonSamples -ge 8) { $why = 'cap-prison-time'; break }
  if ($b -ne $lastBand) { Add-Content (Join-Path $Cache 'setup-log.txt') ("[{0}] RUN#259 SCENE {1} ({2} draws, {3}, prep {4})" -f (Get-Date -Format 'HH:mm:ss'), $b, $mx, $fs, $prep); $lastBand = $b }
  $fpsv = -1.0; if ($fs -match '([\d.]+) fps') { $fpsv = [double]$Matches[1] }
  if (($b -eq 'prison' -or $b -eq 'deep') -and $prevDraws -gt 0) {
    $drift = [math]::Abs($mx - $prevDraws) / [math]::Max($prevDraws, 1)
    $fdrift = if ($prevFps -gt 0) { [math]::Abs($fpsv - $prevFps) / $prevFps } else { 1 }
    if ($drift -lt 0.03 -and $fdrift -lt 0.15) { $stable += 1 } else { $stable = 0 }
    if ($stable -ge 2) { $why = 'killed-static-scene'; break }
  } else { $stable = 0 }
  $prevDraws = $mx; $prevFps = $fpsv
  if ($txt -match 'device removed') { $why = 'device-removed'; break }
  if ($el -ge 330) { $why = 'cap'; break }
}
if (-not $p.HasExited) { try { Stop-Process -Id $p.Id -Force } catch {} }
Start-Sleep -Seconds 5
Add-Content (Join-Path $Cache 'setup-log.txt') ("RUN#259 end why={0}" -f $why)





