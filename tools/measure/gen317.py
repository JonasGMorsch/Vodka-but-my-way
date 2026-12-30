import re
src = open(r'@WORK@\victory-cache\scripts\launch_r316.ps1', encoding='utf-8-sig').read()
sets = {'TEXTURE_NO_WAIT':'0','RELAY':'0','FETCH_CHECK':'1','STORE_BESIDE':'1','RT_RESOLVE':'1','DYNAMIC_SLOTS':'524288','PIPELINE_WAIT_MS':'10000','CARD_BUFFERS_MB':'1536','INDIRECT_BATCH':'4','CARD_AWAKE':'0','ACTIVATE_RAYS':'1'}
out = src
for k, v in sets.items():
    pat = r"VICTORY_%s='[^']*'" % k
    if re.search(pat, out):
        out = re.sub(pat, "VICTORY_%s='%s'" % (k, v), out); print('set', k, v)
    else:
        out = out.replace("VICTORY_PRELUDE_UPLOAD='1';", "VICTORY_PRELUDE_UPLOAD='1'; VICTORY_%s='%s';" % (k, v)); print('add', k, v)
out = out.replace('run316', 'run317').replace('r316', 'r317').replace('#316', '#317')
lines = out.split('\n')
lines[0] = '# R317: R316 (guard+prelude) + guest group B (switches guest sets that our code has): ' + ' '.join('%s=%s' % kv for kv in sets.items())
open(r'@WORK@\victory-cache\scripts\launch_r317.ps1', 'w', encoding='utf-8-sig').write('\n'.join(lines))
