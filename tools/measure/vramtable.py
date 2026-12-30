import subprocess
for n in ['163', '164', '166', '167', '168', '169', '170']:
    r = subprocess.run(['py', r'@WORK@\victory-cache\scripts\summarize.py', n],
                       capture_output=True, text=True)
    out = r.stdout + r.stderr
    fps = [l for l in out.splitlines() if l.startswith('prison')]
    vram = [l for l in out.splitlines() if l.startswith('VRAM/RAM')]
    print('R%s: %s | %s' % (n, fps[0] if fps else '-', vram[0] if vram else '-'))
