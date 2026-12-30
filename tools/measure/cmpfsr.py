import re
txt = re.sub(r'\x1b\[[0-9;]*m', '', open(r'@WORK@\victory-cache\logs\runL1b.err', encoding='utf-8', errors='replace').read())
for pat in ['framegen', 'frame_gen', 'FG ', 'fidelityfx', 'upscaler', 'UPSCALER', 'fsr', 'FSR', 'amdxc', 'displayed', 'present', 'swapchain', 'swap_chain']:
    hits = list(dict.fromkeys(l.strip()[:180] for l in txt.splitlines() if pat.lower() in l.lower()))
    print('== %s : %d' % (pat, len(hits)))
    for h in hits[:3]:
        print('   ', h)
