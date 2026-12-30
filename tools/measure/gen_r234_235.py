"""R234 = R233 env + VICTORY_ASK_SPREAD=1 ; R235 = R233 env + VICTORY_AHEAD_GAP_MB=64. Plus chain_r234.ps1."""
S = r'@WORK@\victory-cache\scripts'
base = open(S + r'\launch_r233.ps1', encoding='utf-8').read()
for run, key, val, why in [
    (234, 'VICTORY_ASK_SPREAD', '1', 'write-watch runs asked on the landing threads in parallel (lane did 133 runs/frame = 3.7 ms alone in R233)'),
    (235, 'VICTORY_AHEAD_GAP_MB', '64', 'wider joins of asked ranges: fewer kernel calls (R233: 162 calls, ~28 us each mostly fixed, gap waste only 3%)'),
]:
    s = base
    s = s.replace('# R233:', '# R%d: R233 env + %s=%s (%s). Was R233:' % (run, key, val, why), 1)
    if "'%s'" % key not in s.split('$Keys = @(', 1)[1].split(')', 1)[0]:
        s = s.replace("$Keys = @(", "$Keys = @('%s'," % key, 1)
    s = s.replace("VICTORY_TEXTURE_NO_WAIT='1';", "VICTORY_TEXTURE_NO_WAIT='1'; %s='%s';" % (key, val), 1)
    s = s.replace('RUN #233 start (R232 env + asking counters)', 'RUN #%d start (R233 + %s=%s)' % (run, key, val))
    s = s.replace('run233', 'run%d' % run).replace('RUN#233', 'RUN#%d' % run)
    assert 'run233' not in s and 'RUN#233' not in s and "%s='%s'" % (key, val) in s
    open(S + r'\launch_r%d.ps1' % run, 'w', encoding='utf-8').write(s)
chain = r'''# R234 (ASK_SPREAD=1) then R235 (AHEAD_GAP_MB=64), after R233. One victory.exe at a time.
$S = '@WORK@\victory-cache\scripts'
$Log = '@WORK@\victory-cache\setup-log.txt'
function WaitFree { while (Get-Process victory -ErrorAction SilentlyContinue) { Start-Sleep -Seconds 5 }; Start-Sleep -Seconds 10 }
while (-not (Select-String -Path $Log -Pattern 'RUN#233 end why=' -Quiet)) { Start-Sleep -Seconds 5 }
Add-Content $Log ("[{0}] CHAIN r234-235 start" -f (Get-Date -Format 'HH:mm:ss'))
foreach ($r in @('234', '235')) {
  WaitFree
  & powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $S ('launch_r' + $r + '.ps1'))
}
Add-Content $Log ("[{0}] CHAIN r234-235 done" -f (Get-Date -Format 'HH:mm:ss'))
'''
open(S + r'\chain_r234.ps1', 'w', encoding='utf-8').write(chain)
print('ok')
