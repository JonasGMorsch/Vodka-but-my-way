p = r'@WORK@\victory-fork-privado-AMD-BR-main\crates\victory-gpu\src\queue2.rs'
raw = open(p, 'rb').read()
print('raw bytes:', len(raw), 'head:', raw[:8])
for enc in ['utf-16', 'utf-8-sig', 'utf-8']:
    try:
        t = raw.decode(enc)
        print(enc, 'ok, chars:', len(t))
        break
    except Exception as e:
        print(enc, 'fail')
open(p, 'w', encoding='utf-8', newline='').write(t)
import pathlib
print('now bytes:', pathlib.Path(p).stat().st_size)
print('first line:', t.splitlines()[0][:80])
