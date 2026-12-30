"""Side-by-side sheet of slot dumps: rows = captures (cap:frameA,frameB), cols = labels. BC .bc decoded, f28 .raw RGBA8.
usage: py -I slotpair.py out.png label1,label2 cap1:f1,f2 cap2:f1,f2"""
import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from bc1sheet_lib import bc1, png
out, labels, rows = sys.argv[1], sys.argv[2].split(','), sys.argv[3:]
L = r'@WORK@\victory-cache\logs'
cells = []
for r in rows:
    cap, frames = r.split(':')
    row = []
    for fr in frames.split(','):
        for lab in labels:
            pre = f'frame-{fr}-slot-{lab}-256x256-'
            fs = [f for f in os.listdir(os.path.join(L, cap)) if f.startswith(pre) and f.endswith(('.bc', '.raw'))]
            img = bytearray(256 * 256 * 3)
            if fs:
                d = open(os.path.join(L, cap, fs[0]), 'rb').read()
                if fs[0].endswith('.bc'):
                    img = bc1(d, 256, 256, bc3=int(fs[0].split('-f')[-1][:2]) >= 76)
                else:
                    for i in range(256 * 256):
                        img[i * 3:i * 3 + 3] = d[i * 4:i * 4 + 3]
            row.append(img)
    cells.append(row)
cols = max(len(r) for r in cells); W, H = cols * 260, len(cells) * 260
sheet = bytearray(W * H * 3)
for ri, row in enumerate(cells):
    for ci, img in enumerate(row):
        for y in range(256):
            o = ((ri * 260 + y) * W + ci * 260) * 3
            sheet[o:o + 768] = img[y * 768:(y + 1) * 768]
png(out, W, H, sheet)
print(out, W, H)
