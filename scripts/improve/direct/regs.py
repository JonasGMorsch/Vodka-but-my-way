"""Reads the programs of a pack of the Radeon native renderer (HUSTLER2). SPDX-License-Identifier: GPL-3.0-or-later"""
import struct
def rows(pack):
    f=open(pack,'rb'); h=f.read(16); assert h[:8]==b'HUSTLER2'; n=struct.unpack_from('<I',h,8)[0]; t=f.read(56*n); R={}
    for i in range(n):
        r=t[56*i:56*i+56]; R[(struct.unpack_from('<Q',r)[0],r[8],r[9])]=(struct.unpack_from('<Q',r,16)[0],struct.unpack_from('<I',r,12)[0],struct.unpack_from('<I',r,48)[0])
    return f,R
def code(f,row): f.seek(row[0]+row[2]); return f.read(row[1])
