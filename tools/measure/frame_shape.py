"""How the stages of a frame lie over each other (12/25): threads running at each tenth of the frame, by kind, frames laid from one of the
game's presents to the next. usage: frame_shape.py <pack> [bins=16] [functions ...]"""
import sys,pickle,bisect,collections as Co,re
D=pickle.load(open(sys.argv[1],'rb')); B=int(sys.argv[2]) if len(sys.argv)>2 else 16; WHERE=sys.argv[3:]; F,N,st=D['F'],D['names'],D['st']
has=lambda s:{i for i,f in enumerate(F) if re.search(s,f)}
pres=has(r'larp_gpu::host::Host::present|host::present_'); sub=has(r'ExecuteCommandLists|host::Host::submit$|host::Host::submit<'); jobs=has('title_start')
P=Co.defaultdict(list); S=[]; isgame=set()
for (t,tid),v in st.items():
    w=set(v)
    if pres&w: P[tid].append(t)
    if sub&w: S.append((t,tid))
    if jobs&w: isgame.add(tid)
main=max(P,key=lambda k:len(P[k])); p=sorted(P[main]); ends=[p[0]]
for a in p[1:]:
    if a-ends[-1]>12000: ends.append(a)
    elif a-ends[-1]<3000: ends[-1]=a
fr=[(a,b) for a,b in zip(ends,ends[1:]) if 18000<b-a<48000]
print(len(fr),'frames, mean %.1f ms, by presents of %s'%(sum(b-a for a,b in fr)/len(fr)/1e3,N.get(main,main)))
def kind(t):
    n=N.get(t,'?')
    for k in('larp-list','larp-submit-ahead','larp-relay','dstorage','XeSS','larp-xefg'):
        if k in n: return k
    if t==main: return 'game: presents'
    if t in isgame: return 'game'
    return 'ours, other' if n.startswith('larp') else 'other'
on={}; acc=Co.defaultdict(lambda:[0.0]*B); st0=[a for a,b in fr]
def add(k,a,b):
    i=max(bisect.bisect_right(st0,a)-1,0)
    while i<len(fr) and fr[i][0]<b:
        s,e=fr[i]; x,y=max(a,s),min(b,e); w=(e-s)/B
        while x<y:
            j=min(int((x-s)/w),B-1); z=min(y,s+(j+1)*w); z=z if z>x else y; acc[k][j]+=(z-x)/w; x=z
        i+=1
who={}
for t,new,old,cpu,why in D['cs']:
    if old in on:
        k=who.setdefault(old,kind(old)); add(k,on.pop(old),t)
    if new in N: on[new]=t
print(' '*22+''.join('%6d%%'%(100*j//B) for j in range(B))+'   mean')
tot=[0]*B
for k,v in sorted(acc.items(),key=lambda x:-sum(x[1])):
    v=[x/len(fr) for x in v]; tot=[a+b for a,b in zip(tot,v)]; print('%-22s'%k+''.join('%7.1f'%x for x in v)+'%7.1f'%(sum(v)/B))
print('%-22s'%'all'+''.join('%7.1f'%x for x in tot)+'%7.1f'%(sum(tot)/B))

for w in WHERE:   # share of the samples under a function by place in the frame
    W=has(w); h=[0]*B
    for (t,tid),v in st.items():
        if W.intersection(v):
            i=bisect.bisect_right(st0,t)-1
            if i>=0 and t<fr[i][1]: h[int((t-fr[i][0])/(fr[i][1]-fr[i][0])*B)]+=1
    print('%-22s'%w[-22:]+''.join('%6.0f%%'%(100*x/max(sum(h),1)) for x in h))
