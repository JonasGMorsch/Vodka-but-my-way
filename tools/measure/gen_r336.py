import re
s = open('launch_r283.ps1', encoding='utf-8-sig').read()
s = s.replace('283', '336')
s = s.split('\n', 1)[1]
s = '# R336: R283 env (today base) with the SUBMISSION path put back to R104 style: THIN=0 RELAY=0, no RELAY_COPY / PORT_DESCRIPTORS / PORT_CONSTANTS_ORDER(_ALONE) / TITLE_SUBMIT_MERGE. Visual check: phone screen, geometry spikes, texture pops (cur104 = clean, R283 env = broken). User drives, no kill rules.\n' + s
s = s.replace("VICTORY_THIN='1'", "VICTORY_THIN='0'").replace("VICTORY_RELAY='1'", "VICTORY_RELAY='0'")
for k in ['VICTORY_RELAY_COPY', 'VICTORY_PORT_DESCRIPTORS', 'VICTORY_PORT_CONSTANTS_ORDER_ALONE', 'VICTORY_PORT_CONSTANTS_ORDER', 'VICTORY_TITLE_SUBMIT_MERGE']:
    s, n = re.subn(k + r"='[^']*';\s*", '', s); print(k, n)
s = re.sub(r"\n.*\$prisonSamples -ge 8.*", '', s)
s = re.sub(r"\n.*if \(\$stable -ge 2\).*", '', s)
s = s.replace('$el -ge 330', '$el -ge 2400')
open('launch_r336.ps1', 'w', encoding='utf-8-sig').write(s)
