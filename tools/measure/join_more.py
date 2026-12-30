"""12/27: adds the forms of one .runs file to another. usage: join_more.py <into.runs> <from.runs>"""
import sys,struct
def rd(p):
    b=open(p,'rb').read(); n=struct.unpack_from('<I',b,8)[0]; R={}
    for i in range(n):
        h,at,c,e,row,_=struct.unpack_from('<QQIIII',b,16+32*i); R[h]=(c,e,row,b[at:at+c+12*e])
    return R
A=rd(sys.argv[1]); B=rd(sys.argv[2]); n=len(A); A.update(B); at=16+32*len(A); H=[]; D=[]; k=0
for h in sorted(A): c,e,row,b=A[h]; H.append(struct.pack('<QQIIII',h,at+k,c,e,row,0)); D.append(b); k+=len(b)
open(sys.argv[1],'wb').write(b'RUNS1\0\0\0'+struct.pack('<II',len(A),0)+b''.join(H)+b''.join(D)); print(n,'+',len(B),'->',len(A))
