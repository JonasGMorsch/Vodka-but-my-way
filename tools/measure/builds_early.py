"""12/27: which of a written-down frame's structures are made of buffers only the processor fills (bind bit 0x80: the card writes too). usage: builds_early.py <sheet prefix>"""
import re,sys,bisect,collections as C
p=sys.argv[1]; B=[]
for l in open(p+'-buffers.txt',encoding='utf8',errors='replace'):
    m=re.match(r'\s*(?:0x)?([0-9a-f]+)\s*\+?\s*(?:0x)?([0-9a-f]+)?.*?bind (?:0x)?([0-9a-f]+).*?flags (?:0x)?([0-9a-f]+)',l)
    if m: B.append((int(m[1],16),int(m[2] or '0',16),int(m[3],16),int(m[4],16)))
B.sort(); S=[b[0] for b in B]; print(len(B),'buffers read;',sum(b[2]>>7&1 for b in B),'the card may write'); print(B[:2])
for l in open(p+'-list.txt',encoding='utf8',errors='replace'):
    if ' READS ' not in l: continue
    c=C.Counter(); kb=C.Counter()
    for a,b in re.findall(r'([0-9a-f]+)\.\.([0-9a-f]+)',l.split(' READS ')[1]):
        a,b=int(a,16),int(b,16); i=bisect.bisect_right(S,b-1); hit=[x for x in B[max(0,i-400):i] if x[0]<b and x[0]+x[1]>a]
        k='no buffer known' if not hit else 'the card may write' if any(x[2]>>7&1 for x in hit) else 'processor only' if any(x[0]<=a and b<=x[0]+x[1] for x in hit) else 'only in part'
        c[k]+=1; kb[k]+=(b-a)>>10
    print(l.split()[0],dict(c),'KB:',dict(kb))
