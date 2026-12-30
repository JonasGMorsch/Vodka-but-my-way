import re
s = open('launch_r339.ps1', encoding='utf-8-sig').read().replace('339', '340')
s = s.split('\n', 1)[1]
s = '# R340: R339 + MEMORY PLACEMENT back to R104: INPLACE_BIG=1 INPLACE_UAV=1 ENSURE_ONCE=1 HOST_PRESSURE=1 SPARE_MB=1024 UPLOAD_POOL=1 TEXTURE_ROOM_PERCENT=95, no MIMALLOC. Phone screen? User drives.\n' + s
s, n = re.subn(r"VICTORY_MIMALLOC='[^']*';\s*", '', s); print('mimalloc', n)
s, n = re.subn(r"VICTORY_TEXTURE_ROOM_PERCENT='[^']*'", "VICTORY_TEXTURE_ROOM_PERCENT='95'", s); print('room', n)
add = "VICTORY_INPLACE_BIG='1'; VICTORY_INPLACE_UAV='1'; VICTORY_ENSURE_ONCE='1'; VICTORY_HOST_PRESSURE='1'; VICTORY_SPARE_MB='1024'; VICTORY_UPLOAD_POOL='1'; "
s, n = re.subn(r"(VICTORY_TEXTURE_NO_WAIT='1'; )", r"\1" + add, s, count=1); print('add', n)
open('launch_r340.ps1', 'w', encoding='utf-8-sig').write(s)
