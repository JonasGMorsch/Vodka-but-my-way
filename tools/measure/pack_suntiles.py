R='@WORK@/to-team/vodka-v7-rdna3-20261227/'
def edit(f,pairs,bom):
    s=open(R+f,encoding='utf-8-sig' if bom else 'utf-8',newline='').read(); crlf='\r\n' in s; s=s.replace('\r\n','\n')
    for a,b in pairs:
        assert s.count(a)==1,(f,s.count(a),a[:80]); s=s.replace(a,b)
    open(R+f,'w',encoding='utf-8-sig' if bom else 'utf-8',newline='\r\n' if crlf else '\n').write(s)
edit('prepare.ps1',[("function Make-Pack($exe, $to, [string[]]$more) {","function Make-Pack($exe, $to, [string[]]$more, [switch]$ByTables) {"),
 ("$env:MAKE_PACK_NOT_WRITTEN = $plain\n","$env:MAKE_PACK_NOT_WRITTEN = $plain; if ($ByTables) { $env:LARP_PROMOTE_BINDINGS = '0' }\n"),
 ("    if ($code -or -not (Test-Path $to)) {","    if ($code -or (-not $ByTables -and -not (Test-Path $to))) {"),
 ("if ($Exact -and -not (Test-Path \"$p\\render-exact.pack\")) {",'''# The two programs that sort the sun's shadow into tiles, in a second form (setting 'suntiles', play.cmd -SunTiles). Seconds.
if ($Again -or -not (Test-Path "$p\\sun-tiles\\9991e29feaa26e3e.compute.dxil") -or $made -ne $Card) {
    "2f03a2df10503cef 3", "9991e29feaa26e3e 3" | Set-Content "$p\\choice-suntiles.txt" -Encoding ascii
    Make-Pack 'make-pack.exe' "$p\\none.pack" @('--over', "$p\\render.pack", '--choice', "$p\\choice-suntiles.txt", '--apart', "$p\\sun-tiles", "$lists\\created-shaders.bin") -ByTables
}
if ($Exact -and -not (Test-Path "$p\\render-exact.pack")) {''')],True)
edit('bin/ab_interleave.ps1',[("    crumbs = ","    suntiles = \"LARP_PC_RENDER_SWAP=$rootDir\\pack\\sun-tiles\"                  # against dark squares on sunlit ground: a picture question, not one of speed\n    crumbs = ")],True)
edit('bin/play.ps1',[("[switch]$Old, [int]$Sort = -1)","[switch]$Old, [int]$Sort = -1, [switch]$SunTiles)"),
 ("#   .\\play.ps1 -Old   ","#   .\\play.ps1 -SunTiles       against dark squares on sunlit ground (not proven yet)\n#   .\\play.ps1 -Old   "),
 ("    if ($Sort -ge 0) { $d['LARP_PC_SORT'] = \"$Sort\" }\n","    if ($Sort -ge 0) { $d['LARP_PC_SORT'] = \"$Sort\" }\n    if ($SunTiles) { $d['LARP_PC_RENDER_SWAP'] = \"$rootDir\\pack\\sun-tiles\" }\n")],True)
edit('README-FIRST.txt',[("BEGIN (once)","""KNOWN FAULT: dark squares on sunlit ground along the soft edges of shadows (seen on the RX 6800 on 12/27, under a bridge by day).
A likely cure is inside but has not been seen in the game yet, so it is off:  play.cmd -SunTiles  turns it on. Please tell us whether the squares go.

THIS PACK WAS NOT RUN FROM BEGINNING TO END BEFORE IT WAS SENT. The game program and the settings were played on the RX 6800; setup.ps1 and the
making of the RX 7000 shader files were tried by themselves. If prepare.ps1 stops, send us the folder logs\\.

BEGIN (once)"""),("   play.cmd -Sort 0  ","   play.cmd -SunTiles  against dark squares on sunlit ground (see above)\n   play.cmd -Sort 0  ")],False)
edit('AGENT-HANDOFF.md',[("- **Shader registers.** The compiler","""- **Dark squares on sunlit ground**, 16 x 16 pixels of the game's own picture, along the soft edge of the sun's shadow. Two programs sort the picture into such tiles (`2f03a2df10503cef`, `9991e29feaa26e3e`).
  With promoted bindings they take lit tiles for dark ones, on cards of every maker; the older renderer never runs them so (`sun_tile_lean_compute_guard`), direct drawing does. `prepare.ps1` makes the other form into `pack\\sun-tiles`;
  the setting `suntiles` (and `play.cmd -SunTiles`) runs it. Not seen in the game by us yet: compare stills of one sunny place by day with and without. If they go, put `LARP_PC_RENDER_SWAP={root}\\pack\\sun-tiles` into `direct-switches.txt`.
- **Shader registers.** The compiler""")],False)
