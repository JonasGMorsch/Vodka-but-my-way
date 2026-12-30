"""The card's watts and clock in a sensors file of the loop, by 15 s (12/30). usage: py -3.11 -I gpu_now.py <sensors csv> [...]"""
import sys,csv,re
for f in sys.argv[1:]:
    R=list(csv.reader(open(f,encoding='utf-8-sig'))); h=R[0]; pick=lambda p:next((i for i,x in enumerate(h) if re.search(p,x)),None)
    c={'W':pick(r'GPU (Package|Core|Power)\|Power'),'MHz':pick(r'GPU Core\|Clock'),'mem MHz':pick(r'GPU Memory\|Clock'),'load':pick(r'GPU Core\|Load'),'mV':pick(r'GPU Core\|Voltage'),'hot C':pick(r'GPU Hot ?Spot\|Temp')}
    B={}
    for r in R[1:]:
        if len(r)!=len(h): continue
        k=int(float(r[0])/1e7//15); B.setdefault(k,[]).append(r)
    print('==',f.replace('\\','/').split('/')[-1],{k:h[i] for k,i in c.items() if i is not None}); k0=min(B)
    for k in sorted(B):
        g=lambda i:[float(r[i]) for r in B[k] if i is not None and r[i]]
        print('%4d s '%((k-k0)*15),'  '.join('%s %.0f (most %.0f)'%(n,sum(g(i))/len(g(i)),max(g(i))) for n,i in c.items() if g(i)))
