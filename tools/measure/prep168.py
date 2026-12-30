import shutil, re
shutil.copy(r'@WORK@\victory-cache\scripts\launch_r167.ps1',
            r'@WORK@\victory-cache\scripts\launch_r168.ps1')
p = r'@WORK@\victory-cache\scripts\launch_r168.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run167', 'run168').replace('RUN#167', 'RUN#168')
m = re.search(r'RUN #167[^\n"\']*', d)
if m:
    d = d.replace(m.group(0), 'RUN #168 start (retire-batch triage: same binary+env after R167 title crash)')
open(p, 'w', encoding='utf-8').write(d)
print('ready, run168:', d.count('run168'))
pp = r'@WORK@\victory-cache\RUN_LOG.md'
dd = open(pp, encoding='utf-8').read()
dd += '| 226 | R167 retire-batch binary: TITLE CRASH ~1min in (Breakpad upload, victory-image offsets, no device removal). Retire deferral cannot crash title code this early (would device-remove; flushed per submission). Reads as documented boot flake class (R50-54). Triage rerun queued, not a repeat. | title crash | boot/transit | killed | run167.err |\n'
dd += '| 227 | R168 START: retire-batch triage rerun (same binary+env) | — | — | — | — | run168.err |\n'
open(pp, 'w', encoding='utf-8').write(dd)
print('logged')
