"""What Windows' own threads did in a stacks_at_flight.ps1 trace: CPU by second, and the stacks of the busy seconds (12/24).
usage: xperf -i <label>-stk.etl -a dumper | py -3.11 -I sys_stacks.py <label>"""
import sys,re,collections as C,subprocess
D='@HOME@/AppData/Local/Temp/claude/s/283522513477/scratchpad/nt/'
EV=float(sys.argv[2]) if len(sys.argv)>2 else 1  # ms between samples
base=None; S={}; t0=0; sec=C.Counter(); st=C.defaultdict(list); mods=[]
for t in sys.stdin.buffer:
    t=t.decode('utf-8','replace'); h=t[:24]
    if 'SampledProfile' in h:
        q=[x.strip() for x in t.split(',')]
        if len(q)<7 or not q[1].isdigit(): continue
        x=int(q[1]); t0=t0 or x
        if q[2].startswith('System'): S[(q[1],q[3])]=((x-t0)//1000000,q[6]); sec[(x-t0)//1000000]+=1
    elif h.strip().startswith('Stack'):
        q=[x.strip() for x in t.split(',')]
        if len(q)>4 and (q[1],q[2]) in S: st[(q[1],q[2])].append(int(q[4],16))
    elif ('I-DCStart' in h or 'I-DCEnd' in h or 'I-Start' in h) and ('.sys"' in t or 'ntoskrnl' in t or '.dll"' in t):
        q=t.split(','); a=int(q[3],16)
        if a>>48==0xffff: mods.append((a,int(q[4],16),re.findall(r'([^\\"]+)"',q[-1])[-1] if '"' in q[-1] else '?'))
nt=next((a for a,b,n in mods if 'ntoskrnl' in n),0)
U=sorted({a for v in st.values() for a in v}); K=[a for a in U if any(n.startswith('ntoskrnl') and x<=a<y for x,y,n in mods)]
o=subprocess.run(['C:/Program Files/LLVM/bin/llvm-symbolizer.exe','--obj='+D+'ntoskrnl.exe','--relative-address','--no-inlines'],input='\n'.join(hex(a-nt) for a in K),capture_output=True,text=True).stdout
N=dict(zip(K,[z.split('\n')[0] for z in o.split('\n\n')]))
name=lambda a:N.get(a) or next((n+'+%x'%(a-x) for x,y,n in mods if x<=a<y),hex(a))
print(sys.argv[1],'System ms by second',[round(sec[i]*EV) for i in range(max(sec,default=0)+1)])
busy={i for i in sec if sec[i]*EV>700}; c=C.Counter()
for k,v in st.items():
    if S[k][0] in busy: c[' < '.join(name(a) for a in v[-9:])]+=1
for k,n in c.most_common(7): print('%6d %s'%(n,k[-520:]))
