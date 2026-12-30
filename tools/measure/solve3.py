"""as solve.py, for clashes with their base in between: fn(i, theirs, ours, base)"""
import re
P=re.compile(r'<<<<<<< V8\n(.*?)\|\|\|\|\|\|\| base\n(.*?)=======\n(.*?)>>>>>>> V7[^\n]*(?:\n|$)',re.S)
def each(f,how,show=0):
    s=open(f,encoding='utf-8',newline='').read(); n=[0]
    def r(m):
        n[0]+=1; h,b,v=m[1],m[2],m[3]; x=how(n[0],h,v,b) if callable(how) else how.get(n[0]) if isinstance(how,dict) else how
        x={'H':h,'V':v,'HV':h+v,'VH':v+h}.get(x,x)
        if n[0]==show: print(m[0])
        return m[0] if x is None else x
    s=P.sub(r,s); open(f,'w',encoding='utf-8',newline='').write(s); print(f,'left',len(P.findall(s)))
def sub(s,*rs):
    for a,b in rs:
        assert s.count(a)==1,(s.count(a),a[:90]); s=s.replace(a,b)
    return s
