"""Adds test settings to bin\\ab_interleave.ps1, refusing names already taken. (12/24)
usage: py -3.11 -I add_cfg.py <base setting> <new name> "<ENV=1;ENV2=0>" "<note>" [exe]"""
import re,sys
p='@WORK@/GTA6/PrivateBuildV6/bin/ab_interleave.ps1'; s=open(p,encoding='utf-8-sig',newline='').read()
b,n,env,note=sys.argv[1:5]; names={m.lower() for m in re.findall(r'^    (\w+)\s*=\s*@\(',s,re.M)}
if n.lower() in names: sys.exit('TAKEN: '+n)
z=[l for l in s.splitlines(keepends=True) if re.match(r'    %s\s*=\s*@\('%b,l)][0]
l=re.sub(r'^    \w+\s*=','    %-7s ='%n,z.split('   # ')[0].rstrip()); keys={e.split('=')[0] for e in env.split(';') if e}
m=re.search(r"(\$v7p, ')([^']*)(')",l); kept=[e for e in m[2].split(';') if e.split('=')[0] not in keys]
l=l[:m.start(2)]+';'.join([e for e in env.split(';') if e]+kept)+l[m.end(2):]
if len(sys.argv)>5: l=re.sub(r"larp-134-\w+\.exe",sys.argv[5],l,count=1)
s=s.replace(z,z+l+'   # 12/24: '+note+'\r\n',1); open(p,'w',encoding='utf-8-sig',newline='').write(s); print(l.strip()[:200])
