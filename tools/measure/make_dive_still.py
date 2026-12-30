"""Makes the route dive-still (camera stands over the noisy sea floor) and the row v8dlv (v8bd4 with switches from victory-cache/live-dive.txt). 12/27"""
import re
B='@WORK@/GTA6/PrivateBuildV6/'
o=open(B+'virage/virage-v0.7.3.post1-win-x64/tracks/zones/dive-still.toml','w'); o.write('# 12/27: stands still over the sea floor that is noisy in direct drawing.\n[route]\nmotion = "camera"\n\n[[passes]]\nname = "dive"\nhour = 13\nweather = "overcast"\n\n[path]\nsamples = [\n')
for i in range(601): o.write('    [%.3f, -1500.000, %.4f, -13.000, -45.000, 180.000],\n'%(i/10,-5793-0.002*i))
o.write(']\n'); o.close()
p=B+'bin/ab_interleave.ps1'; raw=open(p,'rb').read(); bom=raw[:3]==b'\xef\xbb\xbf'; s=raw.decode('utf-8-sig')
l=[x for x in s.split('\n') if re.match(r'\s*v8bd4\s*=',x)][0]
n=l.replace('v8bd4 ','v8dlv ',1).replace("'LARP_CACHE_GC=0;","'LARP_PC_LIVE=@WORK@\\victory-cache\\live-dive.txt;LARP_CACHE_GC=0;",1)
if 'v8dlv ' not in s: open(p,'wb').write((b'\xef\xbb\xbf' if bom else b'')+s.replace(l,l+'\n'+n,1).encode())
print(n[:170])
