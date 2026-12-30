"""Self samples of chosen functions by source line: PCs of the process's samples whose
Image!Function contains a name, as RVAs, symbolized (LLVM llvm-symbolizer, JSON) against the exe+pdb.
usage: py -I xperf_lines.py <dump> <proc.exe> <base hex> <exe with pdb> <secs> <name> [name ...]"""
import sys, collections, subprocess, json
path, proc, base, exe, secs = sys.argv[1], sys.argv[2].lower(), int(sys.argv[3], 16), sys.argv[4], float(sys.argv[5])
names = sys.argv[6:]
SYM = r'C:\Program Files\LLVM\bin\llvm-symbolizer.exe'
pcs = {n: collections.Counter() for n in names}
with open(path, encoding='utf-8', errors='replace') as fh:
    for line in fh:
        s = line.lstrip()
        if not s.startswith('SampledProfile,'): continue
        p = [x.strip() for x in s.split(',')]
        if len(p) < 8 or proc + ' (' not in p[2].lower(): continue
        for n in names:
            if n in p[7]:
                pcs[n][int(p[4], 16) - base] += 1; break
short = lambda f: f.replace(chr(92), '/').split('/src/')[-1]
for n in names:
    rv = list(pcs[n]); tot = sum(pcs[n].values())
    if not rv: print(f'== {n}: none'); continue
    out = subprocess.run([SYM, '--obj=' + exe, '--relative-address', '--inlining', '--output-style=JSON'],
                         input='\n'.join(hex(r) for r in rv), capture_output=True, text=True).stdout.splitlines()
    inner = collections.Counter(); own = collections.Counter()
    for r, l in zip(rv, out):
        fr = json.loads(l).get('Symbol', [])
        if not fr: continue
        k = pcs[n][r]
        a, z = fr[0], fr[-1]
        inner[f"{a['FunctionName'][-50:]:50} {short(a['FileName'])}:{a['Line']}"] += k
        own[f"{short(z['FileName'])}:{z['Line']}"] += k
    print(f'== {n}: {tot} samples = {tot / secs / 10:.1f}% of a core')
    print('  line in the function itself:')
    for key, v in own.most_common(16): print(f'    {v / secs / 10:5.1f}%c  {key}')
    print('  innermost (inlined) line:')
    for key, v in inner.most_common(16): print(f'    {v / secs / 10:5.1f}%c  {key}')
