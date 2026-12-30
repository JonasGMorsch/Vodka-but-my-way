"""How long each residency_update of the engine ran (12/26). usage: residency_len.py <pack.pkl> [pack...]"""
import pickle,sys,collections as C
for p in sys.argv[1:]:
    D=pickle.load(open(p,'rb')); F,st=D['F'],D['st']; hit={i for i,f in enumerate(F) if 'textures::residency_update' in f}
    ev=sorted((x,t) for (t,x),s in st.items() if hit.intersection(s)); g=[]
    for x,t in ev:
        if g and g[-1][0]==x and t-g[-1][2]<2500: g[-1][2]=t; g[-1][3]+=1
        else: g.append([x,t,t,1])
    L=sorted(((b-a)/1e3,a/1e6,x,n) for x,a,b,n in g)[::-1]
    print(p.split('/')[-1],'all %.0f ms;'%sum(d for d,*_ in L),'longest',' '.join(f'{a:.3f}s:{d:.1f}ms/{n}' for d,a,x,n in L[:9]))
