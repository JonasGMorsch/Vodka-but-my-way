import re, sys
def env(p):
    s = open(p, encoding='utf-8-sig', errors='replace').read()
    d = dict(re.findall(r"SetEnvironmentVariable\('(VICTORY_[A-Z0-9_]+)','([^']*)'", s))
    d.update(re.findall(r"(VICTORY_[A-Z0-9_]+)\s*=\s*'([^']*)'", s))
    return {k: v for k, v in d.items() if k not in ('VICTORY_KEYS', 'VICTORY_GAME_DIR', 'VICTORY_DATA_DIR', 'VICTORY_CACHE_DIR')}
a, b = env(sys.argv[1]), env(sys.argv[2])
for k in sorted(set(a) | set(b)):
    if a.get(k) != b.get(k):
        print(f'{k:36} {a.get(k, "-"):>10} -> {b.get(k, "-")}')
