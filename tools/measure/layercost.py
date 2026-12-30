import re,sys
B='@WORK@/GTA6/PrivateBuildV6/'; I=open(B+'logs/ab-interleave.txt','rb').read().replace(b'\0',b'').decode('utf-8','replace')
run=re.search(r'^%s.*?run=(\S+)'%re.escape(sys.argv[1]),I,re.M)[1]; tot={}; n=0
for l in open(B+'benchmarks/'+run+'/victory.log',encoding='utf-8',errors='replace'):
    m=re.search(r"card's time by what ran .*?graphics queue ([\d.]+) ms",l)
    if not m or not 24<float(m[1])<40: continue
    n+=1; tail=l.split('the heaviest as',1)[1].split('): ',1)[1]
    for name,ms in re.findall(r'([^;]+?) ([\d.]+) \([\d.]+, [\d.]+\)',tail): tot[name.strip()]=tot.get(name.strip(),0)+float(ms)
print(run,n,'blocks'); s=0
for k,v in sorted(tot.items(),key=lambda x:-x[1]):
    if n and (k.startswith('layer') or k.startswith('list')or k.startswith('between')): print('%6.3f %s'%(v/n,k)); 
print('---'); [print('%6.3f %s'%(v/n,k)) for k,v in sorted(tot.items(),key=lambda x:-x[1]) if not k.startswith(('layer','between'))][:0]
for k,v in [x for x in sorted(tot.items(),key=lambda x:-x[1]) if not x[0].startswith(('layer','between','list'))][:25]: print('%6.3f %s'%(v/n,k))
