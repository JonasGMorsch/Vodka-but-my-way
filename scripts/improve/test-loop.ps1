<#
Checks of loop.ps1 that need no game: powershell -NoProfile -ExecutionPolicy Bypass -File scripts\improve\test-loop.ps1
SPDX-License-Identifier: GPL-3.0-or-later
#>
$ErrorActionPreference = 'Stop'; $loop = Join-Path $PSScriptRoot 'loop.ps1'; . $loop
$script:failed = 0; $script:done = 0; $tmp = Join-Path ([IO.Path]::GetTempPath()) "loop-test-$PID"; [void][IO.Directory]::CreateDirectory($tmp)
function Test([string]$Words, [scriptblock]$Is, $Want = $true) {
    $script:done++; try { $got = (& $Is | ForEach-Object { "$_" }) -join '|' } catch { $got = "error: $_" }; $w = ($Want | ForEach-Object { "$_" }) -join '|'
    if ($got -cne $w) { $script:failed++; Write-Host "FAILED  $Words`n        wanted: $w`n        got:    $got" }
}
function Lap($More = @{}) { $l = @{ over50 = 0; low1 = 25.0; fps = 35.0; cpu = 400.0; ram = 9.0; low01 = 20.0; longest = 60.0; lap = 1 }; foreach ($k in $More.Keys) { $l[$k] = $More[$k] }; $l }
function Verdict($a, $b) { (Get-Verdict @($a | ForEach-Object { Lap $_ }) @($b | ForEach-Object { Lap $_ })).verdict }
try {
    Test 'neither side always comes first' { Get-Order 2 6 } 0, 1, 1, 0, 0, 1
    Test 'three sides' { Get-Order 3 7 } 0, 1, 2, 2, 1, 0, 0
    Test 'switches' { ConvertTo-Words (ConvertFrom-Switches 'A=1;B=x y=2') } 'A=1 B=x y=2'
    Test 'no switches' { (ConvertFrom-Switches '').Count } 0
    Test 'values with spaces and commas stay whole' { $s = ConvertFrom-Switches 'exe=C:\Program Files\Vodka\vodka.exe LARP_X=1,2,3; LARP_Y=0;'; $s.exe, $s.LARP_X, $s.LARP_Y } 'C:\Program Files\Vodka\vodka.exe', '1,2,3', '0'
    Test 'settings have names' { $g = Get-Groups 'A:', 'B:LARP_X='; $g.Count, $g[1].name, $g[1].set.Contains('LARP_X') } 2, 'B', 'True'
    Test 'a gain inside the scatter is none' { Verdict @{ fps = 34 }, @{ fps = 36 } @{ fps = 35 }, @{ fps = 36.2 } } 'no change'
    Test 'a gain above it is one' { Verdict @{ fps = 34.9 }, @{ fps = 35.1 } @{ fps = 36.4 }, @{ fps = 36.6 } } 'kept'
    Test 'long frames come before fps' { Verdict @{}, @{} @{ fps = 39; over50 = 5 }, @{ fps = 39; over50 = 6 } } 'worse'
    Test 'fewer long frames for a little fps' { Verdict @{ over50 = 9 }, @{ over50 = 8 } @{ fps = 34.5 }, @{ fps = 34.5 } } 'kept'
    Test 'small gains are remembered' { Verdict @{}, @{} @{ fps = 35.2 }, @{ fps = 35.2 } } 'small'
    Test 'one lap is no answer' { Verdict @(, @{}) @{ fps = 60 }, @{ fps = 60 } } 'failed'
    Test 'generated pictures do not count' { $v = [ImproveLoop.Presents]::Real([double[]](@(10, 20) * 50), 0); $v.Length, $v[0] } 50, 30
    Test 'a steady beat is none generated' { [ImproveLoop.Presents]::Real([double[]](@(30.0) * 40), 0).Length } 40
    Test 'lows' { [ImproveLoop.Presents]::Low([double[]](@(20.0) * 99 + 100.0), .01) } 10
    Test 'a route turns the short way' { $p = Get-Path '# x y z pitch heading', '0 0 10 -6 170', '10 0 10 -6 -170 1'; $p.Count, @($p | Where-Object { [math]::Abs($_[5]) -lt 170 }).Count, $p[5][1] } 11, 0, 5
    Test 'a route is read as it was written' { $f = Save-Route ([pscustomobject]@{ work = $tmp }) 'r' (Get-Path '1.5 -2 3 4 5', '2.5 -2 3 4 6 0.2') 22 2; $q = Read-Points $f; $q.Count, $q[0][1], $q[2][5], [regex]::Matches([IO.File]::ReadAllText($f), 'hour = 22').Count } 3, 1.5, 6, 2
    Test 'a report names nobody' {
        $c = [pscustomobject]@{ exe = 'C:\Users\someone\b\vodka.exe'; game = 'E:\g'; virage = 'E:\v'; work = 'E:\w'; shaders = ''; sensors = ''; cache = '' }
        $t = Remove-Names "| at C:\Users\someone\b\vodka.exe and E:\w\logs\a.log and D:\other\x, \\?\DISPLAY#AOC#1 of $env:COMPUTERNAME" $c; $t -notmatch "someone|DISPLAY|[A-Z]:\\|$([regex]::Escape($env:COMPUTERNAME))"
    }
    Test 'the candidates are whole' { $all = (Read-Json "$PSScriptRoot\candidates.json").candidates; ($all.name | Sort-Object -Unique).Count -eq $all.Count -and -not @($all | Where-Object { -not $_.note -or -not (ConvertFrom-Switches $_.set).Count -or @($_.for | Where-Object { $_ -notin 'cpu', 'ram', 'card', 'stutter' }) }) }
    Test 'the build takes its runtimes along' {
        $b = "$tmp\build"; foreach ($d in 'D3D12', 'deps') { [void][IO.Directory]::CreateDirectory("$b\$d") }; foreach ($n in 'vodka.exe', 'SDL3.dll', 'vodka.pdb', 'D3D12\D3D12Core.dll') { [IO.File]::WriteAllText("$b\$n", $n) }
        $c = [pscustomobject]@{ work = "$tmp\w"; name = 'any' }; $p = New-Stage $c "$b\vodka.exe"; $p = New-Stage $c "$b\vodka.exe"; $h = Split-Path $p
        [IO.File]::ReadAllText($p), (Split-Path $p -Leaf), (Test-Path "$h\SDL3.dll"), (Test-Path "$h\D3D12\D3D12Core.dll"), (Test-Path "$h\deps"), (Test-Path "$h\vodka.pdb"); [IO.Directory]::Delete("$h\D3D12"); Test-Path "$b\D3D12\D3D12Core.dll"
    } 'vodka.exe', 'any.exe', 'True', 'True', 'False', 'False', 'True'
    Test "the game's own settings are found" { $d = "$tmp\data\0A\storage\settings"; [void][IO.Directory]::CreateDirectory($d); $before = Get-TitleSettings "$tmp\data"; [IO.File]::WriteAllText("$d\settings.xml", 'x'); "$before", (Get-TitleSettings "$tmp\data"), "$(Get-TitleSettings '')" } '', "$tmp\data\0A\storage\settings\settings.xml", ''
    Test 'a game that did not take the settings is named' {
        foreach ($d in 'settings\0A', 'runs\r\data\0A') { [void][IO.Directory]::CreateDirectory("$tmp\$d") }; $c = [pscustomobject]@{ work = $tmp; runs = "$tmp\runs"; title = '0A' }; $script:said = @(); function Say($t) { $script:said += $t }
        [IO.File]::WriteAllText("$tmp\settings\0A\settings.ini", "; x`nupscaler = fsr`nframe_generation = 2x`n"); [IO.File]::WriteAllText("$tmp\runs\r\victory.log", 'all well'); Copy-Item "$tmp\settings\0A\settings.ini" "$tmp\runs\r\data\0A"; Test-Picture $c 'r'; $script:said.Count
        [IO.File]::WriteAllText("$tmp\runs\r\data\0A\settings.ini", 'upscaler = default'); [IO.File]::WriteAllText("$tmp\runs\r\victory.log", 'dlss  FSR not there: LARP_FSR_PATH unset'); Test-Picture $c 'r'; $script:said.Count
    } 0, 2
    Test 'a wrong setting is told apart from a wrong PC' {
        $script:n = 0; function Start-Flight { $script:n++ }; function Complete-Flight { @{ run = $null; code = 1; lost = $false; why = '' } }; function Say { }
        $x = Compare-Starts ([pscustomobject]@{ base = ''; logs = $tmp; runs = $tmp }) 't' (Get-Groups 'A:', 'B:') 6 'x'; $script:n, @($x.laps).Count
    } 2, 0
    Test 'the table is whole' { $r = 'A', 'A', 'B', 'B' | ForEach-Object { Lap @{ v = $_ } }; $t = @((Get-Table $null 't' (Get-Groups 'A:', 'B:') $r) -split "`r`n" | Where-Object { $_ -like '|*' }); $t.Count, (@($t | ForEach-Object { $_.Split('|').Count } | Sort-Object) -join ',') } 8, '11,11,11,11,12,12,12,12'
    Test 'laps held by the screen are named' { [bool](Get-Locked @((Lap @{ fps = 30.02 }), (Lap @{ fps = 29.99 }))), [bool](Get-Locked @((Lap @{ fps = 31 }), (Lap))) } 'True', 'False'
    Test 'the chain of waits' {
        # one round of 15 ms, three times: 1 works 4 ms and wakes 2, which works 6 ms and wakes 1, which then sleeps 5 ms by a timer; 3 works beside all the time
        $rows = New-Object 'Collections.Generic.List[ImproveLoop.Recorder+Row]'; $row = { param($t, $kind, $a, $b, $ip = 0) $x = New-Object ImproveLoop.Recorder+Row; $x.T = $t; $x.Kind = $kind; $x.A = $a; $x.B = $b; $x.Ip = $ip; $rows.Add($x) }
        & $row 0 0 3 0; & $row 1 0 0 2 1; for ($n = 0; $n -lt 3; $n++) { $t = 100 + 15000 * $n; & $row $t 1 1 0; & $row $t 0 1 0; & $row ($t + 2000) 2 1 0; & $row ($t + 4000) 1 2 1; & $row ($t + 4000) 0 2 0; & $row ($t + 4000) 0 0 1 1; & $row ($t + 10000) 1 1 2; & $row ($t + 10000) 0 1 0; & $row ($t + 10000) 0 0 2 1; & $row ($t + 10001) 0 0 1 1 }
        $f = New-Object ImproveLoop.TraceFile+Read; $f.From = 100; $f.To = 45101; $f.Hz = 1e6; $f.Rows = $rows; $f.What = @('work'); 1, 2, 3 | ForEach-Object { $f.Names[$_] = "t$_" }; & $row 45100 1 1 0; & $row 45100 0 1 0
        $c = $f.Walk(100, 45101, 1); [math]::Round($c.Threads[1].OnChain), [math]::Round($c.Threads[2].OnChain), [math]::Round($c.Threads[3].OnChain), [math]::Round($c.Outside), [math]::Round($c.Threads[3].Runs), $f.Presenter([long[]](1000, 16000, 31000)).Item1, $c.HandOvers
    } 12, 18, 0, 15, 45, 3, 9
    Test 'generated pictures are not taken for frames of the game' {
        # two threads take turns to hand over a picture every 10 ms, 1 ms each: t1 the game's own, the other one those of frame generation
        $rows = New-Object 'Collections.Generic.List[ImproveLoop.Recorder+Row]'; for ($n = 0; $n -lt 40; $n++) { foreach ($on in 1, 0) { $x = New-Object ImproveLoop.Recorder+Row; $x.T = 1000 + 10000 * $n + 1000 * (1 - $on); $x.Kind = 0; $who = 1 + $n % 2; if ($on) { $x.A = $who } else { $x.B = $who; $x.Ip = 1 }; $rows.Add($x) } }
        $f = New-Object ImproveLoop.TraceFile+Read; $f.From = 0; $f.To = 400000; $f.Hz = 1e6; $f.Rows = $rows; $f.What = @(); $f.Names[1] = 't1'; $f.Names[2] = 'XeSS-FG Presenter Thread 1'
        $p = $f.Presenter([long[]](0..39 | ForEach-Object { 1500 + 10000 * $_ })); $p.Item1, $p.Item2
    } 1, 0.5
    Test 'a clock that wandered is told' { @(Get-ClockWarning @(@{ clock = 100.0 }, @{ clock = 100.2 })).Count, @(Get-ClockWarning @(@{ clock = 126.0 }, @{ clock = 137.0 })).Count, ((Get-ClockWarning @(@{ clock = 100.0 }, @{ clock = 109.0 })) -match '9.0% apart').Count } 0, 2, 1
    Test 'call paths: who called what, and where it slept' {
        # 1 works 4 ms in lay_out < frame, wakes 2, sleeps in wait_for < frame; 2 works 6 ms in record < draw and wakes 1. Paths come as rows of their own, at the same moment
        $rows = New-Object 'Collections.Generic.List[ImproveLoop.Recorder+Row]'; $row = { param($t, $kind, $a, $b, $ip = 0) $x = New-Object ImproveLoop.Recorder+Row; $x.T = $t; $x.Kind = $kind; $x.A = $a; $x.B = $b; $x.Ip = $ip; $rows.Add($x) }
        & $row 0 1 1 0; & $row 0 0 1 0; & $row 5 0 0 2 1; & $row 2000 2 1 0 10; & $row 2000 3 1 0; & $row 4000 1 2 1; & $row 4000 0 2 0; & $row 4001 0 0 1 1; & $row 7000 2 2 0 20; & $row 7000 3 2 1; & $row 10000 1 1 2; & $row 10001 0 1 0; & $row 10001 3 1 2; & $row 10002 0 0 2 1; & $row 12000 1 1 0
        $paths = New-Object 'Collections.Generic.List[uint64[]]'; $paths.Add([uint64[]](10, 11)); $paths.Add([uint64[]](20, 21)); $paths.Add([uint64[]](12, 11)); $names = New-Object 'Collections.Generic.Dictionary[int,string]'; $names[1] = 'planner'; $names[2] = 'worker'
        $say = [Func[uint64, string]] { param($ip) @{ 10 = 'lay_out'; 11 = 'frame'; 12 = 'wait_for'; 20 = 'record'; 21 = 'draw' }[[int]$ip] }; $file = "$tmp\paths.trace"
        [ImproveLoop.TraceFile]::Save($file, [ImproveLoop.TraceFile]::Join($rows), $paths, $names, $say, 0, 12000, 1e6); $f = [ImproveLoop.TraceFile]::Load($file); $c = $f.Walk(0, 12000, 1, $true); $s = $f.Sum($c.RunPaths, 5)
        "$($s[0].Key) $([math]::Round($s[0].Value))", "$($s[1].Key) $([math]::Round($s[1].Value))", $f.Say(($c.Steps | Where-Object { $_.What -eq 'slept until worker woke it' } | Select-Object -First 1).Path, 5, $false), [math]::Round($f.Through('frame', 0, 12000, 5)[0].Item2)
    } 'record < draw 6', 'lay_out < frame 4', 'wait_for < frame', 6
    Test 'a start without its camera is flown again, a lost card is not' { (Test-Camera @{ lost = $false; why = 'The flyover failed: camera_not_on_route' }), (Test-Camera @{ lost = $true; why = 'camera_not_on_route' }), (Test-Camera @{ lost = $false; why = '' }) } $true, $false, $false
    Test 'one loop at a time' { $a = Get-Hold "$tmp\l"; $b = Get-Hold "$tmp\l"; $a.Close(); $d = Get-Hold "$tmp\l"; $d.Close(); [bool]$a, [bool]$b, [bool]$d } 'True', 'False', 'True'
    Test 'arguments keep their spaces' { Format-Arguments 'a b', '--x', 'C:\d e\', '' } '"a b" --x "C:\d e\\" ""'
    Test 'what it started ends with it when it is killed' {
        $f = "$tmp\child.txt"; $p = Start-Process powershell -PassThru -WindowStyle Hidden -ArgumentList ('-NoProfile -ExecutionPolicy Bypass -Command ". ''{0}''; if ([ImproveLoop.Native]::Together()) {{ $q = Start-Process cmd -PassThru -WindowStyle Hidden -ArgumentList ''/c ping -n 60 127.0.0.1''; [IO.File]::WriteAllText(''{1}'', $q.Id) }}; Start-Sleep 60"' -f $loop, $f)
        for ($i = 0; $i -lt 100 -and -not (Test-Path $f); $i++) { Start-Sleep -Milliseconds 200 }; Start-Sleep 1; $id = [int][IO.File]::ReadAllText($f); $before = [bool](Get-Process -Id $id -ErrorAction SilentlyContinue)
        Stop-Process -Id $p.Id -Force; Start-Sleep 2; $before, [bool](Get-Process -Id $id -ErrorAction SilentlyContinue)
    } 'True', 'False'
    Test 'setup does not wait for nobody' {
        $o = 'x' | powershell -NoProfile -ExecutionPolicy Bypass -File $loop setup; $LASTEXITCODE, [bool]("$o" -match 'nobody is here to ask') } 1, 'True'
    # --- our setup: the same in play and in the loop
    $ours = Join-Path $OurFolder 'settings.ini'; $pack = "$tmp\a pack"; foreach ($d in $pack, "$pack\wide-tiles") { [void][IO.Directory]::CreateDirectory($d) }; [IO.File]::WriteAllText("$pack\render.pack", '')
    Test 'which cards have the native renderer' { foreach ($g in 'AMD Radeon RX 6800', 'AMD Radeon RX 7900 XTX', 'AMD Radeon RX 9070 XT', 'AMD Radeon RX 5700 XT', 'AMD Radeon RX 580 Series', 'NVIDIA GeForce RTX 4070', 'Intel(R) Arc(TM) B580 Graphics', 'NVIDIA GeForce RTX 2080 Ti', 'Intel(R) UHD Graphics 770') { "$(Get-NativeCard $g)" } } 'rdna2', 'rdna3', 'rdna4', '', '', 'nvidia', 'intel', '', ''
    Test 'half a pack is none' { Test-Pack $pack; [IO.File]::WriteAllText("$pack\render.runs", ''); Test-Pack $pack; Test-Pack '' } 'False', 'True', 'False'
    Test 'our switches, native, through a path with a space' { $s = ConvertFrom-Switches (ConvertTo-Words (Get-OurSwitches $true $pack 'C:\b' 'C:\c d')); $s.LARP_DIRECT, ($s.LARP_PC_RENDER_PACK -eq "$pack\render.pack"), $s.LARP_DIRECT_CACHE, $s.Contains('LARP_JOBS_OWN'), $s.LARP_FSR_VERSION } '1', 'True', 'C:\c d\direct', 'False', '4.1'
    Test 'our switches, usual' { (Get-OurSwitches $false '' 'C:\b' 'C:\c').Contains('LARP_DIRECT') } 'False'
    Test 'our picture is FSR with XeSS frame generation' { $o = Read-Picture $ours; $o.upscaler, $o.upscaler_mode, $o.frame_generator, $o.frame_generation } 'fsr', 'performance', 'xess', '2x'
    Test 'our picture goes in twice and comes out again' {
        $i = "$tmp\s.ini"; $t = "; mine`r`nupscaler = off`r`nhud_scale = 150%`r`n"; [IO.File]::WriteAllText($i, $t); [bool]@(Compare-Picture $i); [void](Set-Picture $i ours); [void](Set-Picture $i ours)
        @(Compare-Picture $i).Count; (Read-Picture $i).hud_scale; [void](Set-Picture $i before); [IO.File]::ReadAllText($i) -ceq $t } 'True', '0', '150%', 'True'
    Test 'runs unlike ours are called so' {
        [void][IO.Directory]::CreateDirectory("$tmp\settings\T"); Copy-Item -LiteralPath $ours "$tmp\settings\T\settings.ini"; $q = [pscustomobject]@{ base = 'LARP_DIRECT=1'; resolution = '3840x2160'; console = 'series-x'; track = 'lap-day'; clock = 'fixed'; work = $tmp; title = 'T' }
        @(Get-Differences $q).Count; $q.base = ''; $q.resolution = '2560x1440'; $q.clock = 'free'; @(Get-Differences $q).Count } 0, 2
} finally { Remove-Item -LiteralPath $tmp -Recurse -Force -ErrorAction SilentlyContinue }
"$($script:done - $script:failed) of $script:done checks passed"; if ($script:failed) { exit 1 }
