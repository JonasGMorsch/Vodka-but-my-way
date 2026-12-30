import re
def env(p):
    d = open(p, encoding='utf-8').read()
    m = re.search(r'\$E = @\{(.*?)\n\}', d, re.DOTALL)
    body = re.sub(r'\s+', ' ', m.group(1))
    return set(re.findall(r'VICTORY_[A-Z_0-9]+', body))
def vals(p):
    d = open(p, encoding='utf-8').read()
    m = re.search(r'\$E = @\{(.*?)\n\}', d, re.DOTALL)
    return re.sub(r'\s+', ' ', m.group(1))
a, b = vals(r'@WORK@\victory-cache\scripts\launch_r164.ps1'), vals(r'@WORK@\victory-cache\scripts\launch_r177.ps1')
ka, kb = env(r'@WORK@\victory-cache\scripts\launch_r164.ps1'), env(r'@WORK@\victory-cache\scripts\launch_r177.ps1')
print('keys-only-in-r164:', ka - kb)
print('keys-only-in-r177:', kb - ka)
for k in sorted(ka & kb):
    va = re.search(k + r"='([^']*)'|=" + k + r'=([^\s;]+)', a)
    vb = re.search(k + r"='([^']*)'|=" + k + r'=([^\s;]+)', b)
    if (va.group(0) if va else None) != (vb.group(0) if vb else None):
        print('DIFF', k, va.group(0)[:60] if va else None, '|', vb.group(0)[:60] if vb else None)
print('done: env identical' if ka == kb else 'KEY SETS DIFFER')
