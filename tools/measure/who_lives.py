"""12/26: at an instruction of a compiled program: every register alive, who wrote it and who reads it next. who_lives.py <file.bin> <instruction number> [least distance]"""
import sys; sys.path.insert(0,'@WORK@/victory-cache/scripts'); import live_isa as L
I=L.load(sys.argv[1]); R,suc,live=L.analyse(I); i=int(sys.argv[2]); least=int(sys.argv[3]) if len(sys.argv)>3 else 60; o=[]
for v in range(256):
    if live[i]>>v&1:
        n=next((k for k in range(i,len(I)) if v in R[k][0]),None); p=next((k for k in range(i-1,-1,-1) if v in R[k][1]),None)
        o.append(((n if n is not None else 99999)-i,v,p,n))
t=lambda k:'-' if k is None else '%d %s'%(k,(I[k][1]+' '+I[k][2])[:58])
print(len(o),'alive')
for d,v,p,n in sorted(o,reverse=True):
    if d>=least: print(f'v{v:<3} +{d:<5} from {t(p):<66} next {t(n)}')
