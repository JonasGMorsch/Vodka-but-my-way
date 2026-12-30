import re
lines = [l for l in open(r'@WORK@\victory-cache\logs\run146.usage', encoding='utf-8', errors='replace').read().splitlines() if not l.startswith('#')]
print('samples:', len(lines))
ss = [float(m.group(1)) for l in lines for m in [re.search(r'S=([\d.]+)', l)] if m]
dd = [float(m.group(1)) for l in lines for m in [re.search(r'D=([\d.]+)', l)] if m]
cm = [float(m.group(1)) for l in lines for m in [re.search(r'C=([\d.]+)', l)] if m]
print('shared max=%s dedicated max=%s commit max=%s' % (max(ss), max(dd), max(cm)))
print('last:', lines[-1][:160])
print('LOG:')
for l in open(r'@WORK@\victory-cache\setup-log.txt', encoding='utf-8', errors='replace').read().splitlines()[-4:]:
    print(' ', l)
