"""The rounding between the steps of FSR's network in whole numbers. AMD's: to float, times a power of two, rounded to the nearest (a half to the even one), back,
held within -128..127, packed. Here, for x the sum, k the power: y = X + ((X >> k) & 1) with X = x + 2^(k-1) - 1, z = y << (8 - k) held within -32768..32767: the byte
above the lowest of z is the same number. (`prove()` runs both over every x of a range, for every k.) SPDX-License-Identifier: GPL-3.0-or-later"""
import re
from fractions import Fraction as F
def prove():
    import numpy as np
    x=np.arange(-(1<<22),1<<22,dtype=np.int64)
    for k in range(1,13):
        a=np.clip(np.rint(x.astype(np.float32)*np.float32(2.0**-k)).astype(np.int64),-128,127)
        X=x+(1<<(k-1))-1; y=X+((X>>k)&1); q=y<<(8-k) if k<=8 else y>>(k-8); z=np.clip(q,-32768,32767); assert (np.abs(q)<2**31).all()
        assert ((z>>8)==a).all(),k; assert ((np.clip(q,0,32767)>>8)==np.clip(np.rint(np.maximum(x,0).astype(np.float32)*np.float32(2.0**-k)),-128,127)).all(),k
        b=np.maximum(x,0); assert ((np.clip((b+(1<<(k-1))-1+((b>>k)&1))>>k,-128,127))==np.maximum(a,0)).all()
    return True
def fnum(s):
    import struct
    return F(struct.unpack('<d',struct.pack('<Q',int(s,16)))[0]) if s.startswith('0x') else F(float(s))
def rewrite(t,proven=False):
    """`proven`: the evaluator has been over the same program with its loops undone and found every range small enough; then a sum out of an array is one too."""
    pre,rest=t.split('define void',1); body,tail=rest.split('\n}',1); L=body.split('\n'); D={}; at={}
    for i,l in enumerate(L):
        m=re.match(r'\s+(%\S+) = (.*)',l)
        if m: D[m.group(1)]=re.sub(r'\s*;.*$','',m.group(2)); at[m.group(1)]=i
    use={}
    for i,l in enumerate(L):
        b=l.split(' = ',1)[1] if re.match(r'\s+%\S+ = ',l) else l
        for x in re.findall(r'%[\w.]+',b): use.setdefault(x,[]).append(i)
    name=lambda i:re.match(r'\s+(%\S+) = ',L[i]).group(1) if re.match(r'\s+(%\S+) = ',L[i]) else None
    B=lambda op,v:re.fullmatch(r'call i32 @dx\.op\.binary\.i32\(i32 %d, i32 (\S+), i32 (-?\d+)\)'%op,D.get(v,''))
    I=lambda op,v:re.fullmatch(op+r'( nuw| nsw| exact)* i32 (\S+), (\S+)',D.get(v,''))
    DOT=lambda v:re.fullmatch(r'call i32 @dx\.op\.dot4AddPacked\.i32\(i32 163, i32 (\S+), i32 (\S+), i32 (\S+)\)',D.get(v,''))
    new=[0]; ins={}; rep={}; said=dict(round=0,floats=0,relu=0,refused=[],dotted=0)
    def add(i,s,after=False): new[0]+=1; k='%%q%d'%new[0]; ins.setdefault(i+(0.5 if after else 0),[]).append('  %s = %s'%(k,s)); return k
    def linear(v,c=F(1)):
        """What a float is made of: whole numbers, each times so much."""
        d=D.get(v,'')
        m=re.fullmatch(r'fmul fast float (\S+), (\S+)',d)
        if m and m.group(2)[0]=='%': return None
        if m: return linear(m.group(1),c*fnum(m.group(2)))
        m=re.fullmatch(r'fadd fast float (\S+), (\S+)',d)
        if m and m.group(1)[0]=='%' and m.group(2)[0]=='%':
            a,b=linear(m.group(1),c),linear(m.group(2),c); return None if a is None or b is None else a+b
        m=re.fullmatch(r'sitofp i32 (\S+) to float',d)
        return [(m.group(1),c)] if m else None
    def most(v,deep=0):
        """The largest it can be, by its making (None: not known)."""
        m=DOT(v)
        if m: 
            w=[x for x in m.groups()[1:] if re.fullmatch(r'-?\d+',x)]; k=int(w[0])&0xffffffff if w else None
            a=most(m.group(1)); s=sum(abs((k>>8*j&255)-(256 if k>>8*j&128 else 0)) for j in range(4)) if w else 4*128
            return None if a is None else a+128*s
        if re.fullmatch(r'-?\d+',v): return abs(int(v))
        if D.get(v,'').startswith('load i32') and proven: return 1<<22
        if D.get(v,'').startswith('phi '): return 1<<22    # (36 dots at most, whole words of 127 on 128)
        if D.get(v,'').startswith('extractvalue'): return 1<<20     # (a starting value of the table: looked at, see `table()`)
        m=I('ashr',v)
        if m and m.group(3)=='24': return 128
        return None
    def byte(v):
        """v is one byte of a word, with its sign: the word, which."""
        m=I('ashr',v)
        if not m or m.group(3)!='24': return None
        s=I('shl',m.group(2)); 
        if s and s.group(3) in('8','16','24'): return s.group(2),(24-int(s.group(3)))//8
        return m.group(2),3
    for lo in list(D):
        m=B(37,lo)
        if not m or m.group(2)!='-128': continue
        hi=[name(i) for i in use.get(lo,[])]
        if len(hi)!=1 or not hi[0] or not B(38,hi[0]) or B(38,hi[0]).group(2)!='127': continue
        hi=hi[0]; src=m.group(1); relu=False; terms=None; k=None
        a=I('ashr',src)
        if a and a.group(3).isdigit():
            k=int(a.group(3)); s=I('add',a.group(2)); ok=False
            for p,q in ((s.group(2),s.group(3)),(s.group(3),s.group(2))) if s else ():
                e,o=I('add',p),I('and',q)
                if e and o and o.group(3)=='1' and e.group(3)==str((1<<(k-1))-1):
                    r=I('lshr',o.group(2)) or I('ashr',o.group(2))
                    if r and r.group(3)==str(k) and r.group(2)==e.group(2): ok=e.group(2)
            if not ok: said['refused'].append('shift '+src); continue
            x=ok; mm=B(37,x)
            if mm and mm.group(2)=='0': relu=True; x=mm.group(1)
            terms=[(x,0)]
        else:
            sel=re.fullmatch(r'select i1 (\S+), i32 (\S+), i32 0',D.get(src,'')); cond=None
            if sel: cond,src=sel.group(1),sel.group(2)
            c=re.fullmatch(r'fptosi float (\S+) to i32',D.get(src,'')); c=c and re.fullmatch(r'call float @dx\.op\.unary\.f32\(i32 26, float (\S+)\)',D.get(c.group(1),''))
            lin=c and linear(c.group(1))
            if not lin: said['refused'].append('float '+src); continue
            low=min(q for _,q in lin)
            if low>=1 or low.numerator!=1 or (low.denominator&(low.denominator-1)): said['refused'].append('scale %s'%[str(q) for _,q in lin]); continue
            k=low.denominator.bit_length()-1; terms=[]
            for v,q in lin:
                q/=low
                if q.denominator!=1 or q.numerator<=0 or q.numerator&(q.numerator-1): terms=None; break
                terms.append((v,q.numerator.bit_length()-1))
            if terms is None: said['refused'].append('scales'); continue
            if cond:      # out of the picture nothing is stored: what would have been is of no use
                todo=[hi]; fine=True; seen=set()
                while todo and fine:
                    for i in use.get(todo.pop(),[]):
                        n=name(i)
                        if n: 
                            if n in seen: continue
                            seen.add(n); todo.append(n); fine=re.match(r'(or|and|shl) i32',D[n]) is not None
                        else:
                            st=re.search(r'rawBufferStore\.i32\(i32 140, %dx\.types\.Handle \S+, i32 (\S+), i32 undef, i32 (\S+),',L[i]); fine=st is not None and re.fullmatch(r'select i1 %s, i32 \S+, i32 134217728'%re.escape(cond),D.get(st.group(1),'')) is not None and len(re.findall(r'i32 %',L[i]))==2
                        if not fine: break
                if not fine: said['refused'].append('stored'); continue
            said['floats']+=1
        if not 1<=k<=12: said['refused'].append('by %d'%k); continue
        big=[most(v) for v,_ in terms]
        if None in big or sum(b<<m for b,(_,m) in zip(big,terms))>=1<<23: said['refused'].append('range %s'%big); continue
        terms.sort(key=lambda q:-len(D[q[0]])); C=(1<<(k-1))-1; here=at[lo]
        main=[q for q in terms if DOT(q[0]) and q[1]==0 and len(use[q[0]])<=(4 if a else 1)]
        if main:
            x=main[0][0]; f=x
            while DOT(DOT(f).group(1)): f=DOT(f).group(1)
            m=DOT(f); s=m.group(1); s=str(int(s)+C) if s[0]!='%' else add(at[f],'add i32 %s, %d'%(s,C)) if C else s
            L[at[f]]=L[at[f]].replace('i32 163, i32 %s,'%m.group(1),'i32 163, i32 %s,'%s,1); X=x; others=[q for q in terms if q is not main[0]]
        else: X=add(here,'add i32 %s, %d'%(terms[0][0],C)) if terms[0][1]==0 else None; others=terms[1:]
        if X is None: said['refused'].append('no sum'); continue
        for v,m in others:
            w=byte(v)
            if w and m<=6: X=add(here,'call i32 @dx.op.dot4AddPacked.i32(i32 163, i32 %s, i32 %s, i32 %d)'%(X,w[0],((1<<m)<<8*w[1])-(1<<32 if (1<<m)<<8*w[1]>=1<<31 else 0))); said['dotted']+=1
            else: X=add(here,'add i32 %s, %s'%(X,add(here,'shl i32 %s, %d'%(v,m)) if m else v))
        bit=add(here,'and i32 %s, 1'%add(here,'lshr i32 %s, %d'%(X,k))); y=add(here,'add i32 %s, %s'%(X,bit)); z=add(here,'shl i32 %s, %d'%(y,8-k)) if k<8 else add(here,'ashr i32 %s, %d'%(y,k-8)) if k>8 else y
        z=add(here,'call i32 @dx.op.binary.i32(i32 37, i32 %s, i32 %d)'%(z,0 if relu else -32768)); z=add(here,'call i32 @dx.op.binary.i32(i32 38, i32 %s, i32 32767)'%z)
        said['round']+=1; said['relu']+=relu
        # Who takes the byte: a place in a word, straight from z.
        for i in use[hi]:
            n=name(i); d=D.get(n,'')
            if d=='and i32 %s, 255'%hi: L[i]='  %s = and i32 %s, 255'%(n,add(i,'lshr i32 %s, 8'%z))
            elif d=='shl i32 %s, 8'%hi and all(D.get(name(j) or '','')=='and i32 %s, 65280'%n for j in use[n]): L[i]='  %s = or i32 %s, 0'%(n,z)
            elif d=='shl i32 %s, 16'%hi: L[i]='  %s = shl i32 %s, 8'%(n,z)
            elif d=='shl i32 %s, 24'%hi: L[i]='  %s = and i32 %s, -16777216'%(n,add(i,'shl i32 %s, 16'%z))
            else: rep.setdefault(hi,z); 
            if d=='shl i32 %s, 16'%hi and not all(D.get(name(j) or '','')=='and i32 %s, 16711680'%n for j in use[n]): raise Exception('a byte that is not cut')
        if hi in rep: L[at[hi]]='  %s = ashr i32 %s, 8'%(hi,z)
    out=[]
    for i,l in enumerate(L): out+=ins.get(i,[])+[l]
    said['refused']=(len(said['refused']),said['refused'][:4]); return pre+'define void'+'\n'.join(out)+'\n}'+tail,said
if __name__=='__main__': print(prove())
