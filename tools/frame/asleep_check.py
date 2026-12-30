import re,sys,collections as C
for f in sys.argv[1:]:
    L=open(f,encoding='utf8',errors='replace').read().split('\n'); on=False;rows=[]
    for i,l in enumerate(L):
        m=re.search(r'cs=([0-9a-f]{16}) dispatch( at 0x([0-9a-f]+))?',l)
        if not m: continue
        if m[1]=='f41afb810c1e29c6':
            if rows: print(f,'stretch',len(rows),'span %x'%(max(a for a,_ in rows)-min(a for a,_ in rows)),'with groups',sum(1 for _,g in rows if g))
            on=True;rows=[];continue
        if on:
            a=re.search(r'ARGS \[(\d+), (\d+), (\d+)\]',l)
            if not m[2] or not a: on=False
            else: rows.append((int(m[3],16),int(a[1])*int(a[2])*int(a[3])))
    if rows: print(f,'stretch',len(rows),'span %x'%(max(a for a,_ in rows)-min(a for a,_ in rows)),'with groups',sum(1 for _,g in rows if g),'last ones',[(hex(a),g) for a,g in rows[-4:]])
