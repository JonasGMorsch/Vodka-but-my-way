import re
txt = re.sub(r'\x1b\[[0-9;]*m', '', open(r'@WORK@\victory-cache\logs\run177.err', encoding='utf-8', errors='replace').read())
print('device removed:', 'device removed' in txt)
rows = re.findall(r'(\d+\.\d+) fps, (\d+\.\d+) ms/frame \((.*?)preparing: (.*?)\)[, ] (\d+) draws', txt)
print('fps lines:', len(rows))
for r in rows[-10:]:
    print('  %s fps %s ms draws=%s prep=%s' % (r[0], r[1], r[4], r[2]))
