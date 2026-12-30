"""The address the title's image had in the newest runs (it moves at each start of Windows); TBASE=<hex> for an older trace."""
import os,glob,re
def base():
    if os.environ.get('TBASE'): return int(os.environ['TBASE'],16)
    for p in sorted(glob.glob('@WORK@/GTA6/PrivateBuildV6/benchmarks/*/victory.log'),reverse=True)[:9]:
        m=re.search(rb"title's image .*?base=0x([0-9a-f]+)",open(p,'rb').read(4<<20))
        if m: return int(m[1],16)
    raise SystemExit('no image address in the newest logs: set TBASE')
