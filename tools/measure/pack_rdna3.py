"""12/27: turns the scripts of the last tester pack (12/24) and today's tools into those of the RDNA 3 pack. Writes only into the new pack's folder.
usage: pack_rdna3.py"""
import re, shutil
T = '@WORK@/to-team/'; N = T + 'vodka-v7-rdna3-20261227/'; O = T + 'vodka-v7-rdna3-tester-20261224/'; S = '@WORK@/victory-cache/scripts/'


def rd(p): return open(p, encoding='utf-8-sig', newline='').read().replace('\r\n', '\n')
def wr(p, s, bom=False): open(p, 'w', encoding='utf-8-sig' if bom else 'utf-8', newline='\r\n' if p.endswith('.ps1') else '\n').write(s)


def r(s, a, b, n=1):
    assert s.count(a) == n, (s.count(a), a[:90])
    return s.replace(a, b)


# joined draws: only what they need of regs.py
s = rd(S + 'join_ms.py')
s = r(s, "sys.path.insert(0,'@WORK@/victory-cache/scripts')\nDX='C:/Program Files (x86)/Windows Kits/10/bin/10.0.26100.0/x64/dxc.exe'",
      "HERE=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,HERE)\nDX=os.path.join(HERE,'dxc.exe')")
s = r(s, "O='@WORK@/victory-cache/rga/join'; os.makedirs(O,exist_ok=True)", "O=os.path.join(HERE,'tmp').replace('\\\\','/'); os.makedirs(O,exist_ok=True)")
wr(N + 'tools/join/join_ms.py', s)
s = rd(S + 'dxasm.py')
s = r(s, "DLL='C:/Program Files (x86)/Windows Kits/10/bin/10.0.26100.0/x64/dxcompiler.dll'", "import os; DLL=os.path.join(os.path.dirname(os.path.abspath(__file__)),'dxcompiler.dll')")
wr(N + 'tools/join/dxasm.py', s)
t = rd(S + 'regs.py')
wr(N + 'tools/join/regs.py', '"""Reads the programs of a pack (HUSTLER2)."""\nimport struct\n' + t[t.index('def rows(pack):'):t.index('def times(log):')])

# play
s = rd(O + 'bin/play.ps1'); s = s[s.index('param('):]
s = r(s, "[string]$Exe = 'larp-134-pgo.exe')", "[string]$Exe = '', [switch]$Old, [int]$Sort = -1)")
s = r(s, '. "$bin\\config.ps1"\n', '''. "$bin\\config.ps1"; . "$bin\\common.ps1"
if (-not $Exe) { $Exe = $MainExe }
if (-not $Old -and -not (Test-Path "$rootDir\\pack\\ready.txt")) { Write-Host 'Not prepared yet: run prepare.ps1 first (once, 30 to 60 minutes). play.cmd -Old plays through the older renderer without it.'; exit 1 }
''')
s = s[:s.index("# 12/22: runtime-only CPU flags")] + '''# Direct drawing: all its switches stand in direct-switches.txt.
$env:LARP_SNAPSHOT_SCATTER = '0'
if ($Old) { $env:LARP_DESCRIPTOR_SINGLE_PASS = '1'; $env:LARP_OPT_VIEW_MIRROR = '1'; $env:LARP_THIN_SPIN_US = '100'; $env:LARP_DSTORAGE_STORE_ZLIB = '0' }
else {
    $d = Get-DirectSwitches $rootDir
    if ($Sort -ge 0) { $d['LARP_PC_SORT'] = "$Sort" }
    foreach ($k in $d.Keys) { if ($d[$k] -eq '') { Remove-Item "env:$k" -ErrorAction SilentlyContinue } else { Set-Item "env:$k" $d[$k] } }
    if (-not (Test-Path $env:LARP_PC_RUNS_FILE)) { Remove-Item env:LARP_PC_RUNS_FILE }
}
if ($EvenPictures -eq '1') { $env:LARP_XEFG_PRESENT_THREAD = '1'; $env:LARP_XEFG_SMOOTH_MS = '12' } else { Remove-Item env:LARP_XEFG_PRESENT_THREAD, env:LARP_XEFG_SMOOTH_MS -ErrorAction SilentlyContinue }
''' + s[s.index('if (Test-Path "$bin\\shadow-env.ps1")'):]
s = s[:s.index("$v6 = (Get-FileHash")] + '''Copy-Item "$bin\\$Exe" "$bin\\larp-134-v6.exe" -Force
$p = Start-Process -FilePath $env:ComSpec -ArgumentList $cmd -NoNewWindow -Wait -PassThru
if (Select-String -Path $logFull -Pattern "card's device is gone|device removed" -Quiet) { Write-Host "THE GRAPHICS CARD STOPPED ANSWERING. A known fault that is being looked for: please send $log back. It may be rarer with -Sort 0 (not proven)." }
''' + s[s.index("if ($ohm) { Stop-Process"):]
wr(N + 'bin/play.ps1', '''# Play. Folders come from config.ps1 (setup.ps1 writes it), switches from direct-switches.txt.
#   .\\play.ps1                 with your own settings.ini, F10 edits it live
#   .\\play.ps1 -Sort 0         draws in the game's own order
#   .\\play.ps1 -Old            the older renderer (translates every draw), with the same exe
#   .\\play.ps1 -EvenPictures 0  without the even beat for generated pictures (about 1 real fps more, less even)
# The game always runs as larp-134-v6.exe: the AMD driver keeps its compiled shaders by that name, so another build under it needs no recompile.
# Saves are copied to saves-backups first.
''' + s, True)

# one start through VIrage
s = rd(O + 'bin/bench-virage.ps1')
s, n = re.subn(r"\[ValidateSet\('virage-reference'.*?\)\]", "[ValidatePattern('^[a-z0-9-]+$')]", s); assert n == 1
s = r(s, 'Copy-Item "$liveData\\settings.ini" "$safeSettings\\settings.ini" -Force',
      '# The drives have settings of their own, the same as on the PC this comes from: what you change in play does not move the results.\nCopy-Item "$PSScriptRoot\\lap-settings.ini" "$safeSettings\\settings.ini" -Force')
s = r(s, '. "$PSScriptRoot\\config.ps1"   # made by setup.ps1', '. "$PSScriptRoot\\config.ps1"; . "$PSScriptRoot\\common.ps1"   # config.ps1 is made by setup.ps1')
wr(N + 'bin/bench-virage.ps1', s, True)

# drives, one after another
s = rd(O + 'bin/ab_interleave.ps1')
s = s[:s.index('# What the drives of the other PC had')] + '''. "$b\\common.ps1"
if (-not (Test-Path "$rootDir\\pack\\ready.txt")) { throw 'Not prepared yet: run prepare.ps1 first.' }
$d = Get-DirectSwitches $rootDir; if (-not (Test-Path $d['LARP_PC_RUNS_FILE'])) { $d.Remove('LARP_PC_RUNS_FILE') }
$direct = ($d.Keys | ForEach-Object { "$_=$($d[$_])" }) -join ';'
# Scale: performance = half the output each way, quality = two thirds.
$base = "LARP_RESOLUTION=$Resolution;$direct;LARP_PERF_OVERLAY=1;LARP_PC_RENDER_TIMES=1;LARP_PC_RENDER_TIMES_NAMED=500;LARP_UPSCALER_SCALE=$Scale"
$cfg = @{                    # name = switches on top [| exe in bin]
    base   = ''
    sort0  = 'LARP_PC_SORT=0'                                                # draws in the game's own order
    exact  = "LARP_PC_RENDER_PACK=$rootDir\\pack\\render-exact.pack"           # compute programs with exact maths (prepare.ps1 -Exact)
    async  = 'LARP_SUBRENDER_ASYNC=3;LARP_SUBRENDER_ASYNC_PHASES=78,82,17,66,58,201,221;LARP_SUBRENDER_ASYNC_NOT=840e'   # the game's own async compute
    crumbs = 'LARP_D3D12_DRED=1'                                             # to find what stops the card: slower, never for speed
    old    = 'LARP_DIRECT=0;LARP_DESCRIPTOR_SINGLE_PASS=1;LARP_OPT_VIEW_MIRROR=1;LARP_THIN_SPIN_US=100;LARP_CARD_TIMES=0'   # the older renderer
}
''' + s[s.index('if (Test-Path "$b\\improve-sets.json")'):]
s = r(s, 'New-Item -ItemType Directory -Force "$b\\shader-replace-none", "$rootDir\\cache" | Out-Null\n$want = (Get-FileHash "$b\\larp-134-pgo.exe").Hash; $i = 0',
      'New-Item -ItemType Directory -Force "$rootDir\\cache" | Out-Null; $i = 0')
s = r(s, "$exe = if ($e.Count -gt 1 -and $e[1]) { $e[1] } else { 'larp-134-pgo.exe' }; $pack = if ($e.Count -gt 2 -and $e[2]) { $e[2] } else { 'shader-replace-v7' }",
      "$exe = if ($e.Count -gt 1 -and $e[1]) { $e[1] } else { $MainExe }; $pack = 'shader-replace-v7'")
s = r(s, '    if ((Get-FileHash "$b\\larp-134-v6.exe").Hash -ne $want) { Copy-Item "$b\\larp-134-pgo.exe" "$b\\larp-134-v6.exe" -Force }\n',
      '''    $v = "$($run.FullName)\\victory.log"
    if ((Test-Path $v) -and (Select-String -Path $v -Pattern "card's device is gone|device removed" -Quiet)) {
        "$label THE CARD STOPPED ANSWERING"; [IO.File]::AppendAllText("$logs\\card-lost.txt", "$(Get-Date -Format s) $label $($run.Name) env=$($e[0])`r`n")
    }
''')
wr(N + 'bin/ab_interleave.ps1', s, True)

s = rd(O + 'setup.ps1')
s = r(s, 'if (-not (Test-Path "$bin\\larp-134-v6.exe")) { Copy-Item "$bin\\larp-134-pgo.exe" "$bin\\larp-134-v6.exe" }\n', '')
s = r(s, '"$PSScriptRoot\\benchmarks" | Out-Null', '"$PSScriptRoot\\benchmarks" | Out-Null\n$free = [math]::Round((Get-PSDrive ($PSScriptRoot.Substring(0, 1))).Free / 1GB); "free here: $free GB (15 are needed, 40 are good)"')
wr(N + 'setup.ps1', s, True)
# settings for play: those the build was played with today, without what that PC lacks
s = rd('@DATA@/7952987A/settings.ini'); s = re.sub(r'(?m)^frame_warp = .*\n', '', s); wr(N + 'bin/settings-v7.ini', s)
print('written')
