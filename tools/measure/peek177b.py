import re
txt = re.sub(r'\x1b\[[0-9;]*m', '', open(r'@WORK@\victory-cache\logs\run177.err', encoding='utf-8', errors='replace').read())
rows = re.findall(r'(\d+\.\d+) fps, (\d+\.\d+) ms/frame \((.*?)preparing: (.*?)\)[, ] (\d+) draws', txt)
for r in rows[-3:]:
    print('FPS', r[0], 'MS', r[1], 'DRAWS', r[4], 'PREP', r[2])
    print('   ', r[3][:420])
    print()
print('--- pipeline/compile activity ---')
for pat in ['being made', 'pipeline', 'compile', 'present', 'swapchain', 'timeout', 'waited']:
    hits = [l.strip()[:160] for l in txt.splitlines() if pat in l.lower()]
    print(pat, len(hits))
