"""The chain of work behind one hang (12/26): from the end of a frame back through who ran and who woke whom, as text.
usage: hang_chain.py <pack> <victory.log> <frame number of the direct renderer | HH:MM:SS.ffffff,ms> [thread substring that ends the frame]"""
import sys,pickle,re,bisect,collections as C
from datetime import datetime,timezone
D=pickle.load(open(sys.argv[1],'rb')); t0=D.get('t0'); F,st,cs,N=D['F'],D['st'],D['cs'],D['names']
print('t0',t0,'keys',list(D)); lo,hi=min(c[0] for c in cs),max(c[0] for c in cs)
if ',' in sys.argv[3]: hh,ms=sys.argv[3].split(','); ms=float(ms); day=None
for l in open(sys.argv[2],encoding='utf-8',errors='replace'):
    if day_:=re.match(r'\S*?(\d{4}-\d\d-\d\d)T',l): day=day_[1]
    m=re.search(r'frame %s took ([\d.]+) ms and was over at ([\d:.]+)'%sys.argv[3],l)
    if m: ms,hh=float(m[1]),m[2]; break
end=(datetime.fromisoformat('%sT%s+00:00'%(day,hh)).timestamp()-t0/1e3)*1e6; beg=end-ms*1e3
print('hang %.1f ms: %.3f..%.3f s of the trace (%.1f..%.1f)'%(ms,beg/1e6,end/1e6,lo/1e6,hi/1e6))
def s(f):
    f=f.replace('larp-134-v6.exe!',''); q=None
    while q!=f: q=f; f=re.sub(r'<[^<>]*>','',f)
    return f[-64:]
def top(k,n=5):
    v=st.get(k)
    return ' < '.join(s(F[x]) for x in [x for x in v or [] if not re.match(r'(ntoskrnl|ntdll|KernelBase|kernel32|win32u|dxgkrnl|dxgmms)',F[x])][:n]) if v else '?'
run=C.defaultdict(list); on={}
for c in cs:
    t,new,old=c[:3]
    if old in on: run[old].append((on.pop(old),t))
    if new in N: on[new]=t
rd=C.defaultdict(list)
for t,who,whom,ours in D['rd']: rd[whom].append((t,who if ours and who in N else 0))
smp=C.defaultdict(list)
for k in D['sm']: smp[k[1]].append(k)
# from the first present-like stack after the hang's end
pat=sys.argv[4] if len(sys.argv)>4 else 'Recorder::frame|Renderer::frame|Screen::present|hooks::present'
R=re.compile(pat); P=[bool(R.search(f)) for f in F]
c=sorted((k for k,v in st.items() if end-3000<=k[0]<=end+40000 and any(P[x] for x in v)))
print('marks',[(round(k[0]/1e6,4),k[1],N.get(k[1])) for k in c[:4]])
t,tid=c[0]
while t>beg:
    v=run.get(tid,[]); i=bisect.bisect_left(v,(t,))-1
    if i<0: print('no run before',tid,t); break
    a,b=v[i]
    if b<t-1: 
        if t-b>1500: print('%8.1f ms off a core until %.4f   %s [%s]'%((t-b)/1e3,t/1e6,N.get(tid,tid),tid))
        t=b; continue
    if t-a>1500:
        L=C.Counter(top(k,3) for k in smp[tid] if a<=k[0]<=t); print('%8.1f ms runs    until %.4f   %s [%s]: %s'%((t-a)/1e3,t/1e6,N.get(tid,tid),tid,'; '.join('%d %s'%(n,x) for x,n in L.most_common(4)))[:420])
    r=[x for x in rd[tid] if x[0]<=a]; prev=v[i-1][1] if i else beg; t=a
    if r and r[-1][0]>=prev:
        w,who=r[-1]
        if a-w>1500: print('%8.1f ms ready, no core'%((a-w)/1e3))
        t=w
        if who and who!=tid: tid=who; continue
        if t-prev>1500: print('%8.1f ms WAITS for card/timer/disk until %.4f   %s [%s]: %s'%((t-prev)/1e3,t/1e6,N.get(tid,tid),tid,top((a,tid),7)))
        t=prev
    else:
        if t-prev>1500: print('%8.1f ms off, not woken  %s'%((t-prev)/1e3,N.get(tid,tid)))
        t=prev
