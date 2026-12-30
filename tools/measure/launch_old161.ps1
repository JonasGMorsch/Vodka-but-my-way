# old161: user visual check (vest INMATE + phone screen) on the 11/29 R161 ReBAR build, its own pack env/cache.
# R161 "18.8 fps, low VRAM" config, standalone for QA. Edit the 4 paths below, then run:
#   powershell -NoProfile -ExecutionPolicy Bypass -File play_r161.ps1
# VICTORY_KEYS presses Enter through the start menus on a timer: disconnect any REAL gamepad (it disables the scripted keys).
$Pack = '@WORK@\to-team\r161-vram-20261129'; $Exe = Join-Path $Pack 'bin\victory.exe'
$GameDir = '@GAME@'          # folder with game_scarlett_master.exe (use a LOCAL copy)
$DataDir = '@WORK@\victory-data'                          # shared VIctory data dir
$Cache   = Join-Path $Pack 'cache'                  # shader/pipeline cache (first run is slower)
New-Item -ItemType Directory -Force $Cache | Out-Null
Get-ChildItem Env: | Where-Object Name -like 'VICTORY_*' | ForEach-Object { Remove-Item ("Env:\" + $_.Name) }
$E = @{
  VICTORY_GAME_DIR=$GameDir; VICTORY_CACHE_DIR=$Cache; VICTORY_DATA_DIR=$DataDir;
  VICTORY_TEXTURE_NO_WAIT='1'; VICTORY_RELAY='1'; VICTORY_WIDE_BACK='1'; VICTORY_CARD_REHASH_RUNS='1';
  VICTORY_JOIN_COPIES='1'; VICTORY_INDIRECT_WINDOW='1'; VICTORY_CARD_STEPS='2'; VICTORY_INDIRECT_BATCH='2';
  VICTORY_MAP_THREADS='1'; VICTORY_TITLE_PRIORITIES='0'; VICTORY_CARD_AWAKE='1'; VICTORY_SHOW_AFTER='1';
  VICTORY_AMBIENT='0.8'; VICTORY_PIPELINE_SLOW='0'; VICTORY_LIBRARY_LOCK='1'; VICTORY_PIPELINE_WAIT_MS='2000';
  VICTORY_PORT_CONSTANTS='1'; VICTORY_PORT_CONSTANTS_ORDER='1'; VICTORY_PORT_CONSTANTS_ORDER_ALONE='0';
  VICTORY_PORT_DESCRIPTORS='1'; VICTORY_PORT_CBV='0'; VICTORY_PORT_GUARD='1'; VICTORY_PORT_JOURNAL='1';
  VICTORY_INPLACE='2'; VICTORY_TEXTURE_ROOM_PERCENT='95'; VICTORY_SKIP_FAULTING='1'; VICTORY_JOIN_PARTS='8';
  VICTORY_UPLOAD_AHEAD='1'; VICTORY_THIN='1'; VICTORY_WC_NO_BACK='1'; VICTORY_RELAY_COPY='1'; VICTORY_TEXTURE_ASIDE='1'; VICTORY_MIRROR_FAST='1'; VICTORY_MADE_LOCKS='1'; VICTORY_WINDOWS_BAR_MB='6144'; VICTORY_POOL_SMALL='1'; VICTORY_BURY_LAG='4'; VICTORY_NEUTRAL_EYES='1';
  VICTORY_POOL_SECTIONS='1'; VICTORY_CARD_BUFFERS_MIN_KB='64'; VICTORY_AMBIENT_AIR='1.5';
  VICTORY_OUTPUT='1280x720'; VICTORY_UPSCALER='6'; VICTORY_FRAME_INTERVAL_MS='16.667'; VICTORY_KEYS='10:Enter,20:Enter,30:Enter,45:Enter,60:Enter,90:Enter,120:Enter,150:Enter,180:Enter,210:Enter,240:Enter,270:Enter,300:Enter,360:Enter,420:Enter,480:Enter,540:Enter,600:Enter,660:Enter,720:Enter,780:Enter,840:Enter,900:Enter,960:Enter,1020:Enter,1080:Enter,1140:Enter,1200:Enter,1260:Enter'
}
foreach ($k in $E.Keys) { [System.Environment]::SetEnvironmentVariable($k, $E[$k], 'Process') }
Set-Location $Pack
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
& $Exe run (Join-Path $GameDir 'game_scarlett_master.exe') --console series-s --execute 2> "@WORK@\victory-cache\logs\old161.err" > "@WORK@\victory-cache\logs\old161.out"
