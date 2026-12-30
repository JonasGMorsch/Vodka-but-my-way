"""12/29: an older program (shader model 6.4) as one of 6.6 that says how many threads a wave has. as a module: wave(text, 64) -> text"""
import re,sys,glob,os
def wave(t,size):
    ty=dict(re.findall(r'(?m)^!(\d+) = (.*)$',t))
    res=re.search(r'!dx\.resources = !\{!(\d+)\}',t).group(1); lists=re.findall(r'!(\d+)|null',ty[res][1:] if ty[res][0]=='!' else ty[res]); lists=[x.strip() for x in re.match(r'!\{(.*)\}',ty[res]).group(1).split(',')]
    P={}
    for cls,l in enumerate(lists):        # reads, writes, constants, samplers
        if l=='null': continue
        for r in re.findall(r'!(\d+)',ty[l[1:]][1:]):
            m=ty[r]; f=re.match(r'!\{i32 (\d+), (.*?)\* undef, !"[^"]*", i32 (\d+), i32 (-?\d+), i32 (-?\d+),(.*)\}$',m); rid,typ,space,low,count,more=f.groups(); num=re.findall(r'i32 (\d+)|(i1 true)',more)
            tag=re.search(r'!(\d+)$',more.strip()); kind=int(num[0][0]) if cls<2 else 0
            if cls==2: p=(13,int(num[0][0]))
            elif cls==3: p=(14,0)
            else:
                comp=0
                if kind==2 or kind in(1,3,4,5,10):
                    e=int(re.search(r'i32 0, i32 (\d+)',ty[tag.group(1)]).group(1)); c=re.search(r'vector<\w+, (\d)>',typ); comp=e|(int(c.group(1)) if c else 1)<<8
                p=(kind|(1<<12 if cls==1 else 0)|(1<<14 if cls==1 and 'i1 true' in more.split(',')[1] else 0),comp)
            P[(cls,int(rid))]=(int(space),int(low),int(low)+int(count)-1,p)
    n=[0]
    def f(m):
        v,cls,rid,idx,nu=m.group(1),int(m.group(2)),int(m.group(3)),m.group(4),m.group(5); sp,lo,hi,p=P[(cls,rid)]; n[0]+=1; b='%%bind%d'%n[0]
        z=lambda x:'i32 %d'%x
        rb='zeroinitializer' if (lo,hi,sp,cls)==(0,0,0,0) else '{ i32 %d, i32 %d, i32 %d, i8 %d }'%(lo,hi,sp,cls)
        rp='zeroinitializer' if p==(0,0) else '{ i32 %d, i32 %d }'%p
        return '  %s = call %%dx.types.Handle @dx.op.createHandleFromBinding(i32 217, %%dx.types.ResBind %s, i32 %s, i1 %s)\n  %s = call %%dx.types.Handle @dx.op.annotateHandle(i32 216, %%dx.types.Handle %s, %%dx.types.ResourceProperties %s)'%(b,rb,idx,nu,v,b,rp)
    import fsr_share
    if '; <label>' in t or re.search(r'(?m)^  %\d+ = ',t): t=fsr_share.named(t)
    t=re.sub(r'(?m)^\s+(%\S+) = call %dx\.types\.Handle @dx\.op\.createHandle\(i32 57, i8 (\d), i32 (\d+), i32 (\S+), i1 (\w+)\).*$',f,t)
    t=re.sub(r'(?m)^declare %dx\.types\.Handle @dx\.op\.createHandle\(.*\n','declare %dx.types.Handle @dx.op.createHandleFromBinding(i32, %dx.types.ResBind, i32, i1) #90\ndeclare %dx.types.Handle @dx.op.annotateHandle(i32, %dx.types.Handle, %dx.types.ResourceProperties) #90\n',t)
    t=t.replace('%dx.types.Handle = type { i8* }','%dx.types.Handle = type { i8* }\n%dx.types.ResBind = type { i32, i32, i32, i8 }\n%dx.types.ResourceProperties = type { i32, i32 }')
    t=re.sub(r'(?m)^!llvm\.ident','attributes #90 = { nounwind readnone }\n\n!llvm.ident',t,count=1) if '!llvm.ident' in t else t
    if 'attributes #90' not in t: t=t.replace('\n!','\nattributes #90 = { nounwind readnone }\n\n!',1)
    v=re.search(r'!dx\.version = !\{!(\d+)\}',t).group(1); t=re.sub(r'(?m)^!%s = .*$'%v,'!%s = !{i32 1, i32 6}'%v,t)
    sm=re.search(r'!dx\.shaderModel = !\{!(\d+)\}',t).group(1); t=re.sub(r'(?m)^!%s = .*$'%sm,'!%s = !{!"cs", i32 6, i32 6}'%sm,t)
    if re.search(r'!dx\.valver = !\{!(\d+)\}',t): w=re.search(r'!dx\.valver = !\{!(\d+)\}',t).group(1); t=re.sub(r'(?m)^!%s = .*$'%w,'!%s = !{i32 1, i32 8}'%w,t) if w!=v else t+''
    e=re.search(r'!dx\.entryPoints = !\{!(\d+)\}',t).group(1); e=re.search(r'(?m)^!%s = !\{.*!(\d+)\}$'%e,t).group(1); q=re.search(r'(?m)^!%s = !\{(.*)\}$'%e,t).group(1)
    if size: t=t.replace('!%s = !{%s}'%(e,q),'!%s = !{%s, i32 11, !9990}'%(e,q))+'\n!9990 = !{i32 %d}\n'%size
    return t
if __name__=='__main__':
    sys.path.insert(0,'@WORK@/victory-cache/scripts'); import dxopt,dxasm as A
    src,O,size=sys.argv[1],sys.argv[2],int(sys.argv[3]); os.makedirs(O,exist_ok=True)
    for f in sys.argv[4:] and ['%s/%s.dxil'%(src,h) for h in sys.argv[4:]] or glob.glob(src+'/*.dxil'):
        h=os.path.basename(f)[:16]
        try: t=wave(dxopt.run(open(f,'rb').read(),['-S'])[1],size); b=A.sign(A.assemble(t)); open('%s/%s.dxil'%(O,h),'wb').write(b)
        except BaseException as e: print(h,'FAILED',repr(e)[:400])
