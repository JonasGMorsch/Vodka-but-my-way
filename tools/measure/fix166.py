p = r'@WORK@\victory-cache\scripts\launch_r166.ps1'
d = open(p, encoding='utf-8').read()
d = d.replace("'VICTORY_WC_BAR','VICTORY_MIRROR_TALLY',", "'VICTORY_WC_BAR','VICTORY_MIRROR_TALLY',")
open(p, 'w', encoding='utf-8').write(d)
print('comma ok:', "'VICTORY_WC_BAR','VICTORY_MIRROR_TALLY'," in d)
