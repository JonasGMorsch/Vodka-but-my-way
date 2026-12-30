"""12/26: is a program's code in a pack the plain translation (another pack's)? pack_same.py <packA> <packB> <name pattern>"""
import sys,re,hashlib; sys.path.insert(0,'@WORK@/victory-cache/scripts'); import regs
A,B,pat=sys.argv[1:4]; N={int(l.split()[0],16):l.split()[2] for l in open('@WORK@/victory-cache/shader-names.txt') if len(l.split())>2}
fa,ra=regs.rows(A); fb,rb=regs.rows(B); q=[]
for k in sorted(ra):
    n=N.get(k[0],'')
    if re.search(pat,n,re.I) and k[2]==0:
        a=regs.code(fa,ra[k]); b=regs.code(fb,rb[k]) if k in rb else None
        q.append('%016x stage %d %-60s %s'%(k[0],k[1],n,'missing in B' if b is None else 'same' if a==b else 'DIFFERENT %d against %d bytes'%(len(a),len(b))))
print('\n'.join(q))
