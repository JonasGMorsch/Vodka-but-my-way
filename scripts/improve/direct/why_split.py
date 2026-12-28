"""How the bindings of a program lie in a pack, for ps_reads.py. SPDX-License-Identifier: GPL-3.0-or-later"""
import struct
f=rows=None   # ps_reads.py fills these in
bind=None
def parse(b):
    p=[4+4]                 # tag, stage
    u=lambda: (struct.unpack_from('<I',b,p[0])[0],p.__setitem__(0,p[0]+4))[0]
    def by(): n=u(); r=b[p[0]:p[0]+n]; p[0]+=n; return list(r)
    def ro(w): n=u(); r=[struct.unpack_from('<%dI'%w,b,p[0]+4*w*i) for i in range(n)]; p[0]+=4*w*n; return r
    by(); words=ro(4); ro(4); ro(10); roots=[by(),by(),by()]; ro(5); halves=ro(2); [u(),u(),u()]; reads=ro(4); slots=ro(2); cb=ro(3); rs=ro(4); sr=ro(4); u(); sa=ro(4); ua=ro(4)
    return dict(words=words,roots=roots,reads=reads,slots=slots,cb=cb,rs=rs,sr=sr,sa=sa,ua=ua,halves=halves)
