import re
R='@WORK@/to-team/vodka-v7-rdna3-20261227/'
def cut(f,pairs,bom):
    s=open(R+f,encoding='utf-8-sig' if bom else 'utf-8',newline='').read(); crlf='\r\n' in s; s=s.replace('\r\n','\n')
    for a,b in pairs:
        s,n=re.subn(a,lambda m:b,s,flags=re.S); assert n==1,(f,n,a[:70])
    open(R+f,'w',encoding='utf-8-sig' if bom else 'utf-8',newline='\r\n' if crlf else '\n').write(s)
cut('prepare.ps1',[(r"# The two programs that sort the sun's shadow.*?-ByTables\n\}\n",''),(r", \[switch\]\$ByTables\) \{",") {"),(r"; if \(\$ByTables\) \{ \$env:LARP_PROMOTE_BINDINGS = '0' \}",''),(r"if \(\$code -or \(-not \$ByTables -and -not \(Test-Path \$to\)\)\) \{","if ($code -or -not (Test-Path $to)) {")],True)
cut('bin/ab_interleave.ps1',[(r"    suntiles = [^\n]*\n",'')],True)
cut('bin/play.ps1',[(r", \[switch\]\$SunTiles\)",")"),(r"#   \.\\play\.ps1 -SunTiles[^\n]*\n",''),(r"    if \(\$SunTiles\)[^\n]*\n",'')],True)
cut('README-FIRST.txt',[(r"A likely cure is inside.*?squares go\.\n","The cause is being looked for. Please tell us whether you see them on your card, and send a picture. play.cmd -Old does not have them.\n"),(r"   play\.cmd -SunTiles[^\n]*\n",'')],False)
cut('AGENT-HANDOFF.md',[(r"  With promoted bindings they take lit tiles.*?direct-switches\.txt`\.\n","  With promoted bindings they are known to take lit tiles for dark ones, and the older renderer never runs them so (`sun_tile_lean_compute_guard`). But running the unpromoted form here (`LARP_PC_RENDER_SWAP`) was tried on the RX 6800 on 12/27\n  and is worse: every second row of tiles is dark, bands across sunny walls. Do not use it as it is; the row is the clue. Not solved.\n")],False)
