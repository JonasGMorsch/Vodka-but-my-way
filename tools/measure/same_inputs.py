"""12/28: for the test both_forms_write_the_same: what each program is bound to (class, space, slot, kind), and all its scenes in one file. usage: same_inputs.py <hash> <old folder> <new folder>"""
import sys,re,glob,struct
sys.path.insert(0,'@WORK@/GTA6/PrivateBuildV8/prs/ports/scripts/improve/direct'); import dxasm
h,a,b=sys.argv[1:4]; C='@WORK@/victory-cache/rga/cure/scenes/'; S={}
for d in (a,b):
    t=dxasm.text('%s/%s.compute.dxil'%(d,h)); H={m[1]:tuple(map(int,re.findall(r'i\d+ (-?\d+)',m[2]))) for m in re.finditer(r'%(\d+) = call %dx\.types\.Handle @dx\.op\.createHandleFromBinding\(i32 217, %dx\.types\.ResBind (\{[^}]*\})',t)}
    for m in re.finditer(r'annotateHandle\(i32 216, %dx\.types\.Handle %(\d+), %dx\.types\.ResourceProperties \{ i32 (\d+)',t):
        if m[1] in H: l,u,sp,c=H[m[1]]; S[c,sp,l]=int(m[2])
    print(d[-12:],len(H),'handles,',len(S),'bindings',re.findall(r'!\{i32 (\d+), i32 1, i32 1\}',t)[:1])
open(C+h+'.bind','wb').write(b''.join(struct.pack('<4I',*k,v) for k,v in sorted(S.items())))
all=b''.join(open(f,'rb').read() for f in glob.glob(C+h[:4]+'-*.bin')); open(C+h+'.all','wb').write(all); print(h,sorted(S.items()),all.count(struct.pack('<I',0x454E4353)),'scenes',len(all)>>10,'KB')
