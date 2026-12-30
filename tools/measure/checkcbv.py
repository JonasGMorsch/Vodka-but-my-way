import re
txt = re.sub(r'\x1b\[[0-9;]*m', '', open(r'@WORK@\victory-cache\logs\runL1b.err', encoding='utf-8', errors='replace').read())
rows = re.findall(r'port 5.*?(\d+) tables.*?copied as before: (\d+) not in place, (\d+) not on 16 bytes', txt)
print('cbv lines:', len(rows))
import statistics
if rows:
    placed = sorted(int(r[0]) for r in rows)
    nip = sorted(int(r[1]) for r in rows)
    print('placed min/med/max:', placed[0], placed[len(placed)//2], placed[-1])
    print('not-in-place med/max:', nip[len(nip)//2], nip[-1])
    print('last 5:', rows[-5:])
# fps rows with draws to find prison band timing
frowns = re.findall(r'(\d+\.\d+) fps.*?(\d+) draws', txt)
print('fps lines:', len(frowns))
