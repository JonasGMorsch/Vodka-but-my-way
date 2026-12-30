import re,json,glob,collections,sys
rd=lambda p:open(p,encoding='utf-8-sig',errors='replace').read()
F=re.compile(r'\bLARP_[A-Z0-9_]+\b'); G='@WORK@/GTA6/'
rows=collections.Counter(f for l in rd(G+'PrivateBuildV6/bin/ab_interleave.ps1').splitlines() if '= @(' in l for f in set(re.findall(r'(LARP_[A-Z0-9_]+)=',l)))
logt=rd('@WORK@/runners/RUN_LOG.md').splitlines(); log=collections.defaultdict(list)
for l in logt:
    for f in set(F.findall(l)): log[f].append(l)
src={p:rd(p).splitlines() for p in glob.glob('crates/**/src/**/*.rs',recursive=True)+glob.glob('apps/**/*.rs',recursive=True) if 'manifest.rs' not in p and '/tests' not in p}
where=collections.defaultdict(list)
for p,L in src.items():
    for i,l in enumerate(L):
        for f in set(F.findall(l)): where[f].append((p,i))
D=set().union(*[set(F.findall(rd(p))) for p in glob.glob('docs/improvement-loop/*.md')])|set(F.findall(rd('scripts/improve/candidates.json')))
skip=re.compile(r'_(LOG|LOG_AT|DUMP|FILE|DIR|PATH|LABELS|SAID|SPANS|SHEET|LISTS|CHECK|VERIFY|STATS|CENSUS|SAVE|LOOK|TRACE_MS)$|RENDER_TIMES|LABELS_FILE|_PROF$|LARP_(LOG|AB|RT|CORES|RESOLUTION|FRAME_RATE|DRAW_SCALE|HITCH_MS|LOG_HITCH_DETAIL|PERF_OVERLAY|PC_LIVE|D3D12_DRED|JOBS_\w+|SHADER_REPLACE)$')
T=[f for f in set(rows)|{k for k,v in log.items() if len(v)>=2} if f in where and f not in D and not skip.search(f)]
if __name__=='__main__':
    print(len(T))
    for f in sorted(T):
        best=''
        for p,i in where[f]:
            l=src[p][i]
            if '//' in l and len(l.strip())>len(best) : 
                c=' '.join(x.strip().lstrip('/!').strip() for x in src[p][max(0,i-1):i+3] if x.strip().startswith('//')); best=max(best,c,key=len)
        code=next((' '.join(x.strip() for x in src[p][i:i+2]) for p,i in where[f] if re.search(r'"%s"'%f,src[p][i]) and '//' not in src[p][i].split('"')[0]),'')
        n=max(log[f],key=lambda l:len(re.findall(r'\d',l[max(0,l.find(f)-200):l.find(f)+260])),default=''); k=n.find(f)
        print('##',f,rows[f],len(log[f]),'\n D:',best[:330],'\n C:',code[:170],'\n L:',n[max(0,k-130):k+230].strip() if k>=0 else '')
