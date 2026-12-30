"""trace_pack.py on all cores (12/26): the trace is cut in time slices, each unpacked by an xperf and a reader of its own, then joined.
Nothing but the pack goes to disk. Same pack as trace_pack.py. usage: py -3.11 trace_pack_fast.py <x.etl> <proc.exe> <out.pkl> [slices]   (symbol paths from the environment)"""
import sys,os,re,pickle,subprocess,time
from concurrent.futures import ThreadPoolExecutor
X=r'C:\Program Files (x86)\Windows Kits\10\Windows Performance Toolkit\xperf.exe'
def main():
    etl,proc,out=sys.argv[1:4]; n=int(sys.argv[4]) if len(sys.argv)>4 else 34; t0=time.time()
    stats=subprocess.run([X,'-i',etl,'-a','tracestats'],capture_output=True,text=True,errors='replace').stdout
    h,m,s=re.search(r'End time \(UTC\).*\(\+\s*\d+:(\d+):(\d+):([\d.]+)\)',stats).groups()
    from datetime import datetime,timezone
    b=re.search(r'Start time \(UTC\)\s*:\s*([\d/]+):(\d+:\d+:\d+)\.(\d+)',stats); T0=datetime.strptime(b[1]+' '+b[2],'%Y/%m/%d %H:%M:%S').replace(tzinfo=timezone.utc).timestamp()*1000+float('0.'+b[3])*1000   # unix ms, for ab.py
    end=int((int(h)*3600+int(m)*60+float(s))*1e6)+1
    cut=[end*i//n for i in range(n)]+[10**12]
    one=os.path.join(os.path.dirname(os.path.abspath(__file__)),'trace_pack.py')
    def slice_(i):
        a=subprocess.Popen([X,'-i',etl,'-symbols','-a','dumper','-range',str(cut[i]),str(cut[i+1])],stdout=subprocess.PIPE,stderr=subprocess.DEVNULL)
        b=subprocess.run([sys.executable,'-I',one,proc,'-'],stdin=a.stdout,capture_output=True); a.stdout.close(); a.wait()
        if b.returncode or a.returncode: raise SystemExit(f'slice {i}: xperf {a.returncode}, reader {b.returncode} {b.stderr[-300:]}')
        return b.stdout
    with ThreadPoolExecutor(n) as e: parts=list(e.map(slice_,range(n)))
    t1=time.time(); ip,cs,rd,sm,F,I,names,st=[],[],[],[],[],{},{},{}
    for p in parts:
        D=pickle.loads(p); to=[]
        for f in D['F']:
            k=I.get(f)
            if k is None: k=I[f]=len(F); F.append(f)
            to.append(k)
        ip+=D['ip']; cs+=D['cs']; rd+=D['rd']; sm+=D['sm']; names.update(D['names'])
        for k,v in D['st'].items(): st[k]=tuple([to[x] for x in v])
    pickle.dump(dict(t0=T0,ip=ip,names=names,cs=cs,rd=rd,sm=sm,st=st,F=F),open(out,'wb'),protocol=4)
    print(len(cs),'switches',len(rd),'readies',len(sm),'samples',len(st),'stacks',len(F),'functions; %d slices %.0f s, joined %.0f s'%(n,t1-t0,time.time()-t1))
main()
