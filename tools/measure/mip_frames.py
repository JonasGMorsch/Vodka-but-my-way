"""What the texture uploads of the long frames were (12/26). usage: mip_frames.py <run folder or log> [frames]"""
import re,sys,os
import numpy as np
p=sys.argv[1]; p=os.path.join(p,'victory.log') if os.path.isdir(p) else p; A=[]
for l in open(p,encoding='utf-8',errors='replace'):
    if 'submission detail for long' not in l: continue
    g=lambda k:float(re.search(r'\b'+k+r'=([\d.]+)',l)[1]); v=lambda k:[int(x) for x in re.search(k+r'=\[([\d, ]+)\]',l)[1].split(',')] if k+'=[' in l else [0]*4
    A.append((g('send_mips_ms'),g('mip_copies'),g('mip_mb'),g('mips_held'),g('dt_ms'),l[11:22],v('mip_changes'),v('mip_card_copies')))
A.sort(key=lambda a:-a[0]); print(len(A),'long frames. ms, copies sent, MB, ops held | frame ms, at | changes queued and their card copies: first, finer, moved, coarser')
for a in A[:int(sys.argv[2]) if len(sys.argv)>2 else 14]: print('%6.2f %6d %6.1f %6d | %6.1f %s | %-24s %s'%a)
M=np.array([a[:5] for a in A]); X=np.c_[M[:,1],M[:,2],np.ones(len(M))]; print('us a copy, a MB, fixed:',(np.linalg.lstsq(X,M[:,0],rcond=None)[0]*1000).round(1),' over 5 ms:',int((M[:,0]>5).sum()))
print('all long frames: changes',np.sum([a[6] for a in A],0),'card copies',np.sum([a[7] for a in A],0),'of',int(M[:,1].sum()),'copies sent')
