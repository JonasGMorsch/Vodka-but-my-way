"""VICTORY_AB (in-run A/B phases) in release builds: `mod ab` and the guards before every ab:: call site go
from feature="diagnostics" to windows. Backups: backups/pre-abrelease/."""
import re, os, shutil
SRC = r'@WORK@\victory-fork-privado-AMD-BR-main\crates\victory-gpu\src'
B = r'@WORK@\victory-cache\backups\pre-abrelease'
os.makedirs(B, exist_ok=True)
DIAG = '#[cfg(feature = "diagnostics")]'
changed = []
for root, _, fs in os.walk(SRC):
    for f in fs:
        if not f.endswith('.rs'):
            continue
        p = os.path.join(root, f)
        orig = open(p, encoding='utf-8').read()
        L = orig.split('\n')
        n = 0
        for i, l in enumerate(L):
            if re.search(r'(\$crate|crate)::ab::(pick|bit|on|presented)\(', l) and 'fn ' not in l:
                for j in range(i - 1, max(i - 4, -1), -1):
                    if L[j].strip() == DIAG:
                        L[j] = L[j].replace(DIAG, '#[cfg(windows)]')
                        n += 1
                        break
        s = '\n'.join(L)
        if f == 'switch.rs':
            s = s.replace('        #[cfg(feature = "diagnostics")]\n        {\n            static BIT',
                          '        #[cfg(windows)]\n        {\n            static BIT')
            s = s.replace('        #[cfg(not(feature = "diagnostics"))]\n        {\n            static ON',
                          '        #[cfg(not(windows))]\n        {\n            static ON')
        if f == 'lib.rs' and root == SRC:
            s = s.replace('#[cfg(all(windows, feature = "diagnostics"))]\nmod ab;', '#[cfg(windows)]\nmod ab;')
        if s != orig:
            rel = os.path.relpath(p, SRC).replace(os.sep, '__')
            shutil.copy(p, os.path.join(B, rel))
            open(p, 'w', encoding='utf-8', newline='').write(s)
            changed.append((os.path.relpath(p, SRC), n))
print(changed)
