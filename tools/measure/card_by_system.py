"""The card's time of a timed direct lap by the game's own systems (12/26). usage: card_by_system.py <run> [last n reports=8]   (needs shader-names.txt)"""
import re,sys,collections as C
N={l.split()[0]:l.split(None,2)[2].strip() for l in open('@WORK@/victory-cache/shader-names.txt') if len(l.split())>2}
s=open('@WORK@/GTA6/PrivateBuildV6/benchmarks/'+sys.argv[1]+'/victory.log',encoding='utf-8',errors='replace').read()
r=re.findall(r"the card's time per frame over 300 frames.*",s)[-int(sys.argv[2] if len(sys.argv)>2 else 8):]
R=[('Irradiance cache (GI)',r'IrradianceCache|SkyRadiance|ComputeAverageRadiance'),('Screen probes (GI)',r'ScreenProbes|FinalGather|Primary_|VirtualTable'),('Ray tracing, reflections and shared',r'Raytrac|RayBin|ShaderBin|RayTiles|GatherAlphaVBuffer|RTShadow|RTDistant|TraceShadow|Raytraced'),
('Culling for draws',r'BatchCull|Meshlet|PackInstances|Cull|AllocBatch|InitArgs|Prop_|Tree_'),('Clouds, fog, volumes',r'Cloud|Fog|Volum|Density|Diffusion|Raymarch|SkyView|WindField|Precision|ProjectionIteration|Advect|Divergence|Transmission'),
('Lights and materials',r'Gather_Classified|Classified|LightLoop|Cluster|Material|ShadeAlpha|Deferred|Decal|Shadow'),('Water',r'FFT|Water|Ocean'),('Picture (bloom, exposure, depth copies)',r'Bloom|Histogram|Luminance|Depth|Tiling|Disocclusion|HBO|Refraction|Compos'),('Particles, skin, geometry',r'Particle|ptfx|Skin|Blend|Hair|Unpack|Normals')]
T=C.Counter(); P=C.defaultdict(C.Counter); W=0
for l in r:
    W+=float(re.search(r'worked ([\d.]+) ms',l)[1])/len(r)
    for ms,x,k in re.findall(r'\| ([\d.]+) ms \(([\d.]+)x\) ([^|]+)',l):
        k=k.strip(); ms=float(ms)/len(r)
        if k.startswith('cs='): n=N.get(k[3:19],'?'); g=next((a for a,b in R if re.search(b,n)),'Other compute')
        elif k.startswith('draws'): n=k; g='Draws: '+('shadow maps and depth alone' if re.search(r'to \[(tex\d+:Depth ?)*\]$',k) else 'G-buffer' if k.count('Target')>=3 else 'the rest')
        else: n=k; g='Ours: '+k
        T[g]+=ms; P[g][n]+=ms
    m=re.search(r'([\d.]+) ms of it in (\d+) kinds more',l); T['too small to be named']+=float(m[1])/len(r) if m else 0
print(f'{len(r)} reports, the graphics queue worked {W:.2f} ms a frame'); 
for g,ms in T.most_common(): print(f'{ms:6.2f}  {g:42s} '+', '.join(f'{re.sub("_[0-9a-f]{8}$","",n)[:44]} {v:.2f}' for n,v in P[g].most_common(4) if not g.startswith(('Draws','Ours'))))
