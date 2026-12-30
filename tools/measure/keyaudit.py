"""Key audit: for every VICTORY_* key a launcher sets, where the code reads it and how.
Usage: py keyaudit.py launch_r283.ps1 > logs/keyaudit-r283.txt
Prints, per key: the value set, then each reading site (file:line + the line), plus 'NO READER' if none."""
import os, re, sys

ROOT = r'@WORK@\victory-fork-privado-AMD-BR-main'
launcher = sys.argv[1] if len(sys.argv) > 1 else 'launch_r283.ps1'
src = open(os.path.join(r'@WORK@\victory-cache\scripts', launcher), encoding='utf-8-sig').read()
body = src[src.index('$E = @{'):]
body = body[:body.index('\n}')]
keys = dict(re.findall(r"(VICTORY_[A-Z0-9_]+)\s*=\s*'([^']*)'", body))
keys.update({k: '(path)' for k in re.findall(r"(VICTORY_[A-Z0-9_]+)\s*=\s*\$", body)})

files = []
for d in ('crates', 'apps'):
    for dp, dn, fn in os.walk(os.path.join(ROOT, d)):
        if 'target' in dp:
            continue
        files += [os.path.join(dp, f) for f in fn if f.endswith('.rs')]
text = {f: open(f, encoding='utf-8', errors='replace').read().split('\n') for f in files}

for k in sorted(keys):
    hits = []
    for f, lines in text.items():
        for i, l in enumerate(lines):
            if re.search(r'"' + k + r'"', l):
                s = l.strip()
                if s.startswith('//') or s.startswith('///') or s.startswith('//!'):
                    continue
                ctx = ' | '.join(x.strip() for x in lines[i:i + 3])
                hits.append(f'{os.path.relpath(f, ROOT)}:{i + 1}: {ctx[:260]}')
    print(f'### {k} = {keys[k]}  ({len(hits)} reader(s))')
    for h in hits[:6]:
        print('   ', h)
    if not hits:
        print('    NO READER (string not found outside comments)')
