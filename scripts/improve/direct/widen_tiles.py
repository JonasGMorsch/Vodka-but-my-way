"""Striped shadows in the Radeon native renderer, cured: the programs of a pack that read the lighting's tile list in the game's own layout (column in 8 bits, row from bit 8) are made to
read the wide one (column in 9 bits, row from bit 9), which `shaders/replace/b8f3f7979d6bbc50` writes. A pack of ours has its writer from `shaders/replace` and these 14 readers,
all of them trace rays, from another maker: with both layouts in one pack every second row of tiles got no light. The layout is explained in `crates/larp-shader/src/wide_tiles.rs`.
usage: widen_tiles.py <pack> <out folder>     then LARP_PC_RENDER_SWAP=<out folder>
Three instructions a program; the rest stays as it is. A program without exactly one such place is refused. SPDX-License-Identifier: GPL-3.0-or-later"""
import os,re,sys
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__))); import dxasm,regs
NAMES='1250dc0656b3c091 17829ac71aab4e8d 221925bf9ed4e06e 22f3f0f74693bff9 534b3645dd344ab2 693d1d787d4a22eb 7ec122fc9eedf367 813783478ebb80e6 a1b20bc47e3c9597 a41f0b553a07e79d afeea48bbb9913ad e8c962358d862e3f fb515ca95d694c18 ffd9788ba9fec033'.split()
def widen(t):
    A=dict((m[2],m[0]) for m in re.finditer(r'^  (%\d+) = and i32 (%\d+), 255\b.*$',t,re.M))
    B=dict((m[2],m[0]) for m in re.finditer(r'^  (%\d+) = call i32 @dx\.op\.tertiary\.i32\(i32 52, i32 8, i32 8, i32 (%\d+)\).*$',t,re.M))
    D=dict((m[2],m[0]) for m in re.finditer(r'^  (%\d+) = lshr i32 (%\d+), 16\b.*$',t,re.M))
    D.update((m[2],m[0]) for m in re.finditer(r'^  (%\d+) = call i32 @dx\.op\.tertiary\.i32\(i32 52, i32 16, i32 16, i32 (%\d+)\).*$',t,re.M))
    both=[v for v in A if v in B and v in D]
    if len(both)!=1: return None,'%d places (and %d, y %d, kind %d)'%(len(both),len(A),len(B),len(D))
    v=both[0]
    for l in (A[v],B[v],D[v]):
        if t.count(l+'\n')!=1: return None,'a line twice'
    t=t.replace(A[v],A[v].replace(v+', 255',v+', 511')).replace(B[v],B[v].replace('i32 8, i32 8,','i32 8, i32 9,'))
    n=D[v].split(' = ')[0].strip(); t=t.replace(D[v],D[v].replace(n+' = ','%tile_kind = ',1)+'\n  '+n+' = or i32 %tile_kind, 1')
    return t,v
def main(pack,out):
    os.makedirs(out,exist_ok=True); f,R=regs.rows(pack); bad=0
    for h in NAMES:
        k=(int(h,16),3,0); p=os.path.join(out,h+'.compute')
        if k not in R: print(h,'is not in the pack'); bad+=1; continue
        open(p+'.was','wb').write(regs.code(f,R[k])); t=dxasm.text(p+'.was'); os.remove(p+'.was'); n,why=widen(t)
        if n is None: print(h,'refused:',why); bad+=1; continue
        open(p+'.dxil','wb').write(dxasm.sign(dxasm.assemble(n))); f.seek(R[k][0]); open(p+'.bindings','wb').write(f.read(R[k][2])); print(h,'made')
    print(len(NAMES)-bad,'of',len(NAMES),'made'); return bad
if __name__=='__main__': sys.exit(1 if main(*sys.argv[1:3]) else 0)
