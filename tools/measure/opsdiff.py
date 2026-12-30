"""Diff two capture ops files: shader-name sets (counts) and render-target sizes."""
import re, sys, collections
def load(p):
    names = collections.Counter(); targets = collections.Counter()
    for l in open(p, encoding='utf-8', errors='replace'):
        m = re.search(r'names \[([^\]]*)\]', l)
        if m: names[m.group(1)] += 1
        for t in re.findall(r'targets \[([^\]]*)\]', l):
            for s in re.findall(r'(\d+x\d+ f\d+)', t): targets[s] += 1
    return names, targets
a, b = load(sys.argv[1]), load(sys.argv[2])
print('== shaders only in GOOD'); [print(f'  {n:4d} {k[:150]}') for k, n in a[0].most_common() if k not in b[0]]
print('== shaders only in BAD'); [print(f'  {n:4d} {k[:150]}') for k, n in b[0].most_common() if k not in a[0]]
print('== target sizes only in GOOD', [(k, n) for k, n in a[1].items() if k not in b[1]])
print('== target sizes only in BAD', [(k, n) for k, n in b[1].items() if k not in a[1]])
