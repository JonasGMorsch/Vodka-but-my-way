import re
p = r'@WORK@\victory-cache\scripts\launch_r113.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace('run113.', 'run114.')
d = d.replace('RUN #113 start (plus WC_NO_BACK=1: skip copyback of big WC copies)', 'RUN #114 start (REMOVE TITLE_PRIORITIES=0: restore streaming-pager boost)')
d = d.replace('RUN#113', 'RUN#114')
d = d.replace("'VICTORY_TITLE_PRIORITIES',", "")
d = d.replace("VICTORY_TITLE_PRIORITIES='0'; ", "")
d = d.replace("VICTORY_TITLE_PRIORITIES='0'", "")
open(r'@WORK@\victory-cache\scripts\launch_r114.ps1', 'w', encoding='utf-8').write(d)
print('TITLE_PRIORITIES' in d, 'run114' in d)
