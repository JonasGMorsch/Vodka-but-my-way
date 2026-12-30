import re, sys
src = open(r'@WORK@\victory-cache\scripts\launch_r312.ps1', encoding='utf-8-sig').read()
drop = 'NEUTRAL_EYES TEXTURE_ASIDE POOL_SECTIONS POOL_SMALL MIRROR_FAST FAULT_FILTER MADE_LOCKS WC_BAR INPLACE PORT_CONSTANTS PORT_JOURNAL TEXTURE_CATCHUP TEXTURE_STAGE_MS BURY_LAG CARD_ROOM_FOR_TARGETS_MB WINDOWS_BAR_MB WINDOWS_BAR_PERCENT'.split()
out = src
for k in drop:
    out, n = re.subn(r"VICTORY_%s='[^']*';?\s*" % k, '', out)
    print(k, n)
out = out.replace('run312', 'run314').replace('r312', 'r314').replace('#312', '#314').replace('RUN #312', 'RUN #314')
lines = out.split('\n')
lines[0] = '# R314: R312 env MINUS ours-only/guest-off switches (bisect group A: ' + ' '.join(drop) + '). Decal check vs guest05.'
open(r'@WORK@\victory-cache\scripts\launch_r314.ps1', 'w', encoding='utf-8-sig').write('\n'.join(lines))
