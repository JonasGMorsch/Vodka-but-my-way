"""12/25: are our hot functions named in an exe's symbols as in the profile? A name holds the crate's hash and the number of its impl
block (Ms1g_): if either moved since the profile was made, the compiler finds no counts for it, without a word.
usage: pgo_names.py <profile names .txt> <pdb> [<pdb> ...]"""
import sys,re,os
want=[b'5State4bind',b'5State5stand',b'5State10list_entry',b'5State24promoted_table_view_slot',b'5State20promoted_bundle_slot',b'5State12stage_lists',b'5State24execute_indirect_resolved',b'5State13run_heap_pass']
rx=re.compile(rb'_RNvM(s[0-9a-zA-Z]*_)?NtCs([0-9A-Za-z]+)_8larp_gpu4drawNtB[0-9a-zA-Z]*_(5State[0-9]+[a-z_]+)')
def names(b):
    r={}
    for m in rx.finditer(b): r.setdefault(m.group(3),set()).add((m.group(1),m.group(2)))
    return r
P=names(open(sys.argv[1],'rb').read())
def show(t,N):
    print(t); 
    for w in want:
        k=next((x for x in N if x.startswith(w)),None)
        if k: print('   ',w.decode()[6:].ljust(32),' '.join(sorted('%s %s'%((a or b'').decode(),h.decode()) for a,h in N[k])), 'MATCH' if N[k]&P.get(k,set()) else 'no counts')
show('profile',P)
for f in sys.argv[2:]: show(f,names(open(f,'rb').read()))
