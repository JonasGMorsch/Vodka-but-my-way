import re
s = open('launch_r283.ps1', encoding='utf-8-sig').read().replace('283', '337')
s = s.split('\n', 1)[1]
s = '# R337: R283 env + THIN=0 ONLY from the submission group (relay/ports/merge stay on: are spikes/flashes THIN?) + memory-placement/write-tracking group reverted to R104 (no WC_NO_BACK, WC_BAR, WINDOWS_BAR_MB/PERCENT, FAULT_FILTER: does the phone screen come back?). User drives, no kill rules.\n' + s
s = s.replace("VICTORY_THIN='1'", "VICTORY_THIN='0'")
for k in ['VICTORY_WC_NO_BACK', 'VICTORY_WC_BAR', 'VICTORY_WINDOWS_BAR_MB', 'VICTORY_WINDOWS_BAR_PERCENT', 'VICTORY_FAULT_FILTER']:
    s, n = re.subn(k + r"='[^']*';\s*", '', s); print(k, n)
s = re.sub(r"\n.*\$prisonSamples -ge 8.*", '', s)
s = re.sub(r"\n.*if \(\$stable -ge 2\).*", '', s)
s = s.replace('$el -ge 330', '$el -ge 2400')
open('launch_r337.ps1', 'w', encoding='utf-8-sig').write(s)
