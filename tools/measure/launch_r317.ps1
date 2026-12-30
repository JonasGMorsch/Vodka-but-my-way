# R317: R316 (guard+prelude) + guest group B (switches guest sets that our code has): TEXTURE_NO_WAIT=0 RELAY=0 FETCH_CHECK=1 STORE_BESIDE=1 RT_RESOLVE=1 DYNAMIC_SLOTS=524288 PIPELINE_WAIT_MS=10000 CARD_BUFFERS_MB=1536 INDIRECT_BATCH=4 CARD_AWAKE=0 ACTIVATE_RAYS=1
$Repo = '@WORK@\victory-fork-privado-AMD-BR-main'
$Cache = '@WORK@\victory-cache'
$LogDir = Join-Path $Cache 'logs'
$Game = '@GAME@\game_scarlett_master.exe'
Get-ChildItem Env: | Where-Object { $_.Name -like 'VICTORY_*' } | ForEach-Object { Remove-Item -Path ('Env:' + $_.Name) -ErrorAction SilentlyContinue }
$E = @{
  VICTORY_GAME_DIR='@GAME@'; VICTORY_CACHE_DIR=$Cache; VICTORY_DATA_DIR='@WORK@\victory-data';
  VICTORY_TEXTURE_NO_WAIT='0'; VICTORY_PRELUDE_UPLOAD='1'; VICTORY_ACTIVATE_RAYS='1'; VICTORY_CARD_BUFFERS_MB='1536'; VICTORY_DYNAMIC_SLOTS='524288'; VICTORY_RT_RESOLVE='1'; VICTORY_STORE_BESIDE='1'; VICTORY_FETCH_CHECK='1'; VICTORY_ASK_REPEATS='1'; VICTORY_FAULT_FILTER='2'; VICTORY_MIMALLOC='1'; VICTORY_DROP_CENSUS='1'; VICTORY_TITLE_SUBMIT_MERGE='1'; VICTORY_RELAY='0'; VICTORY_CARD_REHASH_RUNS='1';
  VICTORY_JOIN_COPIES='1'; VICTORY_INDIRECT_WINDOW='1'; VICTORY_CARD_STEPS='2'; VICTORY_INDIRECT_BATCH='4';
  VICTORY_MAP_THREADS='1'; VICTORY_TITLE_PRIORITIES='0'; VICTORY_CARD_AWAKE='0'; VICTORY_SHOW_AFTER='1';
  VICTORY_AMBIENT='0.8'; VICTORY_PIPELINE_SLOW='0'; VICTORY_PIPELINE_WAIT_MS='10000';
  VICTORY_PORT_CONSTANTS='1'; 
  VICTORY_PORT_DESCRIPTORS='1'; VICTORY_PORT_GUARD='1'; VICTORY_PORT_JOURNAL='1';
  VICTORY_INPLACE='2'; VICTORY_CARD_ROOM_FOR_TARGETS_MB='1024'; VICTORY_JOIN_PARTS='8';
  VICTORY_UPLOAD_AHEAD='1'; VICTORY_THIN='1'; VICTORY_WC_NO_BACK='1'; VICTORY_RELAY_COPY='1'; VICTORY_TEXTURE_ASIDE='1'; VICTORY_MIRROR_FAST='1'; VICTORY_MADE_LOCKS='1'; VICTORY_WINDOWS_BAR_MB='4096'; VICTORY_POOL_SMALL='1'; VICTORY_TEXTURE_CATCHUP='0'; VICTORY_TEXTURE_STAGE_MS='16'; VICTORY_WINDOWS_BAR_PERCENT='90'; VICTORY_WC_BAR='1'; VICTORY_BURY_LAG='4'; VICTORY_NEUTRAL_EYES='1';
  VICTORY_POOL_SECTIONS='1'; VICTORY_CARD_BUFFERS_MIN_KB='64'; VICTORY_AMBIENT_AIR='1.5';
  VICTORY_OUTPUT='1280x720'; VICTORY_UPSCALER='6'; VICTORY_FRAME_INTERVAL_MS='16.667'; VICTORY_KEYS='10:Enter,20:Enter,30:Enter,45:Enter,60:Enter,90:Enter,120:Enter,150:Enter,180:Enter,210:Enter,240:Enter,270:Enter,300:Enter,360:Enter,420:Enter,480:Enter,540:Enter,600:Enter,660:Enter,720:Enter,780:Enter,840:Enter,900:Enter,960:Enter,1020:Enter,1080:Enter,1140:Enter,1200:Enter,1260:Enter'
}
foreach ($k in $E.Keys) { [System.Environment]::SetEnvironmentVariable($k, $E[$k], 'Process') }
Start-Process powershell -ArgumentList '-NoProfile -ExecutionPolicy Bypass -File "@WORK@\victory-cache\scripts\usageloop.ps1" -Run "run317" -Every 10' -WindowStyle Hidden
Start-Process powershell -ArgumentList '-NoProfile -ExecutionPolicy Bypass -File "@WORK@\victory-cache\scripts\shots.ps1" -Run "run317" -Every 10 -Max 60' -WindowStyle Hidden
Start-Process py -ArgumentList '"@WORK@\victory-cache\scripts\threadmon.py" run317 --every 1' -WindowStyle Hidden
Add-Content (Join-Path $Cache 'setup-log.txt') ("[{0}] RUN #317 start (DROP CENSUS)" -f (Get-Date -Format 'HH:mm:ss'))
$p = Start-Process -FilePath (Join-Path $Repo 'target\release\victory.exe') -ArgumentList ('run "' + $Game + '" --console series-s --execute') -WorkingDirectory $Repo -RedirectStandardOutput (Join-Path $LogDir 'run317.out') -RedirectStandardError (Join-Path $LogDir 'run317.err') -PassThru
Add-Content (Join-Path $Cache 'setup-log.txt') ("RUN#317 pid={0}" -f $p.Id)
$t0 = Get-Date; $prevDraws = -1; $prevFps = -1.0; $stable = 0; $lastBand = ''; $prisonSamples = 0; $transitSamples = 0; $menuSamples = 0
$errf = Join-Path $LogDir 'run317.err'
while (-not $p.HasExited) {
  Start-Sleep -Seconds 60
  $el = ((Get-Date) - $t0).TotalSeconds
  $txt = ''; try { $txt = Get-Content $errf -Tail 800 -ErrorAction Stop | Out-String } catch {}
  $ds = [regex]::Matches($txt, '(\d+) draws/frame') | ForEach-Object { [int]$_.Groups[1].Value }
  $mx = 0; if ($ds.Count -gt 0) { $mx = ($ds | Measure-Object -Maximum).Maximum }
  $fs = [regex]::Matches($txt, '(\d+\.\d+ fps)') | ForEach-Object { $_.Groups[1].Value } | Select-Object -Last 1
  if (-not $fs) { $fs = '?' }
  $prep = [regex]::Matches($txt, '(\d+\.\d+ prepar\w*)') | ForEach-Object { $_.Groups[1].Value } | Select-Object -Last 1
  if (-not $prep) { $prep = '?' }
  if ($mx -lt 20) { $b = 'boot/menu' } elseif ($mx -lt 4000) { $b = 'transit' } elseif ($mx -le 7500) { $b = 'prison' } else { $b = 'deep' }
  if ($b -eq 'prison') { $prisonSamples += 1 }
  # Watchdog (12/02, R290 hung loading): never reached the world / stuck in transit -> end the run as failed.
  if ($b -eq 'boot/menu') { $menuSamples += 1 } else { $menuSamples = 0 }
  if ($menuSamples -ge 3) { $why = 'stuck-loading'; Add-Content (Join-Path $Cache 'setup-log.txt') ('[{0}] RUN FAILED: 3 min in boot/menu/loading' -f (Get-Date -Format 'HH:mm:ss')); break }
  if ($b -eq 'transit') { $transitSamples += 1 } else { $transitSamples = 0 }
  if ($transitSamples -ge 10) { $why = 'stuck-transit'; Add-Content (Join-Path $Cache 'setup-log.txt') ('[{0}] RUN FAILED: 10 min in transit' -f (Get-Date -Format 'HH:mm:ss')); break }
  if ($prisonSamples -ge 8) { $why = 'cap-prison-time'; break }
  if ($b -ne $lastBand) { Add-Content (Join-Path $Cache 'setup-log.txt') ("[{0}] RUN#317 SCENE {1} ({2} draws, {3}, prep {4})" -f (Get-Date -Format 'HH:mm:ss'), $b, $mx, $fs, $prep); $lastBand = $b }
  $fpsv = -1.0; if ($fs -match '([\d.]+) fps') { $fpsv = [double]$Matches[1] }
  if (($b -eq 'prison' -or $b -eq 'deep') -and $prevDraws -gt 0) {
    $drift = [math]::Abs($mx - $prevDraws) / [math]::Max($prevDraws, 1)
    $fdrift = if ($prevFps -gt 0) { [math]::Abs($fpsv - $prevFps) / $prevFps } else { 1 }
    if ($drift -lt 0.03 -and $fdrift -lt 0.15) { $stable += 1 } else { $stable = 0 }
    if ($stable -ge 4) { $why = 'killed-static-scene'; break }
  } else { $stable = 0 }
  $prevDraws = $mx; $prevFps = $fpsv
  if ($txt -match 'device removed') { $why = 'device-removed'; break }
  if ($el -ge 330) { $why = 'cap'; break }
}
if (-not $p.HasExited) { try { Stop-Process -Id $p.Id -Force } catch {} }
Start-Sleep -Seconds 5
Add-Content (Join-Path $Cache 'setup-log.txt') ("RUN#317 end why={0}" -f $why)





