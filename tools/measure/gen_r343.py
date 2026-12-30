import re
s = open('launch_r341.ps1', encoding='utf-8-sig').read().replace('341', '343')
s = s.split('\n', 1)[1]
s = '# R343: R341 (phone OK) minus SUBMIT_FRAMES and WIDE_SPIN (keeps SLEEP_ZERO=3 SLEEP_WAKE=1). Phone stays -> sleeps; goes -> SUBMIT_FRAMES/WIDE_SPIN. User drives.\n' + s
for k in ['VICTORY_SUBMIT_FRAMES', 'VICTORY_WIDE_SPIN']:
    s, n = re.subn(k + r"='[^']*';\s*", '', s); print(k, n)
open('launch_r343.ps1', 'w', encoding='utf-8-sig').write(s)
