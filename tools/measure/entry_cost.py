"""Time each hot function of ours spends in its entry (up to its unwind table's prologue end + 24 bytes) and in returning (12/25). usage: entry_cost.py <exe> <fps> <dump>"""
import sys
src=open('@WORK@/victory-cache/scripts/hot_code.py',encoding='utf-8').read().split("if not w:")[0]
sys.argv=sys.argv[:4]; exec(src)
out=[]
for f in top[:260]:
    x=off(next((g[2] for g in [Rf[bisect.bisect_right(S0,f)-1]] if g[0]==f),0)) if f in S0 else None
    if x is None: continue
    pe_=d[x+1]; n=sum(c for r,c in at[f].items() if f<=r<=f+pe_+24); out.append((n*u,H[f]*u,pe_,name.get(f,'?')))
out.sort(reverse=True); print('entry in all: %.1f ms a frame of %.1f'%(sum(z[0] for z in out),sum(H.values())*u))
for z in out[:32]: print('  %5.2f of %5.2f  (%3d bytes)  %s'%(z[0],z[1],z[2],z[3][:104]))
