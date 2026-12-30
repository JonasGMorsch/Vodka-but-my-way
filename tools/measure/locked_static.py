"""What locked (shared) writes cost in our exe (12/25): samples on each lock/xchg instruction and the one after it (they skid), by source line.
usage: locked.py <exe> <fps> <dump> [how many]"""
import sys
src=open('@WORK@/victory-cache/scripts/hot_code.py',encoding='utf-8').read().split("if not w:")[0].replace("most_common(400)","most_common(700)")
many=int(sys.argv[4]) if len(sys.argv)>4 else 45; sys.argv=sys.argv[:4]; exec(src)
import concurrent.futures as cf
def ends(f):
    # all pieces of the function (hot and split parts) with samples
    return sorted({(Rf[bisect.bisect_right(S0,r)-1][0],Rf[bisect.bisect_right(S0,r)-1][1]) for r in at[f] if bisect.bisect_right(S0,r)})
def one(f):
    out=[]
    for a,b in ends(f):
        t=subprocess.run([B+'llvm-objdump.exe','-d','--no-show-raw-insn','--x86-asm-syntax=intel','--start-address=%#x'%(a+IB),'--stop-address=%#x'%(b+IB),exe],capture_output=True,text=True).stdout
        L=[(int(m[1],16)-IB,m[2]) for m in re.finditer(r'^\s*([0-9a-f]+):\s+(.*)$',t,re.M)]
        for i,(x,s) in enumerate(L):
            if re.match(r'lock\b|xchg\s+\w+ ptr|xchg\s.*\[',s):
                j=i+1 if s.strip()=='lock' else i       # (the prefix stands on a line of its own)
                c=sum(at[f].get(L[n][0],0) for n in range(i,min(j+2,len(L))))
                if c: out.append((c,L[j][0] if j<len(L) else x,f,('lock ' if j>i else '')+L[min(j,len(L)-1)][1].replace('\t',' ')))
    return out
with cf.ThreadPoolExecutor(4) as e: A=[z for r in e.map(one,top) for z in r]
A=[z for z in A if "[rip" in z[3]]; A.sort(reverse=True); print('locked writes in all: %.2f ms a frame of %.1f'%(sum(z[0] for z in A)*u,sum(H.values())*u))
s=subprocess.run([B+'llvm-symbolizer.exe','--obj='+exe,'--inlines','--output-style=LLVM','--functions=none'],input='\n'.join(hex(z[1]+IB) for z in A[:many]),capture_output=True,text=True).stdout.strip().split('\n\n')
for z,t in zip(A,s): print('  %5.2f %-46s %-44s %s'%(z[0]*u,name.get(z[2],'?')[-46:],z[3][:44],' < '.join(re.sub(r'.*[\\/]','',q) for q in t.split('\n')[:5] if 'atomic.rs' not in q)[:120]))
