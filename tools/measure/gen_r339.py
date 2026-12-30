import re
s = open('launch_r283.ps1', encoding='utf-8-sig').read().replace('283', '339')
s = s.split('\n', 1)[1]
s = '# R339: R338 + no OUTPUT=1280x720 / UPSCALER=6 (default title resolution, as R104): phone screen? Was: R337 + TEXTURE side back to R104 (no TEXTURE_CATCHUP=0, STAGE_MS=16, POOL_SMALL, CARD_ROOM_FOR_TARGETS_MB): phone screen? Was: R283 env + THIN=0 ONLY from the submission group (relay/ports/merge stay on: are spikes/flashes THIN?) + memory-placement/write-tracking group reverted to R104 (no WC_NO_BACK, WC_BAR, WINDOWS_BAR_MB/PERCENT, FAULT_FILTER: does the phone screen come back?). User drives, no kill rules.\n' + s
s = s.replace("VICTORY_THIN='1'", "VICTORY_THIN='0'")
for k in ['VICTORY_OUTPUT', 'VICTORY_UPSCALER', 'VICTORY_TEXTURE_CATCHUP', 'VICTORY_TEXTURE_STAGE_MS', 'VICTORY_POOL_SMALL', 'VICTORY_CARD_ROOM_FOR_TARGETS_MB', 'VICTORY_WC_NO_BACK', 'VICTORY_WC_BAR', 'VICTORY_WINDOWS_BAR_MB', 'VICTORY_WINDOWS_BAR_PERCENT', 'VICTORY_FAULT_FILTER']:
    s, n = re.subn(k + r"='[^']*';\s*", '', s); print(k, n)
s = re.sub(r"\n.*\$prisonSamples -ge 8.*", '', s)
s = re.sub(r"\n.*if \(\$stable -ge 2\).*", '', s)
s = s.replace('$el -ge 330', '$el -ge 2400')
open('launch_r339.ps1', 'w', encoding='utf-8-sig').write(s)
