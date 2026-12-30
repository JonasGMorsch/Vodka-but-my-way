import re,sys,statistics as st,datetime as dt
for r in sys.argv[1:]:
    rows=[]
    for l in open(rf'@WORK@\victory-cache\logs\{r}.err',encoding='utf-8',errors='replace'):
        l=re.sub(r'\x1b\[[0-9;]*m','',l)
        m=re.match(r'(\S+)Z .*?host: ([\d.]+) fps, ([\d.]+) ms/frame \(([\d.]+) preparing.*?([\d.]+) on the GPU.*?(\d+) draws/frame.*?\((\d+) being made\)',l)
        if m: rows.append((dt.datetime.fromisoformat(m[1][:26]),float(m[2]),float(m[4]),float(m[5]),int(m[6]),int(m[7]),float(m[3])))
    t0=rows[0][0]; t=lambda x:(x-t0).total_seconds()
    first=next((t(x[0]) for x in rows if x[4]>=2000),None)
    good=next((t(x[0]) for x in rows if x[4]>=2000 and x[1]>=15),None)
    last=[x for x in rows if x[4]>=2000 and t(x[0])>=t(rows[-1][0])-120]
    load=[x for x in rows if x[4]>=2000 and t(x[0])<(good or 0)]
    print(f'{r}: world at {first}s, >=15fps at {good}s, end {t(rows[-1][0]):.0f}s | last120s n={len(last)} fps med {st.median([x[1] for x in last]) if last else 0:.1f} min {min([x[1] for x in last],default=0):.1f} prep {st.median([x[2] for x in last]) if last else 0:.1f} gpu {st.median([x[3] for x in last]) if last else 0:.1f} draws {st.median([x[4] for x in last]) if last else 0:.0f} | loading worst ms/frame {max([x[6] for x in load],default=0):.0f}, being-made max {max([x[5] for x in rows])}')
    # Transit: from the first world frame (>=1000 draws) to arrival in prison
    # (first of 3 samples in a row at >=4000 draws); prison frames that dip
    # under 4000 later are not transit.
    w0=next((i for i,x in enumerate(rows) if x[4]>=1000),None)
    p0=next((i for i in range(w0 or 0,len(rows)-2) if all(rows[j][4]>=4000 for j in range(i,i+3))),len(rows)) if w0 is not None else len(rows)
    tr=[x for x in rows[w0:p0] if x[4]>=1000] if w0 is not None else []
    arrive=t(rows[p0][0]) if p0<len(rows) else None
    print(f'   transit (world->prison, >=1000 draws): n={len(tr)} fps med {st.median([x[1] for x in tr]) if tr else 0:.1f} min {min([x[1] for x in tr],default=0):.1f} | prison at {arrive}s ({(arrive-t(rows[w0][0])) if arrive and w0 is not None else 0:.0f}s after world) | worst frame {max([x[6] for x in rows if x[4]>=1000],default=0):.0f} ms')
