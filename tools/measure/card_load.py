"""Real fps and the card's load, clock and power over a drive, median from load.jsonl (12/25). usage: card_load.py <run dir> [...]"""
import sys,json,os,statistics as S
for r in sys.argv[1:]:
    L=[json.loads(l) for l in open(os.path.join(r,'load.jsonl'),encoding='utf-8-sig',errors='replace') if l.strip().startswith('{')]
    num={}
    def walk(p,x):
        if isinstance(x,dict):
            for k,v in x.items(): walk(p+'.'+k if p else k,v)
        elif isinstance(x,(int,float)) and not isinstance(x,bool): num.setdefault(p,[]).append(x)
    for d in L[len(L)//4:]: walk('',d)
    print(os.path.basename(r),len(L),{k:round(S.median(v),1) for k,v in num.items() if any(w in k.lower() for w in('gpu','3d','engine','copy','compute','card','vram'))})
