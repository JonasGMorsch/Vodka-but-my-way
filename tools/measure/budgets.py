"""12/28: what the engine has streamed in of each kind against its budget, of the running game (reading only). usage: budgets.py [times] [seconds between]
Kind 0: textures (the engine keeps 200 MiB of the budget back and makes nothing finer while less than 50 are left)."""
import sys,time,struct
sys.path.insert(0,'@HOME@/AppData/Local/Temp/claude/s/282039975234/scratchpad'); a=sys.argv; N=int(a[1]) if len(a)>1 else 1; S=float(a[2]) if len(a)>2 else 2; sys.argv=['x']
import menu as m
g=lambda r,n: struct.unpack('<%dQ'%n,m.rd(m.B+r,8*n))
print('pool of',g(0x71BF980,1)[0]>>20,'MiB, budget',g(0x9C3E060,1)[0]>>20)
for i in range(N):
    s,u=g(0x98D26E0,10),g(0x9C3E120,10); print('used %4d, at most %4d | '%(g(0x98D26D8,1)[0]>>20,g(0x75DDB98,1)[0]>>20)+'  '.join('%d: %d/%d'%(k,x>>20,y>>20) for k,(x,y) in enumerate(zip(u,s)))+' | size %.3f'%struct.unpack('<f',m.rd(m.B+0x7129384,4))[0],flush=True); time.sleep(S)
