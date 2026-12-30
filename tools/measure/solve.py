"""solve.py: helper to solve clashes from a script. from solve import each;  fn(i, theirs_HEAD, ours_V7) -> text or None; the words 'H','V','HV','VH' work too."""
import re
P=re.compile(r'<<<<<<< [^\n]*\n(.*?)=======\n(.*?)>>>>>>> [^\n]*(?:\n|$)',re.S)
ROOT=''
def each(f,how):
    s=open(ROOT+f,encoding='utf-8',newline='').read(); n=[0]
    def r(m):
        n[0]+=1; h,v=m[1],m[2]; x=how(n[0],h,v) if callable(how) else how[n[0]] if isinstance(how,dict) else how
        x={'H':h,'V':v,'HV':h+v,'VH':v+h}.get(x,x); return m[0] if x is None else x
    s=P.sub(r,s); open(ROOT+f,'w',encoding='utf-8',newline='').write(s); print(f,'left',len(P.findall(s)))
