"""Where in one function of the title the samples lie, and in what it calls (12/25). usage: title_lines.py <pack> <start hex> <end hex> [base hex]"""
import sys,pickle,re,collections as Co
D=pickle.load(open(sys.argv[1],'rb')); a,b=int(sys.argv[2],16),int(sys.argv[3],16); base=int(sys.argv[4],16) if len(sys.argv)>4 else 0x7fffc6300000
F,st=D['F'],D['st']; R=[]
for f in F:
    m=re.search(r'!0x([0-9a-f]+)$',f); R.append(int(m[1],16)-base if m else -1)
span=(max(c[0] for c in D['cs'])-min(c[0] for c in D['cs']))/1e6; own,below,call,par=Co.Counter(),Co.Counter(),Co.Counter(),Co.Counter(); n=0
for k in D['sm']:
    v=st.get(k) or ()
    for i,x in enumerate(v):
        if a<=R[x]<b:
            n+=1
            if i==0: own[R[x]]+=1
            else: call[R[x]]+=1; below[(F[v[0]][-70:] if R[v[0]]<0 or R[v[0]]>0x8000000 else 'title %x'%(R[v[0]]&~0xf))]+=1
            for y in v[i+1:i+2]: par[F[y][-60:] if not 0<=R[y]<0x8000000 else 'title %x'%R[y]]+=1
            break
print('%.0f ms a second in all, %.0f itself'%(n/span,sum(own.values())/span))
for t,c,k in(('at',own,22),('called from',call,8),('ends in',below,24),('its caller',par,8)):
    print(t); [print('   %6.1f  %s'%(q/span,'%x'%x if isinstance(x,int) else x)) for x,q in c.most_common(k)]
