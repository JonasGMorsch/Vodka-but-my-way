import re
lines = [l for l in open(r'@WORK@\victory-cache\logs\run144.usage', encoding='utf-8', errors='replace').read().splitlines() if not l.startswith('#')]
print('samples:', len(lines))
ss = [float(m.group(1)) for l in lines for m in [re.search(r'S=([\d.]+)', l)] if m]
cm = [float(m.group(1)) for l in lines for m in [re.search(r'C=([\d.]+)', l)] if m]
pv = [float(m.group(1)) for l in lines for m in [re.search(r'P=([\d.]+)', l)] if m]
print('shared: start %s end %s max %s' % (ss[0], ss[-1], max(ss)))
print('commit: start %s end %s max %s' % (cm[0], cm[-1], max(cm)))
print('priv: start %s end %s max %s' % (pv[0], pv[-1], max(pv)))
