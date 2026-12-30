"""What the long pictures of a play session were made of (12/30). usage: py -3.11 -I stops_read.py <log> [...]   From the lines "the picture stood still": the first cause named is the largest."""
import re,sys,collections as C
for f in sys.argv[1:]:
    N=C.Counter();M=C.Counter();n=0;t=0
    for l in open(f,encoding='utf-8',errors='replace'):
        m=re.search(r'stood still: frame (\d+) took ([\d.]+) ms.*?all threads together: (.*)',l)
        if not m or int(m[1])<1500: continue          # (not the loading at the start)
        n+=1; ms=float(m[2]); t+=ms; a=re.match(r'(.+?) ([\d.]+) ms \((\d+)\)',m[3])
        if a: N[a[1]]+=1; M[a[1]]+=ms
    print('==',f.replace('\\','/').split('/')[-1],n,'stops, %.1f s in all'%(t/1000)); [print('   %3d times, %5.1f s: %s'%(N[k],M[k]/1000,k)) for k,_ in M.most_common(7)]
