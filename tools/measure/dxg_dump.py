"""The card's queue packets of a trace, all cores, straight to <out.gz> (12/26). usage: dxg_dump.py <x.etl> <out-dxg.gz> [slices=24]"""
import sys,subprocess,gzip,re
from concurrent.futures import ThreadPoolExecutor
X=r'C:\Program Files (x86)\Windows Kits\10\Windows Performance Toolkit\xperf.exe'; e,o=sys.argv[1:3]; n=int(sys.argv[3]) if len(sys.argv)>3 else 24
t=subprocess.run([X,'-i',e,'-a','tracestats'],capture_output=True,text=True,errors='replace').stdout
h,m,s=re.search(r'End time \(UTC\).*\(\+\s*\d+:(\d+):(\d+):([\d.]+)\)',t).groups(); end=int((int(h)*3600+int(m)*60+float(s))*1e6)+1; cut=[end*i//n for i in range(n)]+[10**12]
def one(i):
    p=subprocess.Popen([X,'-i',e,'-a','dumper','-range',str(cut[i]),str(cut[i+1])],stdout=subprocess.PIPE,stderr=subprocess.DEVNULL)
    r=[l for l in p.stdout if b'QueuePacket/win:' in l[:62]]; p.wait(); return b''.join(r)
with ThreadPoolExecutor(n) as ex: L=list(ex.map(one,range(n)))
with gzip.open(o,'wb',compresslevel=4) as f: f.writelines(L)
print(sum(x.count(b'\n') for x in L),'queue packet lines')
