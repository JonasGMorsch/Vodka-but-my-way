import re
txt=open(r'@WORK@\victory-cache\logs\run188.err',encoding='utf-8',errors='replace').read()
txt=re.sub(r'\x1b\[[0-9;]*m','',txt)
lines=txt.splitlines()
# find slow-frame account lines: fps<6 with draws 3000-8000
slow=[]
for i,l in enumerate(lines):
    m=re.search(r'(\d+\.\d+) fps, (\d+\.\d+) ms/frame .*?(\d+) draws',l)
    if m and float(m.group(1))<6.0 and 3000<=int(m.group(3))<=8000:
        slow.append((i,float(m.group(1)),float(m.group(2)),l.strip()[:160]))
print('slow frames:',len(slow))
for idx,fps,ms,l in slow[:8]:
    print('==== %.1f fps %.0f ms %s' % (fps,ms,l[:150]))
    # context: nearest settle/relay/flight/wait lines before it
    for j in range(idx-1,max(idx-40,0),-1):
        ll=lines[j].lower()
        if any(k in ll for k in ['settle','relay per frame','flights','waiting for the','heaps','card had run','submission lock','memory read','stale']):
            print('   ',lines[j].strip()[:220])
            break
    print()
