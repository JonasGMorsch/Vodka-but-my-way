"""Names the frames of R378's 'light watch hit' lines: victory+0x.. via llvm-symbolizer
on the run's exe/pdb copy; title 0x14xxxxxxx left as is.  py symlight.py 378 [max]"""
import re, subprocess, sys, collections
run = sys.argv[1]; mx = int(sys.argv[2]) if len(sys.argv) > 2 else 40
exe = rf'@WORK@\victory-cache\backups\victory-r{run}.exe'
lines = [l for l in open(rf'@WORK@\victory-cache\logs\run{run}.err', encoding='utf-8', errors='replace') if 'light watch' in l]
offs = sorted({int(o, 16) for l in lines for o in re.findall(r'victory\+(0x[0-9a-f]+)', l)})
names = {}
if offs:
    out = subprocess.run([r'C:\Program Files\LLVM\bin\llvm-symbolizer.exe', '--obj=' + exe, '--no-inlines', '--output-style=GNU'],
                         input='\n'.join(hex(0x140000000 + o) for o in offs), capture_output=True, text=True).stdout.split('\n')
    for i, o in enumerate(offs):
        fn = out[2 * i] if 2 * i < len(out) else '?'
        names[o] = re.sub(r'<[^<>]*>', '', fn)[:70]
sub = lambda l: re.sub(r'victory\+(0x[0-9a-f]+)', lambda m: names.get(int(m.group(1), 16), m.group(0)), l)
sites = collections.Counter()
for l in lines:
    if ' hit ' in l:
        m = re.search(r'by (\S+)', l); sites[sub(m.group(1))] += 1
for l in [l for l in lines if ' hit ' not in l][:6]:
    print(re.sub(r'.*light watch', 'light watch', l.strip()))
print('writers (hits logged):', sites.most_common())
for l in [l for l in lines if ' hit ' in l][:mx]:
    print(sub(re.sub(r'.*light watch hit', 'hit', l.strip()))[:900])
