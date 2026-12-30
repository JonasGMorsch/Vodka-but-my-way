import re
txt=open(r'@WORK@\victory-cache\logs\run184.err',encoding='utf-8',errors='replace').read()
txt=re.sub(r'\x1b\[[0-9;]*m','',txt)
for pat in ['panicked','plan diverged','assertion','assert_corr','tripwire','merge::','SIGSEGV','Segmentation','0xC0000005','stack backtrace','note: run with']:
    hits=[l.strip()[:300] for l in txt.splitlines() if pat.lower() in l.lower()]
    print(pat, '->', len(hits))
    for h in hits[:5]:
        print('   ', h)
print('total lines:', len(txt.splitlines()))
