"""The charts of RESULTS.md, from the numbers in its tables. usage: make.py   (writes *.svg beside itself)"""
import os
HERE=os.path.dirname(os.path.abspath(__file__))
CSS='''<style>.s{fill:#fff}.a{fill:#191919}.b{fill:#666}.o{fill:#9b9b9b}.n{fill:#257de0}.g{stroke:#d9d9d9}text{font:14px system-ui,"Segoe UI",sans-serif}.t{font-size:17px;font-weight:600}.h{font-weight:600}
@media (prefers-color-scheme:dark){.s{fill:#191919}.a{fill:#efefef}.b{fill:#9c9c9c}.o{fill:#7d7d7d}.n{fill:#338ced}.g{stroke:#3a3a3a}}</style>'''
def chart(name,title,sub,panels,alt):
    W=860; X=250; R=70; sub=sub.split('\n'); y=78+20*(len(sub)-1); out=[]
    for head,unit,rows in panels:
        out.append(f'<text class="a h" x="24" y="{y}">{head}</text><text class="b" x="{X}" y="{y}">{unit}</text>'); y+=14; top=max(v for _,v,_ in rows); a=y
        for label,v,ours in rows:
            w=(W-X-R)*v/top; h=20
            out.append(f'<text class="{"a" if ours else "b"}" x="24" y="{y+15}">{label}</text><path class="{"n" if ours else "o"}" d="M{X},{y}h{w-4:.1f}a4,4 0 0 1 4,4v{h-8}a4,4 0 0 1 -4,4h-{w-4:.1f}z"/><text class="a" x="{X+w+8:.1f}" y="{y+15}">{v:g}</text>'); y+=h+6
        out.append(f'<line class="g" x1="{X}" x2="{X}" y1="{a-4}" y2="{y-2}"/>'); y+=30
    H=y-10
    open(f'{HERE}/{name}.svg','w',encoding='utf8',newline='\n').write(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {H}" width="{W}" height="{H}" role="img" aria-label="{alt}">{CSS}<rect class="s" width="{W}" height="{H}" rx="8"/><text class="a t" x="24" y="32">{title}</text>'+''.join(f'<text class="b" x="24" y="{52+20*i}">{l}</text>' for i,l in enumerate(sub))+''.join(out)+'</svg>\n')
R3=lambda a,b,c:[('Official 1.1.4',a,0),('Here, usual renderer',b,1),('Here, Radeon native renderer',c,1)]
chart('whole','The same drive, three ways','RX 6800, Xeon E5-2696 v3 held at 2.3 GHz, 30 December 2026\n1080p to 4K with FSR 4.1 performance. XeSS frame generation 2x: async here, not in the official release',[
 ('Real frames a second','more is better',R3(22.8,30.4,35.4)),('Presented frames a second','with XeSS 2x, every second one generated',R3(45.7,60.7,70.8)),('1% low','real fps, more is better',R3(13.7,24.9,30.2)),('0.1% low','real fps, more is better',R3(10.9,20.0,27.9))],
 'Real fps 22.8, 30.4 and 35.4; presented with XeSS 2x 45.7, 60.7 and 70.8; 1% low 13.7, 24.9 and 30.2; 0.1% low 10.9, 20.0 and 27.9')
chart('processor','What one frame costs the processor','All threads together, the same PC. Less is better',[
 ('To 3840x2160, by day','ms of processor time a frame',R3(561,461,342)),
 ('2560x1440, by night','ms of processor time a frame, usual renderer',[('1.1.3 built by us',615,0),('Here, no settings changed',480,1),('Here, with our settings',470,1)])],
 'To 4K: 561, 461 and 342 ms a frame. At 1440p: 615, 480 and 470 ms')
