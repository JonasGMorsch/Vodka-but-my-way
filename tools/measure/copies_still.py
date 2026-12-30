"""12/29: what is copied a frame, by cause, from the reports of a run (LARP_PC_RENDER_EVERY=<n>). usage: copies_still.py <victory.log> <frames between reports> [from-to report numbers]"""
import re,sys,statistics as S
P={'all copied':r'; (\d+) MiB copied, \d+ MiB not','not copied (the card had them)':r'MiB copied, (\d+) MiB not','at the making':r'copied, MiB: (\d+) at the making','small':r'(\d+) small,','of buffers the card writes':r'(\d+) of buffers the card writes','unlock: where the card wrote':r'(\d+) where the card wrote','unlock: somebody else wrote':r'(\d+) where somebody else wrote','unlock: new':r'where somebody else wrote, (\d+) new','counted lists, KiB':r'counted lists: (\d+) KiB went','unlocks':r'; (\d+) unlocks','made':r'buffers: (\d+) made'}
n=int(sys.argv[2]); T=[]
for l in open(sys.argv[1],encoding='utf8',errors='replace'):
    if 'PC renderer: buffers:' in l: T.append({k:int(m[1]) for k,p in P.items() if (m:=re.search(p,l))})
print(len(T),'reports')
a,b=map(int,sys.argv[3].split('-')) if len(sys.argv)>3 else (len(T)//4,3*len(T)//4)
for k in P:
    v=[(y[k]-x[k])/n for x,y in zip(T[a:b],T[a+1:b+1]) if k in x and k in y]
    if v: print('%-32s mean %8.3f median %8.3f  a frame'%(k,S.mean(v),S.median(v)))
