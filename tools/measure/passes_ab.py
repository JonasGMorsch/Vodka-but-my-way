"""passes_ab.py <run,run,...> <run,run,...> [n]: the card's time per pass (LARP_PC_RENDER_TIMES=1) of two sets of runs of ab_interleave, mean of all their lines after the flight began, sorted by what changed. 12/28.
Targets are named by format-free numbers that differ between starts, so draws are matched by how many targets they have and their place in the order."""
import sys,re,collections,glob
B='@WORK@/GTA6/PrivateBuildV6/benchmarks/'
def one(run):
    f=glob.glob(B+'*'+run)[0]+'/victory.log'; L=re.findall(r"the card's time per frame over 300 frames.*",open(f,encoding='utf-8',errors='replace').read())
    L=[l for l in L if float(re.search(r'worked ([\d.]+) ms',l)[1])>20][-6:]; T=collections.Counter(); W=0
    for l in L:
        W+=float(re.search(r'worked ([\d.]+) ms',l)[1])/len(L)
        for ms,x,name in re.findall(r'\| ([\d.]+) ms \(([\d.]+)x\) ([^|]+)',l):
            name=re.sub(r'tex\d+','t',name.strip()); T[name]+=float(ms)/len(L)
    return W,T
def mean(runs):
    A=[one(r) for r in runs.split(',')]; T=collections.Counter()
    for _,t in A:
        for k,v in t.items(): T[k]+=v/len(A)
    return sum(w for w,_ in A)/len(A),T,[t for _,t in A]
a,b=mean(sys.argv[1]),mean(sys.argv[2]); n=int(sys.argv[3]) if len(sys.argv)>3 else 24
print('worked %.2f -> %.2f ms (%+.2f)'%(a[0],b[0],b[0]-a[0]))
for k in sorted(set(a[1])|set(b[1]),key=lambda k:-abs(b[1][k]-a[1][k]))[:n]: print('%+.3f  %.3f -> %.3f  [%s | %s] %s'%(b[1][k]-a[1][k],a[1][k],b[1][k],' '.join('%.2f'%t[k] for t in a[2]),' '.join('%.2f'%t[k] for t in b[2]),k[:130]))
print('sum of up',round(sum(max(0,b[1][k]-a[1][k]) for k in set(a[1])|set(b[1])),2),'down',round(sum(min(0,b[1][k]-a[1][k]) for k in set(a[1])|set(b[1])),2))
