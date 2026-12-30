p = r'@WORK@\victory-cache\scripts\launch_r166.ps1'
d = open(p, encoding='utf-8').read()
bad = "'VICTORY_WC_BAR''VICTORY_MIRROR_TALLY'"
good = "'VICTORY_WC_BAR','VICTORY_MIRROR_TALLY'"
print('bad present:', bad in d)
d = d.replace(bad, good)
open(p, 'w', encoding='utf-8').write(d)
print('fixed:', good in open(p, encoding='utf-8').read())
