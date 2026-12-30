import re
src = open('launch_r283.ps1', encoding='utf-8-sig').read()
src = src.replace('run283', 'run286').replace('RUN #283', 'RUN #286').replace('RUN#283', 'RUN#286').replace('ds283', 'ds286')
# 1) header
src = src.split('\n', 1)[1]
src = '# R286: CLEAN BASE = R283 behaviour, flags cleaned (12/02 audit, FLAGS-AUDIT-20261202.md). Dropped: dead (PORT_CONSTANTS_ORDER, _ALONE), same-as-default (WIDE_BACK=1, WIDE_WAKE=0, SKIP_FAULTING=1, PORT_CBV=0, TEXTURE_ROOM_PERCENT=90), diagnostics (WRITE_CENSUS, DSTORAGE_LOG). Clears EVERY VICTORY_* first. Judge vs R283 27.9.\n' + src
# 2) clear every VICTORY_* in the process env instead of a hand list
src = re.sub(r"\$Keys = @\([^\n]*\)\nforeach \(\$k in \$Keys\) \{[^\n]*\}", "Get-ChildItem Env: | Where-Object { $_.Name -like 'VICTORY_*' } | ForEach-Object { Remove-Item -Path ('Env:\' + $_.Name) -ErrorAction SilentlyContinue }", src)
for k in ['PORT_CONSTANTS_ORDER', 'PORT_CONSTANTS_ORDER_ALONE', 'WIDE_BACK', 'WIDE_WAKE', 'SKIP_FAULTING', 'PORT_CBV', 'TEXTURE_ROOM_PERCENT', 'WRITE_CENSUS', 'DSTORAGE_LOG']:
    n = len(re.findall(r"VICTORY_" + k + r"='[^']*'; ?", src))
    assert n == 1, (k, n)
    src = re.sub(r"VICTORY_" + k + r"='[^']*'; ?", '', src)
src = src.replace('(base: MIMALLOC + FILTER2 + SUBMIT_MERGE)', '(CLEAN BASE)')
open('launch_r286.ps1', 'w', encoding='utf-8-sig').write(src)
