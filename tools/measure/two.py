"""Two packs side by side: ms a frame of the given functions, own or with all below, and the whole by module (12/26). usage: two.py <a.pkl> <fps a> <b.pkl> <fps b>"""
import pickle,re,sys,collections as Co
W=[('small_cuts::alloc(_own)?$|take_block',0),('Sent::forget$',0),('heapfeed::written_all$',1),('heapfeed::written$',1),('TableSnapshot::capture$',1),('read_records_handles_uninit$',1),('State::list_entry_new$',1),('State::stand$',1),('draw::readable$',1),('State::stage_lists$',1),('promoted_bundle_slot$',1),('State::bind$',1),('execute_indirect',1),('drawpacket_built$',1),('set_table_noted_count$',1)]
def one(a):
    p,f=a
    D=pickle.load(open(p,'rb')); F,st,cs=D['F'],D['st'],D['cs']; u=1/((max(c[0] for c in cs)-min(c[0] for c in cs))/1e6*float(f)); G=[re.sub(r'<.*','',x.split('!',1)[-1]) for x in F]; M=[x.split('!',1)[0][:22] for x in F]
    M=['title' if 'larp-image' in x or '!0x' in F[i] and 'nknown' in x else x for i,x in enumerate(M)]; H=[[bool(re.search(w,g)) for w,_ in W] for g in G]; o=Co.Counter(); m=Co.Counter(); n=0
    for k in D['sm']:
        v=st.get(k)
        if not v: continue
        n+=1; m[M[v[0]]]+=1
        for i,(w,inc) in enumerate(W):
            if any(H[x][i] for x in v) if inc else H[v[0]][i]: o[i]+=1
    return u,o,m,n
if __name__=='__main__':
    from multiprocessing import Pool   # a core for each trace
    with Pool(2) as P: R=P.map(one,((sys.argv[1],sys.argv[2]),(sys.argv[3],sys.argv[4])))
    (u,o,m,n),(U,O,MM,N)=R; print('%-44s %8.1f %8.1f'%('all',n*u,N*U))
    for k,_ in (m+MM).most_common(9): print('%-44s %8.1f %8.1f'%(k,m[k]*u,MM[k]*U))
    print('--'); 
    for i,(w,inc) in enumerate(W): print('%-44s %8.2f %8.2f %+7.2f'%(w[:36]+(' (all)' if inc else ' (own)'),o[i]*u,O[i]*U,O[i]*U-o[i]*u))
