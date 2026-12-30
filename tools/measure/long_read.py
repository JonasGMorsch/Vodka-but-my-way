"""Frames of 50 ms and more in a flight, by what our renderer was at (12/30). usage: py -3.11 -I long_read.py <victory.log> [...]   From the lines "frame N took X ms ... all threads together:" of the log (the longest of each few seconds); needs LARP_LOG=info."""
import re,sys,collections as C
for f in sys.argv[1:]:
    S=C.Counter();n=0;seen=set();ms=0
    for l in open(f,encoding='utf-8',errors='replace'):
        for m in re.finditer(r'frame (\d+) took ([\d.]+) ms and was over at [\d:.]+(?:; meanwhile, all threads together: ([^|]*?))(?= frame \d+ took|$|; \d+ of \d+ MiB)',l):
            k,t=int(m[1]),float(m[2])
            if k<1500 or t<50 or k in seen: continue
            seen.add(k); n+=1; ms+=t
            for a,b in re.findall(r"([a-zA-Z' ]+?) ([\d.]+) ms \(\d+\)",m[3] or ''): S[a.strip(' ,')]+=float(b)
    print(f.replace('\\','/').split('/')[-2][-8:],n,'long frames, %.0f ms;'%ms,', '.join('%s %.0f'%(a,b) for a,b in S.most_common(6)))
