"""12/27: a play session's sensors in a few lines (ohm csv beside the log). usage: play_now.py [csv] [last n samples]"""
import csv,sys,glob,os,statistics as st
f=sys.argv[1] if len(sys.argv)>1 and sys.argv[1]!='-' else max(glob.glob('@WORK@/GTA6/PrivateBuildV*/logs/v*-manual-*-ohm*.csv'),key=os.path.getmtime)
R=list(csv.reader(open(f,encoding='utf-8',errors='replace'))); h=R[0]; D=[r for r in R[1:] if len(r)==len(h)]
if len(sys.argv)>2: D=D[-int(sys.argv[2]):]
print(os.path.basename(f),len(D),'samples')
for k in ('GPU Package|Power','GPU Core|Load','D3D 3D|Load','D3D Compute','GPU Core|Clock','GPU Memory Used|','CPU Package|Power','CPU Total|Load','CPU Core Max|Load','Game|RAM private','GPU Hot Spot|Temp'):
    for i,n in enumerate(h):
        if k.lower() in n.lower():
            v=sorted(float(r[i]) for r in D if r[i])
            if v and v[-1]>0: print('%-46s mean %8.1f   5%% %8.1f   95%% %8.1f   max %8.1f'%(n.split('|',1)[-1][-46:] if '|' in n else n,st.mean(v),v[int(.05*(len(v)-1))],v[int(.95*(len(v)-1))],v[-1]))
