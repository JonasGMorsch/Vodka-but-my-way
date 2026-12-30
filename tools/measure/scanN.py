import re, sys
n = sys.argv[1] if len(sys.argv) > 1 else '185'
txt=open(r'@WORK@\victory-cache\logs\run%s.err' % n,encoding='utf-8',errors='replace').read()
txt=re.sub(r'\x1b\[[0-9;]*m','',txt)
for pat in ['panicked','plan diverged','assertion','0xC0000005','unhandled exception','device removed','ERROR victory']:
    hits=[l.strip()[:220] for l in txt.splitlines() if pat.lower() in l.lower()]
    print(n, pat, '->', len(hits))
    for h in hits[:4]:
        print('   ', h)
print('total lines:', len(txt.splitlines()))
