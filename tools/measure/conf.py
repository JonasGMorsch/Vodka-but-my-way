"""12/27: clashes of a merge. conf.py show <file> [n]  |  conf.py size <file>...  |  conf.py take <file> n=ours|theirs|both|both-rev ...   (HEAD = ours = first side)"""
import sys,re
P=re.compile(r'^<<<<<<< [^\n]*\n(.*?)^=======\n(.*?)^>>>>>>> [^\n]*\n',re.S|re.M)
rd=lambda f:open(f,encoding='utf-8',newline='').read()
if sys.argv[1]=='size':
    for f in sys.argv[2:]:
        s=rd(f); print(f,' '.join('%d:%d/%d'%(i,m[1].count('\n'),m[2].count('\n')) for i,m in enumerate(P.finditer(s),1)))
elif sys.argv[1]=='show':
    s=rd(sys.argv[2]); w=[int(x) for x in sys.argv[3:]]
    for i,m in enumerate(P.finditer(s),1):
        if w and i not in w: continue
        b=s[:m.start()].split('\n')[-5:-1]; a=s[m.end():].split('\n')[:3]
        print('#### %d line %d'%(i,s.count('\n',0,m.start())+1)); print('\n'.join('    '+x[:170] for x in b)); print('\n'.join('H   '+x[:200] for x in m[1].rstrip('\n').split('\n'))); print('----'); print('\n'.join('V7  '+x[:200] for x in m[2].rstrip('\n').split('\n'))); print('\n'.join('    '+x[:170] for x in a))
else:
    f=sys.argv[2]; s=rd(f); w=dict(x.split('=') for x in sys.argv[3:]); n=[0]
    def r(m):
        n[0]+=1; k=w.get(str(n[0])) or w.get('*')
        return m[0] if not k else {'ours':m[1],'theirs':m[2],'both':m[1]+m[2],'both-rev':m[2]+m[1]}[k]
    s=P.sub(r,s); open(f,'w',encoding='utf-8',newline='').write(s); print(f,'left:',len(P.findall(s)))
