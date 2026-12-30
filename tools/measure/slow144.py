import re
txt = re.sub(r'\x1b\[[0-9;]*m', '', open(r'@WORK@\victory-cache\logs\run144.err', encoding='utf-8', errors='replace').read())
rows = re.findall(r'(\d+\.\d+) fps, (\d+\.\d+) ms/frame \((.*?)preparing: (.*?)\)[, ] (\d+) draws', txt)
slow = [r for r in rows if float(r[0]) < 6.0 and 3000 <= int(r[4]) <= 8000]
print('slow prologue-band frames (fps<6, draws 3000-8000):', len(slow))
for r in slow[:12]:
    print('--- %s fps %s ms draws=%s' % (r[0], r[1], r[4]))
    print('    prep=%s | %s' % (r[2], r[3][:400]))
