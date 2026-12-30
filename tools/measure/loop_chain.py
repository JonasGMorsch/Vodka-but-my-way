"""The one chain of work through a whole trace, walked back without stopping at frames (12/25): what it is made of, and each hand-over from
one kind of thread to another with the place the woken one had been waiting at. The hand-overs that lead from the end of one frame to the
start of the next are what keeps frames from overlapping. usage: loop_chain.py <title image> <pack> [rows=14]"""
import sys,bisect,re,struct,collections as Co
src=open(__file__.replace('loop_chain.py','long_frames.py'),encoding='utf-8').read(); rows=int(sys.argv[3]) if len(sys.argv)>3 else 14
path=sys.argv[2]; sys.argv=['x',sys.argv[1],'32',path]
i=src.index('    # Frame ends:'); j=src.index('def walk(path):'); exec(src[:j]); body=src[j:i].replace('def walk(path):','if 1:').replace("    base=base or 0x7fffc6300000","    base=base or next((int(f.split('!0x')[1],16)-0x221c3c2 for f in F if f.endswith('c3c2') and (int(f.split('!0x')[1],16)-0x221c3c2)&0xffff==0),0x7fffc6300000)"); exec(body)
isg=Co.Counter(); sleep={}; P=Co.Counter(); ts={i for i,f in enumerate(F) if 'title_start' in f}; pr={i for i,f in enumerate(F) if 'host::Host::present' in f}; low=Co.defaultdict(Co.Counter)
for (t,tid),v in st.items():
    w=set(v)
    if ts&w:
        isg[tid]+=1
        for f in v[-12:]:
            if nm[f].startswith('T:'): low[tid][nm[f]]+=1
    if pr&w: P[tid]+=1
main=P.most_common(1)[0][0]
def kind(q):
    n=N.get(q,'?')
    if q==main: return 'GAME-PRESENT'
    if n not in('?','Unknown',''): return re.sub(r'[\s_#:-]*\d+$','',n)
    return 'game'
def site(tid,t):
    v=st.get((t,tid))
    if not v: return '?'
    o=[nm[f] for f in v if not any(nm[f].startswith(s) for s in SYS) and not re.match(r'(alloc|core|std|parking)',nm[f]) and 'larp_core::sync' not in nm[f] and 'vcruntime' not in nm[f]]
    return ' < '.join(o[:6])
end=max(c[0] for c in D['cs'])-20000; beg=min(c[0] for c in D['cs'])+20000; t=end; tid=main; R=Co.Counter(); W=Co.Counter(); H=Co.Counter(); HT=Co.Counter(); wait_len=Co.Counter(); hops=0; what=Co.Counter(); own=Co.Counter(); selfc=Co.Counter(); ent=Co.Counter()
while t>beg and hops<400000:
    hops+=1; v=run.get(tid); i=bisect.bisect_right(starts.get(tid,[]),t-1)-1 if v else -1
    if i<0: print('lost at',t); break
    x,y=v[i]
    if y>=t:
        s=smp.get(tid,[]); a,b=bisect.bisect_left(s,x),bisect.bisect_left(s,t); k=kind(tid)
        R[k]+=t-x
        for z in s[a:b]:
            q=st.get((z,tid))
            if q:
                o=[nm[f] for f in q if nm[f].startswith(('T:','larp_','vodka'))]
                for f in dict.fromkeys(o[:14]): what[k,f]+=(t-x)/max(b-a,1)
                g=nm[q[0]]; first=next((f for f in o),'?'); own['title' if first.startswith('T:') else 'ours' if o else 'other']+=(t-x)/max(b-a,1); selfc[first]+=(t-x)/max(b-a,1)
                if not first.startswith('T:') and o:
                    ti=next((f for f in o if f.startswith('T:')),''); entry=[f for f in o if not f.startswith('T:')]; j=next((n for n,f in enumerate(o) if f.startswith('T:')),len(o)); ent[o[j-1]]+=(t-x)/max(b-a,1)
        t=x; continue
    n=v[i+1][0] if i+1<len(v) else 0; r=rt.get(tid,[]); q=bisect.bisect_right(r,n)-1; at=r[q] if n and q>=0 and r[q]>=y else 0; who=rd[tid][q][1] if at else 0
    if at and at>t: at=t
    if who and at>y:
        R['(woken, not yet running)']+=t-at; H[kind(who),kind(tid),site(tid,n)]+=1; wait_len[kind(who),kind(tid),site(tid,n)]+=at-y; tid=who; t=at
    else:
        W[kind(tid),site(tid,n)]+=t-y; t=y
T=(end-beg)/1e3; fr=sum(1 for _ in range(1)); print('%.1f s walked, %d hops'%(T/1e3,hops))
print('title base %x'%base)
print('\nmade of, % of the time'); [print('  %5.1f  %s'%(c/T/10,k)) for k,c in R.most_common(10)]
print('\nwaiting for the card, a timer or the disk, %'); [print('  %5.1f  %s'%(c/T/10,k)) for k,c in W.most_common(8)]
print('\nhand-overs a second between kinds (woken by | woken | where it had waited; mean ms it had waited)')
for k,c in [x for x in H.most_common(400) if x[0][0]!=x[0][1]][:rows]: print('  %6.1f  %s -> %s | %s | %.2f ms'%(c/T*1e3,k[0],k[1],k[2][:190],wait_len[k]/c/1e3))
print('\nwithin the same kind'); 
for k,c in [x for x in H.most_common(400) if x[0][0]==x[0][1]][:rows]: print('  %6.1f  %s | %s | %.2f ms'%(c/T*1e3,k[0],k[2][:190],wait_len[k]/c/1e3))
print('\nrunning on it, by function, % (inclusive, nearest nine of ours or the title)')
for k,c in what.most_common(rows*2): print('  %5.1f  %s: %s'%(c/T/10,k[0],k[1]))

print('\nwhose code, % of the time sampled on it',{k:round(c/T/10,1) for k,c in own.items()})
print('\nour parts on it, by the way the game enters them, %'); [print('  %5.2f  %s'%(c/T/10,k)) for k,c in ent.most_common(40)]
print('\nself (with the system and libraries below), %'); [print('  %5.2f  %s'%(c/T/10,k)) for k,c in selfc.most_common(44)]
