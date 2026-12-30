"""launch_fox_own.ps1 = launch_fox.ps1 with foxhound's own play-foxhound.ps1 switch set (-SeriesS, -Dlss off, -Fps 60)
plus our paths + VICTORY_KEYS. Usage: launch_fox_own.ps1 -Run runNNN [-Cap 330]"""
import re
S = r'@WORK@\victory-cache\scripts'
s = open(S + r'\launch_fox.ps1', encoding='utf-8').read()
keys = re.search(r"VICTORY_KEYS='[^']*'", s).group(0)
start = s.index('$E = @{'); end = s.index('\n}\n', start) + 3
own = r"""$E = @{
  VICTORY_GAME_DIR='@GAME@'; VICTORY_CACHE_DIR='@WORK@\foxhound-cache'; VICTORY_DATA_DIR='@WORK@\foxhound-data';
  VICTORY_THIN='1'; VICTORY_JOIN_PARTS='8'; VICTORY_RELAY='1'; VICTORY_RELAY_COPY='1'; VICTORY_WIDE_BACK='1';
  VICTORY_CARD_REHASH_RUNS='1'; VICTORY_JOIN_COPIES='1'; VICTORY_CARD_STEPS='2'; VICTORY_CARD_AWAKE='1';
  VICTORY_CARD_BUFFERS_MIN_KB='64'; VICTORY_INDIRECT_WINDOW='1'; VICTORY_INDIRECT_BATCH='2';
  VICTORY_UPLOAD_AHEAD='1'; VICTORY_SHOW_AFTER='1'; VICTORY_MAP_THREADS='1';
  VICTORY_WC_NO_BACK='1'; VICTORY_WC_NO_BACK_MIN_KB='1024';
  VICTORY_SOFT_VIEWS='copies';
  VICTORY_TEXTURE_POOL='1'; VICTORY_RIPE_BLOCKS='0'; VICTORY_TEXTURE_NO_WAIT='1'; VICTORY_TEXTURE_CATCHUP='0';
  VICTORY_TEXTURE_STAGE_MS='16'; VICTORY_LEVELS_ON_DEMAND='0';
  VICTORY_PRELUDE_UPLOADS='1'; VICTORY_SHOW_NEW_LATER='1'; VICTORY_POOL_SMALL='0'; VICTORY_TABLED_REREAD='1';
  VICTORY_QUEUE_HOST_TEXTURES='0';
  VICTORY_TEXSPK_PASS_MS='8'; VICTORY_PASSES_HOT='1';
  VICTORY_SUBMIT_SPLIT='1'; VICTORY_ASK_FIRST='1'; VICTORY_OFF_LINE='1';
  VICTORY_FAULT_UNLOCKED='1';
  VICTORY_STORE_BESIDE='1'; VICTORY_GUARD_HOT='50';
  VICTORY_HEAP_SYNC_FIRST='1'; VICTORY_SYNC_IN_PLACE='1'; VICTORY_SPANS_QUICK='1'; VICTORY_SYNC_FINE='1';
  VICTORY_HEAP_SYNC_AT_SUBMIT='1';
  VICTORY_HELPER_PRIORITY='1';
  VICTORY_AMBIENT='0.8'; VICTORY_AMBIENT_AIR='1.5'; VICTORY_AMBIENT_SPECULAR='1';
  VICTORY_EARLY_DEPTH='1';
  VICTORY_LEAVE_OUT='02384a60fda6f2d0,731a39171b568298';
  VICTORY_PIPELINE_BOOK='1';
  VICTORY_FRAME_INTERVAL_US='16667';
  """ + keys + "\n}\n"
s = s[:start] + own + s[end:]
s = s.replace("param([string]$Run, [string]$Soft = '0', [int]$Cap = 300)", "param([string]$Run, [int]$Cap = 330)")
s = s.replace('# FOX (foxhound tree', '# FOX-OWN (foxhound tree with foxhound play-foxhound.ps1 switches -SeriesS -Dlss off -Fps 60; was: FOX', 1)
s = s.replace('(FOX soft=$Soft)', '(FOX-OWN switches)')
# clear every VICTORY_* except paths before setting (their launcher does the same)
s = s.replace('foreach ($k in $Keys) {', "Get-ChildItem Env:VICTORY_* -ErrorAction SilentlyContinue | ForEach-Object { Remove-Item (\"Env:\" + $_.Name) }\nforeach ($k in $Keys) {", 1)
assert '$Soft' not in s.split(chr(10),2)[2]
open(S + r'\launch_fox_own.ps1', 'w', encoding='utf-8').write(s)
print('ok')
