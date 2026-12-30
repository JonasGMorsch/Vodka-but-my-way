# R100: R48 env + INDIRECT_BATCH=2 (BATCH=2 median 2/3).
$Repo = '@WORK@\victory-fork-privado-AMD-BR-main'
$Cache = '@WORK@\victory-cache'
$LogDir = Join-Path $Cache 'logs'
$Game = '@GAME@\game_scarlett_master.exe'
$Keys = @('VICTORY_GAME_DIR','VICTORY_CACHE_DIR','VICTORY_DATA_DIR','VICTORY_HOST_PRESSURE','VICTORY_LEVELS_ON_DEMAND','VICTORY_THIN','VICTORY_THIN_THREADS','VICTORY_JOIN_PARTS','VICTORY_JOIN_COPIES','VICTORY_UPLOAD_AHEAD','VICTORY_RELAY','VICTORY_RELAY_COPY','VICTORY_CARD_STEPS','VICTORY_TEXTURE_NO_WAIT','VICTORY_PORT_GUARD','VICTORY_PORT_JOURNAL','VICTORY_PORT_CONSTANTS','VICTORY_INPLACE','VICTORY_INPLACE_BIG','VICTORY_INPLACE_UAV','VICTORY_ASK_SPREAD','VICTORY_INDIRECT_WINDOW','VICTORY_INDIRECT_BATCH','VICTORY_SLEEP_ZERO','VICTORY_SLEEP_WAKE','VICTORY_SLOT67_HR','VICTORY_WIDE_BACK','VICTORY_CARD_REHASH_RUNS','VICTORY_MAP_THREADS','VICTORY_NEUTRAL_EYES','VICTORY_UNDER_THREADS','VICTORY_VIEW_THREADS','VICTORY_WIDE_THREADS','VICTORY_LAND_THREADS','VICTORY_FRAME_INTERVAL_MS','VICTORY_POOL_SECTIONS','VICTORY_UPLOAD_POOL','VICTORY_SPARE_MB','VICTORY_SUBMIT_FRAMES','VICTORY_MADE_LOCKS','VICTORY_TEXTURE_ASIDE','VICTORY_WIDE_SPIN','VICTORY_ENSURE_ONCE','VICTORY_CARD_AWAKE','VICTORY_SHOW_AFTER','VICTORY_AMBIENT','VICTORY_D3D12_DRED','VICTORY_CARD_BUFFERS_MIN_MB','VICTORY_KEYS','VICTORY_UNDER_FUSED','VICTORY_MIRROR_FAST','VICTORY_FILL_TITLE','VICTORY_PIPELINE_WAIT_CAP_MS','VICTORY_LIBRARY_TRIM','VICTORY_REFRESH_ONCE')
foreach ($k in $Keys) { Remove-Item -Path ("Env:\" + $k) -ErrorAction SilentlyContinue }
$E = @{
  VICTORY_GAME_DIR='@GAME@'; VICTORY_CACHE_DIR=$Cache; VICTORY_DATA_DIR='@WORK@\victory-data'
  VICTORY_HOST_PRESSURE='1'; VICTORY_LEVELS_ON_DEMAND='0'
  VICTORY_THIN='0'; VICTORY_JOIN_PARTS='1'; VICTORY_JOIN_COPIES='0'
  VICTORY_RELAY='0'; VICTORY_CARD_STEPS='2'; VICTORY_NEUTRAL_EYES='1'; VICTORY_UNDER_THREADS='12'; VICTORY_VIEW_THREADS='12'; VICTORY_WIDE_THREADS='12'; VICTORY_LAND_THREADS='12'; VICTORY_FRAME_INTERVAL_MS='16.667'; VICTORY_POOL_SECTIONS='1'; VICTORY_UPLOAD_POOL='1'; VICTORY_SPARE_MB='1024'; VICTORY_SUBMIT_FRAMES='2'; VICTORY_MADE_LOCKS='1'; VICTORY_MIRROR_FAST='1'; VICTORY_TEXTURE_ASIDE='1'; VICTORY_WIDE_SPIN='100'; VICTORY_ENSURE_ONCE='1'; VICTORY_INDIRECT_BATCH='2'
  VICTORY_TEXTURE_NO_WAIT='1'; VICTORY_PORT_GUARD='1'; VICTORY_PORT_JOURNAL='1'; VICTORY_PORT_CONSTANTS='1'
  VICTORY_INPLACE='2'; VICTORY_INPLACE_BIG='1'; VICTORY_INPLACE_UAV='1'; VICTORY_ASK_SPREAD='1'; VICTORY_UPLOAD_AHEAD='1'; VICTORY_WIDE_BACK='1'
  VICTORY_CARD_REHASH_RUNS='1'; VICTORY_MAP_THREADS='1'; VICTORY_CARD_AWAKE='1'; VICTORY_SHOW_AFTER='1'
  VICTORY_AMBIENT='0.8'; VICTORY_D3D12_DRED='light'; VICTORY_CARD_BUFFERS_MIN_MB='1'
  VICTORY_SLEEP_ZERO='3'; VICTORY_SLEEP_WAKE='1'; VICTORY_SLOT67_HR='E_INVALIDARG'
  VICTORY_KEYS='10:Enter,20:Enter,30:Enter,45:Enter,60:Enter,90:Enter,120:Enter,150:Enter,180:Enter,210:Enter,240:Enter,270:Enter,300:Enter,360:Enter,420:Enter,480:Enter,540:Enter,600:Enter,660:Enter,720:Enter,780:Enter,840:Enter,900:Enter,960:Enter,1020:Enter,1080:Enter,1140:Enter,1200:Enter,1260:Enter'
}
foreach ($k in $E.Keys) { [System.Environment]::SetEnvironmentVariable($k, $E[$k], 'Process') }
Add-Content (Join-Path $Cache 'setup-log.txt') ("[{0}] RUN #100 start (caps12 retest)" -f (Get-Date -Format 'HH:mm:ss'))
$p = Start-Process -FilePath (Join-Path $Repo 'target\release\victory.exe') -ArgumentList ('run "' + $Game + '" --console series-s --execute') -WorkingDirectory $Repo -RedirectStandardOutput (Join-Path $LogDir 'run100.out') -RedirectStandardError (Join-Path $LogDir 'run100.err') -PassThru
Add-Content (Join-Path $Cache 'setup-log.txt') ("RUN#100 pid={0}" -f $p.Id)
$t0 = Get-Date; $prevDraws = -1; $prevFps = -1.0; $stable = 0; $lastBand = ''
$errf = Join-Path $LogDir 'run100.err'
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
  if ($b -ne $lastBand) { Add-Content (Join-Path $Cache 'setup-log.txt') ("[{0}] RUN#100 SCENE {1} ({2} draws, {3}, prep {4})" -f (Get-Date -Format 'HH:mm:ss'), $b, $mx, $fs, $prep); $lastBand = $b }
  $fpsv = -1.0; if ($fs -match '([\d.]+) fps') { $fpsv = [double]$Matches[1] }
  if (($b -eq 'prison' -or $b -eq 'deep') -and $prevDraws -gt 0) {
    $drift = [math]::Abs($mx - $prevDraws) / [math]::Max($prevDraws, 1)
    $fdrift = if ($prevFps -gt 0) { [math]::Abs($fpsv - $prevFps) / $prevFps } else { 1 }
    if ($drift -lt 0.03 -and $fdrift -lt 0.15) { $stable += 1 } else { $stable = 0 }
    if ($stable -ge 3) { $why = 'killed-static-scene'; break }
  } else { $stable = 0 }
  $prevDraws = $mx; $prevFps = $fpsv
  if ($txt -match 'device removed') { $why = 'device-removed'; break }
  if ($el -ge 1500) { $why = 'cap'; break }
}
if (-not $p.HasExited) { try { Stop-Process -Id $p.Id -Force } catch {} }
Start-Sleep -Seconds 5
Add-Content (Join-Path $Cache 'setup-log.txt') ("RUN#100 end why={0}" -f $why)
