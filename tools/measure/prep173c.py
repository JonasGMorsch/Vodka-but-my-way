import re
txt = re.sub(r'\x1b\[[0-9;]*m', '', open(r'@WORK@\victory-cache\logs\run173.err', encoding='utf-8', errors='replace').read())
lines = [l.strip() for l in txt.splitlines() if 'preparing per frame, the submitting thread' in l]
print('count:', len(lines))
print(lines[-1][:2000])
