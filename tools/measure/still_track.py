"""12/27: a route that stops: the first 24 s of fast-drive-short with four stops of 10 s, at noon and at night. Writes tracks/zones/still-check.toml and prints the stops. usage: still_track.py"""
import re,json
Z='@WORK@/GTA6/PrivateBuildV6/virage/virage-v0.7.3.post1-win-x64/tracks/zones/'
S=[[float(x) for x in m[1].split(',')] for m in re.finditer(r'^\s*\[\s*(-?[\d.]+(?:\s*,\s*-?[\d.]+)+)\s*\]',open(Z+'fast-drive-short.toml').read(),re.M)]
stops=[1.0,8.0,16.0,24.0]; HOLD=10.0; out=[]; add=0; H=[]
for s in S:
    if s[0]>stops[-1]+1e-6: break
    out.append([s[0]+add]+s[1:])
    if any(abs(s[0]-t)<.049 for t in stops):
        H.append((round(s[0]+add,2),round(s[0]+add+HOLD,2)))
        for k in range(1,int(HOLD*10)+1): out.append([s[0]+add+k/10]+s[1:])
        add+=HOLD
p='\n\n'.join(f'[[passes]]\nname = "{n}"\nhour = {h}\nweather = "sunny"' for n,h in (('noon',12),('night',22)))
open(Z+'still-check.toml','w').write('# Stops of 10 s on the way of fast-drive-short, to look for flicker. 12/27.\n[route]\nmotion = "camera"\n\n'+p+'\n\n[path]\nsamples = [\n'+'\n'.join('    ['+', '.join('%.3f'%x for x in s)+'],' for s in out)+'\n]\n')
json.dump({'stops':H,'length':out[-1][0]},open('../logs/still-check.json','w')); print(H,out[-1][0],len(out))
