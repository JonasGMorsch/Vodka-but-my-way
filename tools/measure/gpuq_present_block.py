"""How long the submitting thread sits inside XeSS-FG's Present (12/23). usage: py -3.11 -I gpuq_present_block.py <dump> <compute ctx suffix> <order fence suffix>
From xefg.rs order_after (compute queue told to wait for the frame) to interpolation_done (the signal right after Present returns)."""
import sys
f,ctx,fence=sys.argv[1:4]; w={};s={}
for l in open(f,encoding='utf-8',errors='replace'):
    if 'DxgKrnl/QueuePacket/win:Start' not in l[:60] or fence not in l: continue
    p=[x.strip() for x in l.split(',')]
    if not p[9].endswith(ctx): continue
    if '[' in l: s[int(p[14].strip('[]'))]=int(p[1])
    else: w[int(p[13])]=int(p[1])
d=sorted((s[v+1]-t)/1e3 for v,t in w.items() if v+1 in s)
q=lambda p:d[int(len(d)*p)]
print(len(d),'presents; thread held p5 %.1f p25 %.1f p50 %.1f p75 %.1f p95 %.1f ms, mean %.1f'%(q(.05),q(.25),q(.5),q(.75),q(.95),sum(d)/len(d)))
