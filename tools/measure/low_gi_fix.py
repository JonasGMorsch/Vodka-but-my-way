"""12/30: the light's memory at low global illumination (after PengVIn's temporal_resolve.rs, GPL-3.0-or-later): at Low the title skips the test of the normals (its limit is 0) and leaves the likeness at 0, which throws the earlier frames away every frame. The likeness becomes 1 there.
usage: py -3.11 low_gi_fix.py <folder to copy> <new folder> [mark]    mark: besides, the light is made 40 times as bright where the limit is 0 (to see whether that level is on)"""
import sys,re,os,shutil,subprocess,glob
sys.path.insert(0,'@WORK@/victory-cache/scripts'); import dxasm
S='@HOME@/AppData/Local/Temp/claude/s/282039975234/scratchpad/fg/'; DXC='C:/Program Files (x86)/Windows Kits/10/bin/10.0.26100.0/x64/dxc.exe'
src,dst=sys.argv[1:3]; mark='mark' in sys.argv[3:]; os.makedirs(dst,exist_ok=True)
for f in glob.glob(src+'/*'): shutil.copy2(f,dst)
for h in '34fb51b8a0312e82 2fc5d11ece80c884 5053352ac4370ca1 2bed88a03a2f5558 cf76630573822d04 3b4f6eb5edb79848'.split():
    p=S+h+'.0.dxil'
    if not os.path.exists(p): print(h,'not taken out of the pack'); continue
    if os.path.exists(f'{src}/{h}.compute.dxil'): print(h,'HAS A SWAP ALREADY: left alone'); continue
    t=subprocess.run([DXC,'-dumpbin',p],capture_output=True).stdout.decode('utf-8','replace').replace('\r','')
    # the row 8 of a constant buffer, its fourth value, compared with 0; the branch that skips; the value there
    m=re.search(r'(%\d+) = call %dx\.types\.CBufRet\.i32 @dx\.op\.cbufferLoadLegacy\.i32\(i32 59, %dx\.types\.Handle (%\d+), i32 8\)[^\n]*\n(?:.*\n)*?  (%\d+) = extractvalue %dx\.types\.CBufRet\.i32 \1, 3\n  (%\d+) = bitcast i32 \3 to float\n',t)
    if not m: print(h,'place not found'); continue
    c=re.search(r'  (%\d+) = fcmp fast ogt float '+re.escape(m[4])+r', 0\.0+e\+00[^\n]*\n  br i1 \1, label %\d+, label %(\d+)\n',t)
    if not c: print(h,'branch not found'); continue
    i=t.index('; <label>:%s '%c[2]); q=re.compile(r'(= phi float \[ %\d+, %\d+ \], \[ )0\.000000e\+00(, %\d+ \])'); n=[x for x in q.finditer(t,i,i+700)]
    if len(n)!=1: print(h,'places:',len(n)); continue
    t=t[:n[0].start()]+n[0][1]+'1.000000e+00'+n[0][2]+t[n[0].end():]; k=0
    if mark:
        for w in reversed(list(re.finditer(r'  call void @dx\.op\.textureStore\.f32\(i32 67, %dx\.types\.Handle %\d+, i32 %\d+, i32 %\d+, i32 undef, float (%\d+), float (%\d+), float (%\d+), float 0\.0+e\+00, i8 15\)[^\n]*\n',t))):
            a='l%d'%k; k+=1; s=w[0]; new=f'  %{a}r = call %dx.types.CBufRet.i32 @dx.op.cbufferLoadLegacy.i32(i32 59, %dx.types.Handle {m[2]}, i32 8)\n  %{a}v = extractvalue %dx.types.CBufRet.i32 %{a}r, 3\n  %{a}z = icmp eq i32 %{a}v, 0\n  %{a}f = select i1 %{a}z, float 4.000000e+01, float 1.000000e+00\n'
            for j in(1,2,3): new+=f'  %{a}x{j} = fmul fast float {w[j]}, %{a}f\n'; s=s.replace(f'float {w[j]},',f'float %{a}x{j},',1)
            t=t[:w.start()]+new+s+t[w.end():]
    b=dxasm.sign(dxasm.assemble(t)); open(f'{dst}/{h}.compute.dxil','wb').write(b); print(h,'done,',len(b),'bytes,',os.path.getsize(p),'before',f', {k} places marked' if mark else '')
