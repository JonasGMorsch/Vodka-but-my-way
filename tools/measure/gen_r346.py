import re
BS = chr(92)
for src, dst, note in [('launch_r343.ps1', '346', 'R343 env (PHONE THERE)'), ('launch_r345.ps1', '347', 'R345 env (PHONE GONE)')]:
    old = re.search(r'r(\d{3})', src).group(1)
    s = open(src, encoding='utf-8-sig').read().replace(old, dst)
    s = s.split('\n', 1)[1]
    s = f'# R{dst}: PHONE TRACE on the DIAG binary, {note}: capture + target dumps; user says now at the phone, trigger_dump.ps1 run{dst}_capture 2.\n' + s
    cap = BS.join(['D:', 'Games', 'work', 'victory-cache', 'logs', f'run{dst}_capture'])
    add = "VICTORY_CAPTURE='" + cap + "'; VICTORY_DUMP_TARGETS='1'; "
    i = s.index("VICTORY_TEXTURE_NO_WAIT='1'; ") + len("VICTORY_TEXTURE_NO_WAIT='1'; ")
    s = s[:i] + add + s[i:]
    rel = 'target' + BS + 'release' + BS + 'victory.exe'
    dia = 'target-diag' + BS + 'release' + BS + 'victory.exe'
    print(dst, 'diag swaps', s.count(rel))
    s = s.replace(rel, dia)
    s = s.replace('$p = Start-Process', "New-Item -ItemType Directory -Force '" + cap + "' | Out-Null\n$p = Start-Process", 1)
    open(f'launch_r{dst}.ps1', 'w', encoding='utf-8-sig').write(s)
