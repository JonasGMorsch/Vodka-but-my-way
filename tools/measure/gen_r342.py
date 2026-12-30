import re
s = open('launch_r341.ps1', encoding='utf-8-sig').read().replace('341', '342')
s = s.split('\n', 1)[1]
s = '# R342: R341 (phone OK) minus thread timing (no SLEEP_ZERO SLEEP_WAKE SUBMIT_FRAMES WIDE_SPIN). Phone stays -> cause in LIBRARY_LOCK/ASK_SPREAD/SLOT67/DRED/logs; goes -> timing. User drives.\n' + s
for k in ['VICTORY_SLEEP_ZERO', 'VICTORY_SLEEP_WAKE', 'VICTORY_SUBMIT_FRAMES', 'VICTORY_WIDE_SPIN']:
    s, n = re.subn(k + r"='[^']*';\s*", '', s); print(k, n)
open('launch_r342.ps1', 'w', encoding='utf-8-sig').write(s)
