"""R230: preparing profile = R224 env on the diagnostics binary (target-diag) + VICTORY_TIMELINE in prison."""
S = r'@WORK@\victory-cache\scripts'
s = open(S + r'\launch_r224.ps1', encoding='utf-8').read()


def rep(old, new):
    global s
    assert s.count(old) >= 1, old
    s = s.replace(old, new)


rep('# R224:', '# R230: PROFILE of preparing = R224 env on the DIAGNOSTICS binary (target-diag, built 11/30 21:57 with the split port, split off) + VICTORY_TIMELINE 180/220/260/300 s x8 frames. Was R224:')
rep("$Keys = @('VICTORY_RIPE_BLOCKS',", "$Keys = @('VICTORY_TIMELINE','VICTORY_SUBMIT_SPLIT','VICTORY_RIPE_BLOCKS',")
rep("VICTORY_TEXTURE_NO_WAIT='1';", "VICTORY_TEXTURE_NO_WAIT='1'; VICTORY_TIMELINE='180+220+260+300,8," + S.replace('scripts', 'logs') + r"\run230.timeline.json';")
rep(r"(Join-Path $Repo 'target\release\victory.exe')", r"(Join-Path $Repo 'target-diag\release\victory.exe')")
rep('RUN #224 start (R194 + CATCHUP=0 + STAGE_MS=16)', 'RUN #230 start (R224 env, DIAG binary + TIMELINE: preparing profile)')
s = s.replace('run224', 'run230').replace('RUN#224', 'RUN#230')
rep('if ($el -ge 330)', 'if ($el -ge 360)')
assert 'run224' not in s and 'RUN#224' not in s
open(S + r'\launch_r230.ps1', 'w', encoding='utf-8').write(s)
print('ok')
