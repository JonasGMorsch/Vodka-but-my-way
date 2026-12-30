"""12/28: a program whose numbers for the heap are cut to 12 bits, for tests with made-up memory (the driver reads entries ahead of the question whether they are wanted). usage: heap_masked.py <in.dxil> <out.dxil>"""
import sys,re
sys.path.insert(0,'@WORK@/GTA6/PrivateBuildV8/prs/ports/scripts/improve/direct'); import dxasm
t=dxasm.text(sys.argv[1]); t=t[t.index('target datalayout'):]; i=t.index('define void'); j=t.index('\n}',i); O=[]; n=0
for l in t[i:j].split('\n'):
    m=re.match(r'; <label>:(\S+)',l)
    if m: O.append('v'+m[1]+':'); continue
    l=re.sub(r'%(\d+)\b',r'%v\1',re.split(r'  ; ',l)[0])
    if not O: O=[l]+([] if re.search(r'define[^\n]*\n(\w+:|; <label>)',t[i:i+300]) else ['v0:']); continue
    m=re.search(r'createHandleFromHeap\(i32 218, i32 (%\w+),',l)
    if m: n+=1; O.append('  %%hm%d = and i32 %s, 4095'%(n,m[1])); l=l.replace('i32 218, i32 '+m[1]+',','i32 218, i32 %%hm%d,'%n)
    O.append(l)
open(sys.argv[2],'wb').write(dxasm.sign(dxasm.assemble(t[:i]+'\n'.join(O)+t[j:]))); print(n,'numbers cut')
