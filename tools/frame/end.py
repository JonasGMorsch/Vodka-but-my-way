import csv,datetime
r=list(csv.reader(open('@WORK@/GTA6/PrivateBuildV8/logs/v8-manual-20261228-153818-ohm.csv',encoding='utf-8-sig',errors='replace'))); H=r[0]
W=['D3D 3D','D3D Copy','CPU Total|Load','CPU Package|Power','GPU Core|Clock']+[h for h in H if 'GPU' in h and 'Power' in h][:2]; C=[next((i for i,x in enumerate(H) if w in x),None) for w in W]; print(W)
for q in r[-150:]:
    if len(q)<len(H)-1: continue
    v=[float(q[i]) if i is not None and q[i] else 0 for i in C]; print(datetime.datetime.fromtimestamp(int(float(q[0]))).strftime('%H:%M:%S'),[round(x) for x in v])
