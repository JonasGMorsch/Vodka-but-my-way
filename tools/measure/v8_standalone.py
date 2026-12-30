"""12/27 (user): each build stands alone; only measuring tools are outside. Gives PrivateBuildV8 files of its own in place of links into V6 and Hustler's folder.
What is never written again is hard-linked (no space, no writes, stays when V6 goes); what is still added to is copied. Deletes nothing but the five folder links themselves."""
import os,shutil,sys,time,subprocess
from concurrent.futures import ThreadPoolExecutor
G='@WORK@/GTA6/'; V6=G+'PrivateBuildV6/'; V8=G+'PrivateBuildV8/'; C=V8+'cache/game/'; H='@WORK@/runners/hustler/run/own/'
n={'linked':0,'copied':0,'copied MB':0,'there':0}
def put(a,b,link):
    if os.path.exists(b): n['there']+=1; return
    if link: os.link(a,b); n['linked']+=1
    else: shutil.copy2(a,b); n['copied']+=1; n['copied MB']+=os.path.getsize(b)/2**20
def tree(a,b,link):
    t=time.time(); J=[]
    for r,ds,fs in os.walk(a):
        o=os.path.join(b,os.path.relpath(r,a)); os.makedirs(o,exist_ok=True)
        J+=[(os.path.join(r,f),os.path.join(o,f)) for f in fs]
    with ThreadPoolExecutor(16) as x: list(x.map(lambda p:put(*p,link(p[0])),J))
    print('%-28s %7d files %5.0f s'%(b[len(V8):],len(J),time.time()-t),flush=True)
def link(p):                                                # a junction (Python 3.11 has no isjunction)
    try: return bool(os.lstat(p).st_file_attributes & 0x400)
    except FileNotFoundError: return False
def game(): return 'larp-134' in subprocess.run(['tasklist'],capture_output=True,text=True).stdout
N=V8+'cache/new/'                                           # all is made here first: the game may start meanwhile and finds the links as they were
full=lambda f:f.endswith('.dat') and os.path.getsize(f)>=255*2**20
KINDS=(('images',lambda f:True),('shaders',lambda f:True),('pipelines/blobs',lambda f:True),('dstorage',full))
if 'swap' not in sys.argv:
    for d,rule in KINDS:
        if link(C+d): tree(V6+'cache/'+d,N+d,rule)
    if not os.path.isdir(C+'direct/pipelines'): tree(H+'cache',N+'direct',lambda f:False)
    print(n); sys.exit()
# swap: what was added since is brought too, then the links go and the folders take their place.
if game(): sys.exit('a game is open: not swapped')
def again(a,b):
    c=0
    for r_,_,fs in os.walk(a):
        for f in fs:
            x=os.path.join(r_,f); y=os.path.join(b,os.path.relpath(x,a))
            if os.path.exists(y) and os.path.samefile(x,y): continue
            if not os.path.exists(y) or (os.path.getsize(x),int(os.path.getmtime(x)))!=(os.path.getsize(y),int(os.path.getmtime(y))): os.makedirs(os.path.dirname(y),exist_ok=True); shutil.copy2(x,y); c+=1
    return c
for d,src in [(k,V6+'cache/'+k) for k,_ in KINDS]+[('direct',H+'cache')]:
    if not os.path.isdir(N+d): continue
    c=again(src,N+d)
    if link(C+d): os.rmdir(C+d)                             # takes the link away, never what it points to
    elif os.path.isdir(C+d) and not os.listdir(C+d): os.rmdir(C+d)
    assert not os.path.exists(C+d),d
    os.rename(N+d,C+d); print(d,'is V8\'s own now;',c,'files brought up to date')
sys.exit()
tree(V6+'bin/fsr',V8+'bin/fsr',lambda f:False); tree(V6+'bin/xess',V8+'bin/xess',lambda f:False)
os.makedirs(V8+'bin/direct',exist_ok=True)
for f in os.listdir(H+'pack/v7'):
    if f.startswith('v7k.'): put(H+'pack/v7/'+f,V8+'bin/direct/'+f,f=='v7k.pack')
tree(H+'cache',C+'direct',lambda f:False)
put(V6+'bin/wakelock.ps1',V8+'bin/wakelock.ps1',False); os.makedirs(V8+'logs',exist_ok=True)
print(n)
