"""Derive launch_fox.ps1 (foxhound build, self-built from @WORK@\\foxhound-src) from launch_r194.ps1.
Same env/monitor as R194; differences: exe = foxhound-target\\release\\victory.exe, own cache + data dirs,
VICTORY_SOFT_VIEWS from -Soft, run name from -Run. Usage: launch_fox.ps1 -Run run207 -Soft copies|0
"""
import re
S = r'@WORK@\victory-cache\scripts'
s = open(S + r'\launch_r194.ps1', encoding='utf-8').read()
bs = chr(92)
s = s.replace('# R194:', '# FOX (foxhound tree, built from source; R194 env + VICTORY_SOFT_VIEWS=$Soft). Was R194:', 1)
s = "param([string]$Run, [string]$Soft = '0', [int]$Cap = 300)\n" + s
s = s.replace("$Repo = 'D:" + bs + "Games" + bs + "work" + bs + "victory-fork-privado-AMD-BR-main'",
              "$Repo = 'D:" + bs + "Games" + bs + "work" + bs + "foxhound-src'\n$Exe = 'D:" + bs + "Games" + bs + "work" + bs + "foxhound-target" + bs + "release" + bs + "victory.exe'")
s = s.replace("VICTORY_CACHE_DIR=$Cache;", "VICTORY_CACHE_DIR='D:" + bs + "Games" + bs + "work" + bs + "foxhound-cache';")
s = s.replace("VICTORY_DATA_DIR='D:" + bs + "Games" + bs + "work" + bs + "victory-data';",
              "VICTORY_DATA_DIR='D:" + bs + "Games" + bs + "work" + bs + "foxhound-data'; VICTORY_SOFT_VIEWS=$Soft;")
s = s.replace("$Keys = @('VICTORY_AMBIENT',", "$Keys = @('VICTORY_SOFT_VIEWS','VICTORY_LAZY_VIEWS','VICTORY_AMBIENT',")
s = s.replace("(Join-Path $Repo 'target" + bs + "release" + bs + "victory.exe')", "$Exe")
s = s.replace("'run194'", "$Run").replace('run194.out', '$Run.out').replace('run194.err', '$Run.err')
s = s.replace('-Run "run194"', '-Run "$Run"').replace("threadmon.py\" run194", "threadmon.py\" $Run")
s = s.replace('RUN #194 start (R193b - LIBRARY_LOCK)', 'RUN $Run start (FOX soft=$Soft)')
s = s.replace('RUN#194', 'RUN $Run')
s = s.replace('if ($el -ge 300)', 'if ($el -ge $Cap)')
assert 'run194' not in s and '194' not in s.split('Was R194:')[1].split('\n', 1)[1], [l for l in s.splitlines() if '194' in l]
open(S + r'\launch_fox.ps1', 'w', encoding='utf-8').write(s)
print('ok')
s = open(S + r'\launch_fox.ps1', encoding='utf-8').read()
s = s.replace("(Join-Path $LogDir '$Run.out')", "(Join-Path $LogDir ($Run + '.out'))").replace("(Join-Path $LogDir '$Run.err')", "(Join-Path $LogDir ($Run + '.err'))")
s = s.replace(r"""-ArgumentList '-NoProfile -ExecutionPolicy Bypass -File "@WORK@\victory-cache\scripts\usageloop.ps1" -Run "$Run" -Every 10'""",
              r"""-ArgumentList ('-NoProfile -ExecutionPolicy Bypass -File "@WORK@\victory-cache\scripts\usageloop.ps1" -Run "' + $Run + '" -Every 10')""")
s = s.replace(r"""-ArgumentList '"@WORK@\victory-cache\scripts\threadmon.py" $Run --every 1'""",
              r"""-ArgumentList ('"@WORK@\victory-cache\scripts\threadmon.py" ' + $Run + ' --every 1')""")
s = s.replace("$errf = Join-Path $LogDir '$Run.err'", "$errf = Join-Path $LogDir ($Run + '.err')")
assert "'$Run" not in s and '$Run"' not in s.replace('RUN $Run', ''), [l for l in s.splitlines() if "$Run" in l]
open(S + r'\launch_fox.ps1', 'w', encoding='utf-8').write(s)
print('fixed')
# -Extra 'K=V;K=V': foxhound switch groups on top of the R194 env (bisect of R216-218 device removals).
s = open(S + r'\launch_fox.ps1', encoding='utf-8').read()
s = s.replace("param([string]$Run, [string]$Soft = '0', [int]$Cap = 300)", "param([string]$Run, [string]$Soft = '0', [int]$Cap = 300, [string]$Extra = '')")
s = s.replace("foreach ($k in $E.Keys) { [System.Environment]::SetEnvironmentVariable($k, $E[$k], 'Process') }",
  "foreach ($k in $E.Keys) { [System.Environment]::SetEnvironmentVariable($k, $E[$k], 'Process') }\n"
  "foreach ($kv in ($Extra -split ';' | Where-Object { $_ -match '=' })) { $n, $v = $kv -split '=', 2; [System.Environment]::SetEnvironmentVariable('VICTORY_' + $n.Trim(), $v.Trim(), 'Process') }")
s = s.replace('(FOX soft=$Soft)', '(FOX soft=$Soft extra=$Extra)')
assert '$Extra -split' in s
open(S + r'\launch_fox.ps1', 'w', encoding='utf-8').write(s)
print('extra ok')
