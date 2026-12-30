# RAM of the whole PC during drives, from the sensor files. usage: ram_drives.py <name part>...
import sys,glob,os,csv,re,statistics as st
D='@WORK@/GTA6/PrivateBuildV6/logs'
for part in sys.argv[1:]:
    for f in sorted(glob.glob(f'{D}/ohm-*{part}*.csv'),key=os.path.getmtime):
        r=list(csv.reader(open(f,encoding='utf-8-sig',errors='replace')))
        h=r[0]
        try: u,v,w=(h.index(n) for n in('Total Memory|Memory Used|Data','Virtual Memory|Memory Used|Data','AMD Radeon RX 6800|GPU Package|Power'))
        except ValueError: continue
        rows=[x for x in r[1:] if len(x)==len(h) and x[u]]
        # the drive: the card is busy
        run=[x for x in rows if float(x[w] or 0)>90] or rows
        if not rows: continue
        a=[float(x[u]) for x in run]; b=[float(x[v]) for x in run]
        print(f"{os.path.basename(f)[4:-4]:22} {len(run):3} samples  in use {st.median(a):5.1f} GB (most {max(a):5.1f}), at the start {float(rows[0][u]):5.1f}, committed {st.median(b):5.1f}")
