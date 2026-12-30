"""12/27: puts the trial merge (cache/nm) into crates/hustler-pc of a tree: files ours took out stay out; files theirs took out and ours needs stay in."""
import os,shutil,sys,subprocess
N,T=sys.argv[1:3]; R='@WORK@/GTA6/PrivateBuildV8/source'
def tree(ref,p): return {l.split('\t')[1][len(p):] for l in subprocess.run(['git','-C',R,'ls-tree','-r',ref,p],capture_output=True,text=True).stdout.split('\n') if l}
b=tree('31bbf880','crates/hustler-pc/'); o=tree('v7/latest','crates/hustler-pc/'); t=tree('community/main','native/crates/hustler-pc/'); put=new=0
for f in sorted(o|t):
    if f in b and f not in o: continue            # ours took it out: the main program does it
    s,d=N+'/'+f,T+'/'+f
    if not os.path.exists(s): print('theirs took out, unchanged in ours: kept',f); continue
    if f not in b and f not in o: new+=1; print('new of theirs',f)
    os.makedirs(os.path.dirname(d),exist_ok=True); shutil.copyfile(s,d); put+=1
print(put,new)
