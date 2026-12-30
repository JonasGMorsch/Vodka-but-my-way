import re
s = open('launch_r340.ps1', encoding='utf-8-sig').read().replace('340', '341')
s = s.split('\n', 1)[1]
s = '# R341: R340 + TIMING back to R104 (SLEEP_ZERO=3 SLEEP_WAKE=1 SUBMIT_FRAMES=2 WIDE_SPIN=100 LIBRARY_LOCK=1 ASK_SPREAD=1 SLOT67_HR=E_INVALIDARG DRED=light) + counters/logs off (no DSTORAGE_LOG WRITE_CENSUS ASK_REPEATS WIDE_WAKE). Left vs cur104: relay/ports/merge only. Phone? User drives.\n' + s
for k in ['VICTORY_DSTORAGE_LOG', 'VICTORY_WRITE_CENSUS', 'VICTORY_ASK_REPEATS', 'VICTORY_WIDE_WAKE']:
    s, n = re.subn(k + r"='[^']*';\s*", '', s); print(k, n)
add = "VICTORY_SLEEP_ZERO='3'; VICTORY_SLEEP_WAKE='1'; VICTORY_SUBMIT_FRAMES='2'; VICTORY_WIDE_SPIN='100'; VICTORY_LIBRARY_LOCK='1'; VICTORY_ASK_SPREAD='1'; VICTORY_SLOT67_HR='E_INVALIDARG'; VICTORY_D3D12_DRED='light'; "
s, n = re.subn(r"(VICTORY_TEXTURE_NO_WAIT='1'; )", r"\1" + add, s, count=1); print('add', n)
open('launch_r341.ps1', 'w', encoding='utf-8-sig').write(s)
