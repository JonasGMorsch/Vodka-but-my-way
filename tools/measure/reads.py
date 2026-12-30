"""What the title reads and how much of it again (12/26), from LARP_READ_LOG. usage: reads.py [file] [seconds from the start of the log to leave out]"""
import sys,collections as C
p=sys.argv[1] if len(sys.argv)>1 else '@WORK@/victory-cache/reads.txt'; cut=float(sys.argv[2]) if len(sys.argv)>2 else 0
R=[l.split() for l in open(p,encoding='utf-8',errors='replace')]; R=[(int(a[0])/1e3,a[1],int(a[2]),int(a[3]),int(a[4]),int(a[5],16),a[6],a[7]) for a in R if len(a)==8]; T=R[-1][0]
sec=C.Counter(); [sec.update({int(r[0]):r[4]/1e6}) for r in R]; print('%.0f s, MB to memory each second: '%T+' '.join('%.0f'%sec[i] for i in range(int(T)+1)))
R=[r for r in R if r[0]>=cut]; D=T-cut; last={}; again=C.Counter(); gap=C.Counter(); n=C.Counter(); b=C.Counter(); src=C.Counter(); f=C.defaultdict(lambda:[0,0,0,0]); times=C.Counter()
for t,name,o,s,d,op,to,sv in R:
    k=(name,o,s); n[sv]+=1; b[sv]+=d; src[sv]+=s; f[name][0]+=1; f[name][1]+=d; f[name][3]+=s; times[k]+=1
    if k in last and name!='mem': again[sv]+=d; f[name][2]+=d; g=t-last[k]; gap['<1 s' if g<1 else '<5 s' if g<5 else '<20 s' if g<20 else 'later']+=d
    last[k]=t
tot=sum(b.values()); print('%d requests, %.0f MB a second to memory (%.0f read); read before in this run: %.0f%% of the bytes'%(len(R),tot/1e6/D,sum(src.values())/1e6/D,100*sum(again.values())/tot))
for k,w in (('p','plain'),('d','unpacked'),('s','from the store'),('f','failed')): print('  %-15s %6d  %6.1f MB/s to memory, %5.1f read, again %4.0f%%'%(w,n[k],b[k]/1e6/D,src[k]/1e6/D,100*again[k]/max(1,b[k])))
print('time since the read before, of what is read again: '+', '.join('%s %.0f%%'%(k,100*v/max(1,sum(gap.values()))) for k,v in gap.most_common()))
print('files: requests, MB/s, share read again'); [print('  %-46s %6d %6.1f %4.0f%%'%(k[:46],v[0],v[1]/1e6/D,100*v[2]/max(1,v[1]))) for k,v in sorted(f.items(),key=lambda x:-x[1][1])[:16]]
print('read most often:'); [print('  %4d times %s at %d, %d bytes'%(c,*k)) for k,c in sorted(times.items(),key=lambda x:-x[1]*x[0][2])[:12]]
z=C.Counter(); [z.update({min(26,max(9,r[4].bit_length())):r[4]}) for r in R]; print('MB/s by size: '+', '.join('%s %.1f'%('<%dK'%(1<<(k-10)) if k>10 else '<1K',v/1e6/D) for k,v in sorted(z.items())))
