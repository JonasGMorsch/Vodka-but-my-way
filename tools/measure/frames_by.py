"""12/27: from the file of single frames of a session: each lap's median frame, work of the graphics queue, pauses. Laps are cut by the live switch's times in the log.
usage: frames_by.py <victory.txt> <frames.txt> <switch>"""
import sys,re,numpy as np,collections as C
F=[];W=C.defaultdict(float)
for l in open(sys.argv[2],errors='replace'):
    p=l.split()
    if l[0]=='F': F.append((int(p[1]),float(p[2]),float(p[3]),float(p[4])))
    elif l[0]=='W': W[int(p[1])]+=float(p[2])
print(len(F),'frames; queue 1 (beside) ms median',np.median([f[3] for f in F]))
