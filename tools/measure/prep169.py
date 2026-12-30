import shutil, re
shutil.copy(r'@WORK@\victory-fork-privado-AMD-BR-main\target\release\victory.exe',
            r'@WORK@\victory-cache\backups\victory-r169.exe')
print('r169 exe backed up')
shutil.copy(r'@WORK@\victory-cache\scripts\launch_r163.ps1',
            r'@WORK@\victory-cache\scripts\launch_r169.ps1')
p = r'@WORK@\victory-cache\scripts\launch_r169.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run163', 'run169').replace('RUN#163', 'RUN#169')
m = re.search(r'RUN #163[^\n"\']*', d)
if m:
    d = d.replace(m.group(0), 'RUN #169 start (FINAL: all code in - retire-batch + pending-bitmask + LOD fix - plus LEVELS_ON_DEMAND=1 on R163 env)')
if "'VICTORY_LEVELS_ON_DEMAND'" not in d:
    d = d.replace("'VICTORY_TEXTURE_ROOM_PERCENT',", "'VICTORY_TEXTURE_ROOM_PERCENT','VICTORY_LEVELS_ON_DEMAND',")
if 'VICTORY_LEVELS_ON_DEMAND=' not in d:
    d = d.replace("VICTORY_TEXTURE_ROOM_PERCENT='95';", "VICTORY_TEXTURE_ROOM_PERCENT='95'; VICTORY_LEVELS_ON_DEMAND='1';")
open(p, 'w', encoding='utf-8').write(d)
print('keys:', "'VICTORY_LEVELS_ON_DEMAND'" in d, '| env:', "VICTORY_LEVELS_ON_DEMAND='1'" in d, '| run169:', d.count('run169'))
pp = r'@WORK@\victory-cache\RUN_LOG.md'
dd = open(pp, encoding='utf-8').read()
dd += '| 229 | CODE batch (forward-only, no mid runs): retire-batch (keep->PENDING_RETIRE, flush/submit) + pending-bitmask drain (HostHeap.pending_bits) + LOD pool-skip fix (!reserved) + LOD unit test. Gate: check clean, targeted 58/0 + LOD 1/0, full suite 390/0 @8 threads. Second submit stage parked: no reference design (NVIDIA single-thread-bound too); inventing pipeline architecture blind risks banked 18.2 — research item, not a guess. Staging drop deferred: pool staging only 384MB here (audit 2.1GB was NVIDIA tree state), per-texture Staging 54MB. | — | — | — | — | (code+tests) |\n'
dd += '| 230 | R169 START (FINAL single run): all code + LEVELS_ON_DEMAND=1 on R163 env (visual check: blurry/missing textures = LOD fallback; fps + shared + staging + unmapped) | — | — | — | — | run169.err |\n'
open(pp, 'w', encoding='utf-8').write(dd)
print('logged')
