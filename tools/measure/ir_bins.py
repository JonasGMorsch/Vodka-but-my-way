"""How much of the title's reverb responses matters: per file, partitions, and what share of (partition, 8 bins) blocks is needed
if the rest together stay N dB under the response's own energy. (12/23) usage: py -3.11 -I ir_bins.py <dir>"""
import sys,glob,hashlib,numpy as np
for f in sorted(glob.glob(sys.argv[1]+'/*.f32')):
    a=np.fromfile(f,'<f4'); raw=a.tobytes(); n=len(a)//2048; p=a[:n*2048].reshape(n,2048)
    if n and p[-1,0].tobytes()==b'\xe1\xac\xff\xff': p=p[:-1]
    e=(p.astype(np.float64)**2).reshape(len(p),1024,2).sum(2); tot=e.sum()
    if not tot: print(f[-9:],len(p),'partitions, silent'); continue
    b=e.reshape(len(p),128,8).sum(2); o=np.sort(b.ravel()); c=np.cumsum(o)
    s=' '.join('%ddB %4.1f%%'%(db,100*(1-np.searchsorted(c,tot*10**(-db/10))/b.size)) for db in (80,90,100,110,120,140))
    last=[(np.nonzero(r>tot*1e-12)[0].max()+1)*8 if (r>tot*1e-12).any() else 0 for r in b]
    print(f[-9:],hashlib.md5(raw).hexdigest()[:6],len(p),'partitions; blocks needed for',s,'| exact zeros %.1f%%'%(100*(e==0).mean()),'| last bin over -120 dB:',last[::max(1,len(p)//8)], '| bin0.im', p[:2,1])
