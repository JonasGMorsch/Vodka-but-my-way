"""12/25: do the profile's names of our hot functions carry the crate hash the build uses? usage: profdata_check.py <profile names .txt> <build .err log>"""
import sys,re,collections as C
p=open(sys.argv[1],encoding='utf-8',errors='replace').read(); e=open(sys.argv[2],encoding='utf-8',errors='replace').read()
h=lambda s:C.Counter(re.findall(r'Cs([0-9A-Za-z]+)_8larp_gpu',s)).most_common(2)
print('profile larp_gpu',h(p)); print('build   larp_gpu',h(e))
