<#
.SYNOPSIS
The improvement loop: the PC flies the same route again and again, tries one change at a time, keeps what helps and goes on.
.DESCRIPTION
    .\loop.ps1 setup                      once: where the build, the game and VIrage are
    .\loop.ps1 check                      starts nothing: is everything there, is the PC quiet enough
    .\loop.ps1 noise                      four starts of the same build: how much this PC differs from itself
    .\loop.ps1 improve                    takes candidates.json one by one; go on where it stopped by starting it again
    .\loop.ps1 improve -Status            what was kept, dropped and is left; starts nothing
    .\loop.ps1 status                     is a loop at work, and its last lines; starts nothing
    .\loop.ps1 ab "A:" "B:LARP_X=1"       two or more sets of switches (or builds: "B:exe=C:\path\vodka.exe"), -Starts 6
    .\loop.ps1 laps "A:" "B:LARP_PC_SORT=0"   one start, a switch turned between laps (switches of the Radeon native renderer only), -Laps 9
    .\loop.ps1 trace                      one start; what each frame waited for, thread by thread, and what ran meanwhile (asks for administrator rights)
    .\loop.ps1 trace "B:LARP_X=1"         the same with switches; -Thread <name> walks back from that thread; trace -Read <file> reads one again:
        -Frame 1                          the longest frame, step by step: who worked, who slept, in what code, who woke whom (2: the second longest)
        -Function <part of a name>        every call path through it, how long it worked and slept there; -Depth 30 shows whole paths
    .\loop.ps1 route <name> <points.txt>  makes a camera route from points anywhere on the map
    .\loop.ps1 report                     REPORT.md without names of people, PCs or folders, to post
Read docs/improvement-loop/README.md (people) or docs/improvement-loop/AGENT-GUIDE.md (agents) first. Windows PowerShell 5.1, which every Windows has; nothing to install but VIrage.
Every run starts a new game without a save. The loop never reads or writes a save, and works in a folder of its own outside the checkout.
Made to be run by agents: it never waits for a key when nobody is there, closes the game when it is cut off itself, and `improve` goes on where it stopped.
Exit codes: 0 done, 1 nothing measured or something missing, 3 another loop is at work.
SPDX-License-Identifier: GPL-3.0-or-later
#>
param(
    [Parameter(Position = 0)][ValidateSet('setup', 'check', 'status', 'noise', 'improve', 'ab', 'laps', 'trace', 'route', 'report', 'after')][string]$What = 'status',
    [Parameter(Position = 1, ValueFromRemainingArguments = $true)][string[]]$Rest = @(),
    # setup
    [string]$Exe, [string]$Game, [string]$Virage, [string]$Work, [string]$Data, [string]$Shaders, [string]$Settings, [string]$Sensors, [string]$Cache, [string]$Name,
    [string]$Pack, [switch]$Usual, [switch]$MyPicture,             # the Radeon native renderer's pack; or the usual renderer; your own settings.ini in place of ours
    [string]$Resolution = '3840x2160', [ValidateSet('series-x', 'series-s')][string]$Console = 'series-x',
    [ValidateSet('fixed', 'free')][string]$Clock = 'free',      # fixed: turbo off in Windows while the loop flies, put back after it. Steadier numbers
    [switch]$Elevate,                                           # ask for administrator rights for the sensors alone
    # runs
    [int]$Starts = 6, [int]$Laps = 9, [string]$Track = '', [string]$Group = '', [int]$Most = 99, [string]$Candidates = '', [int]$Hour = 12, [switch]$Status,
    # trace
    [int]$Seconds = 15, [string]$Thread = '', [string]$Read = '', [string]$Function = '', [int]$Frame = 0, [int]$Depth = 5
)
$ErrorActionPreference = 'Stop'
[Threading.Thread]::CurrentThread.CurrentCulture = [Globalization.CultureInfo]::InvariantCulture
$Here = $PSScriptRoot
$Checkout = Split-Path (Split-Path $Here)
$ConfigFile = Join-Path $Here 'config.local.json'               # ignored by Git: it has the paths of this PC
$GameExe = 'game_scarlett_master.exe'
$VirageUrl = 'https://github.com/VIrage-bench/VIrage/releases/tag/v0.7.3.post1'
$Runtimes = 'D3D12', 'dlss', 'fsr', 'xess', 'streamline', 'mfg', 'dlss-int8', 'plugins'   # folders the program looks for beside itself (scripts/get-runtimes.ps1 fetches them)
$RuntimePaths = [ordered]@{ LARP_FSR_PATH = 'fsr'; LARP_XESS_PATH = 'xess'; LARP_DLSS_PATH = 'dlss'; LARP_STREAMLINE_DIR = 'streamline'; LARP_DLSS_INT8_DIR = 'dlss-int8' }      # and has to be told of
# Switches the Radeon native renderer reads again while the game runs (LARP_PC_LIVE). All others are read once, at the start.
$Live = -split 'LARP_FG_LAYER LARP_FG_PATCHES LARP_PC_BY_CARD LARP_PC_FINER_MIB LARP_PC_FRAME_HELPERS LARP_PC_HOME_READS LARP_PC_HOME_SHADING LARP_PC_KNOWN_BUFFERS
LARP_PC_KNOWN_FRAMES LARP_PC_POOL_PACE_MS LARP_PC_RAYS_AHEAD LARP_PC_RAYS_BESIDE LARP_PC_RAYS_EARLY LARP_PC_RAYS_SPLIT LARP_PC_RUNS LARP_PC_SORT LARP_PC_TEXTURE_JOBS_US
LARP_PC_TEXTURE_WAIT_MS LARP_PC_VIEWS_TWICE LARP_PC_WAIT_COPIES LARP_PC_WAIT_ENDS LARP_PC_WAIT_PROGRAMS LARP_TITLE_BORROWED LARP_PC_RAYS_CAREFUL LARP_PC_RAYS_AT_ONCE LARP_PC_READS_RANK LARP_PC_WAITED_FIRST LARP_PC_FILES_AT_ONCE_MIB LARP_PC_NEW_MIB LARP_PC_IN_PLACE LARP_PC_READS_TOGETHER LARP_PC_UPSCALE_BESIDE LARP_PC_SHADOWS_BESIDE'
# In this order: what decides first. key, words, +1 = more is better, the least difference that counts.
$Measures = @(@('over50', 'frames over 50 ms', -1, 1.0), @('low1', '1% low', 1, 0.7), @('fps', 'fps', 1, 0.3), @('cpu', 'processor ms a frame', -1, 4.0), @('ram', 'GB of RAM', -1, 0.5))
$CardLost = [regex]"0x887A000[567]|DXGI_ERROR_DEVICE_(REMOVED|HUNG|RESET)|card's device is gone"
$script:LogFile = $null                                         # work\loop.log while something flies: for `status`, from any other window
$script:Turbo = $false
. (Join-Path $Checkout 'play\ours.ps1')                         # our switches and picture: the same as in play

if (-not ('ImproveLoop.Native' -as [type])) { Add-Type -Path (Join-Path $Here 'native.cs') -ReferencedAssemblies System.Core }

function Say([string]$Text) {
    Write-Host "$(Get-Date -Format 'HH:mm:ss') $Text"
    if ($script:LogFile) { [IO.File]::AppendAllText($script:LogFile, "$(Get-Date -Format 'yyyy-MM-dd HH:mm:ss') $Text`r`n") }
}
function Stop-Loop([string]$Text, [int]$Code = 1) { if ($Text) { Write-Host $Text }; throw (New-Object OperationCanceledException "exit:$Code") }
function Save-Text([string]$Path, [string]$Text) { [IO.File]::WriteAllText("$Path.new", $Text); if ([IO.File]::Exists($Path)) { [IO.File]::Replace("$Path.new", $Path, [NullString]::Value) } else { [IO.File]::Move("$Path.new", $Path) } }
function Read-Json([string]$Path) { [IO.File]::ReadAllText($Path) | ConvertFrom-Json }
function Get-Now { [Diagnostics.Stopwatch]::GetTimestamp() }

function Get-Config {
    if (-not (Test-Path -LiteralPath $ConfigFile)) { Stop-Loop 'not set up yet: .\loop.ps1 setup' }
    $c = Read-Json $ConfigFile
    $c | Add-Member runs (Join-Path $c.work 'runs') -Force; $c | Add-Member logs (Join-Path $c.work 'logs') -Force; $c
}

# ---- alone, and nothing left behind ------------------------------------------------------------------------------------------------------------------

# an open file that nobody else can open, or nothing. Windows lets go of it when this process ends, however it ends
function Get-Hold([string]$Path) { try { [IO.File]::Open($Path, 'OpenOrCreate', 'ReadWrite', 'None') } catch [IO.IOException] { } }

# Windows' switch for the processor's turbo (PERFBOOSTMODE of the power plan in use, on mains): what it is; with a value: set it
function Get-Boost($Value = $null) {
    if ($null -ne $Value) { [void](powercfg /setacvalueindex SCHEME_CURRENT SUB_PROCESSOR PERFBOOSTMODE $Value); [void](powercfg /setactive SCHEME_CURRENT) }
    $v = [regex]::Matches(((powercfg /qh SCHEME_CURRENT SUB_PROCESSOR PERFBOOSTMODE) -join "`n"), '0x([0-9a-fA-F]{8})\b')
    if ($v.Count -gt 1) { [Convert]::ToInt32($v[$v.Count - 2].Groups[1].Value, 16) }
}

# No turbo while the loop flies: a warm processor clocks lower than a cold one, and that is larger than most gains. What it was is written down first
# and always put back: by this process, or by another that waits for its end, or by the next loop.
function Start-FixedClock($c) {
    $f = Join-Path $c.work 'turbo-was.txt'
    if (-not (Test-Path -LiteralPath $f)) { $was = Get-Boost; if ($null -eq $was) { Say 'this Windows does not show its turbo switch: the clock stays free'; return }; Save-Text $f "$was" }
    Start-Process powershell -WindowStyle Hidden -ArgumentList ('-NoProfile -ExecutionPolicy Bypass -File "{0}" after {1}' -f (Join-Path $Here 'loop.ps1'), $PID)
    $script:Turbo = $true; if ((Get-Boost 0) -eq 0) { Say 'fixed clock: turbo off until the loop ends' } else { Say 'the turbo could not be turned off' }
}
function Restore-Clock($c) { $f = Join-Path $c.work 'turbo-was.txt'; if (Test-Path -LiteralPath $f) { [void](Get-Boost ([int][IO.File]::ReadAllText($f))); Remove-Item -LiteralPath $f } }

# started beside a loop with a fixed clock: waits for its end and puts the turbo back if it could not do so itself
function Invoke-After {
    $p = Get-Process -Id ([int]$Rest[0]) -ErrorAction SilentlyContinue; if ($p) { $p.WaitForExit() }
    $c = Get-Config; Start-Sleep 1; $h = Get-Hold (Join-Path $c.work 'loop.lock')          # held: the next loop is at work and puts it back at its end
    if ($h) { Restore-Clock $c; $h.Close() }
}

# before anything flies: one loop at a time, and its log
function Enter-Loop($c) {
    $script:Held = Get-Hold (Join-Path $c.work 'loop.lock')
    if (-not $script:Held) { Stop-Loop 'another loop is at work in this folder: .\loop.ps1 status' 3 }
    $script:LogFile = Join-Path $c.work 'loop.log'; Say "loop started: $What $($Rest -join ' ')"
    [void][ImproveLoop.Native]::SetThreadExecutionState(2147483651)                            # PC and screen stay awake while this process lives
    [ImproveLoop.Native]::Whole(); if ($c.clock -eq 'fixed') { Start-FixedClock $c }           # before Together: the process that puts the turbo back must outlive this one
    if (-not [ImproveLoop.Native]::Together()) { Say 'Windows did not tie the game to this process: if the loop is cut off, close the game by hand' }
    if (-not (Test-Setup $c)) { Stop-Loop '' }
}

function Show-Status {
    $c = Get-Config; $h = Get-Hold (Join-Path $c.work 'loop.lock'); if ($h) { $h.Close(); 'no loop is running' } else { 'a loop is at work' }
    $p = Join-Path $c.work 'loop.log'; if (Test-Path -LiteralPath $p) { Get-Content -LiteralPath $p -Tail 12 }
}

# ---- setup and checks --------------------------------------------------------------------------------------------------------------------------------

# the game's own settings.xml in a data folder of Vodka (<data>\<title>\storage\settings), the newest if there are several. Nothing else is read there
function Get-TitleSettings([string]$Folder) {
    if (-not $Folder -or -not (Test-Path -LiteralPath $Folder)) { return }
    Get-ChildItem -LiteralPath $Folder -Directory | ForEach-Object { Get-Item -LiteralPath (Join-Path $_.FullName 'storage\settings\settings.xml') -ErrorAction SilentlyContinue } |
        Sort-Object LastWriteTime | Select-Object -Last 1 -ExpandProperty FullName
}

function Read-Answer([string]$Given, [string]$Option, [string]$Words, [scriptblock]$Good) {
    while ($true) {
        if (-not $Given) {
            if ([Console]::IsInputRedirected -or [Environment]::CommandLine -match '(?i)\s-NonI') { Stop-Loop "nobody is here to ask. Give it as an option: -$Option ($Words)" }
            $Given = Read-Host $Words
        }
        $p = $Given.Trim().Trim('"'); $Given = ''
        if ($p -and (& $Good $p)) { return $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($p) }
        Write-Host "  not there: $p"
    }
}

function Invoke-Setup {
    $exe = Read-Answer $script:Exe 'Exe' 'The build to improve (vodka.exe)' { param($p) Test-Path -LiteralPath $p -PathType Leaf }
    $game = Read-Answer $script:Game 'Game' "The game folder (with $GameExe)" { param($p) Test-Path -LiteralPath (Join-Path $p $GameExe) }
    $virage = Read-Answer $script:Virage 'Virage' "The unpacked VIrage folder (with virage.exe; $VirageUrl)" { param($p) Test-Path -LiteralPath (Join-Path $p 'virage.exe') }
    $work = Read-Answer $script:Work 'Work' 'A folder for results and caches, outside the checkout, 40 GB free on an SSD' { $true }
    if ("$work\".StartsWith("$Checkout\", 'OrdinalIgnoreCase')) { Stop-Loop 'the folder for results must be outside the checkout: it gets caches and logs that must never be committed' }
    # The compiled ones; shaders\replace in the checkout is their source.
    $replace = @($script:Shaders, (Join-Path (Split-Path $exe) 'shader-replace')) | Where-Object { $_ -and (Get-ChildItem -LiteralPath $_ -Filter *.dxil -ErrorAction SilentlyContinue | Select-Object -First 1) } | Select-Object -First 1
    foreach ($d in 'runs', 'logs', 'cache', 'data', 'mods', 'stage') { [void][IO.Directory]::CreateDirectory((Join-Path $work $d)) }
    # VIrage starts a new game with the settings the game itself has written before; without them it does not start.
    $xml = @($script:Data, $env:LARP_DATA_DIR, (Join-Path (Split-Path $exe) 'data'), "$env:LOCALAPPDATA\larp\data") | ForEach-Object { Get-TitleSettings $_ } | Select-Object -First 1
    if (-not $xml) { $xml = Get-TitleSettings (Read-Answer '' 'Data' "Vodka's data folder (``vodka.exe config`` shows it; the game must have been played once)" { param($p) Get-TitleSettings $p }) }
    # In a folder with the title's number, as in the data folder: VIrage passes it on by that name, and under another name the game starts with its defaults.
    $from = Split-Path (Split-Path (Split-Path $xml)); $title = Split-Path $from -Leaf; $to = Join-Path $work "settings\$title"; [void][IO.Directory]::CreateDirectory("$to\storage\settings")
    Copy-Item -LiteralPath $xml "$to\storage\settings\settings.xml" -Force
    # Our picture settings, so that numbers of two PCs can stand side by side (docs/my-way/OUR-SETUP.md). -MyPicture: the person's own, copied; theirs stay as they are.
    $ini = "$to\settings.ini"; $theirs = "$from\settings.ini"; $ours = Join-Path $OurFolder 'settings.ini'
    if ($script:Settings) { $ours = $script:Settings } elseif ($MyPicture) { $ours = $theirs; if (-not (Test-Path -LiteralPath $theirs)) { Stop-Loop "there is no settings.ini of yours: $theirs" } }
    Copy-Item -LiteralPath $ours $ini -Force
    # The renderer: native where the card has it. Said and stopped, not passed over: people measured the usual one and took it for ours.
    $played = Join-Path $OurFolder 'config.local.json'; if (-not $Pack -and -not $Usual -and (Test-Path -LiteralPath $played)) { $script:Pack = "$((Read-Json $played).pack)" }; $card = Get-NativeCard (Get-Machine).gpu
    if ($script:Pack -and -not (Test-Pack $script:Pack)) { Stop-Loop "no whole pack: $($script:Pack) (needs render.pack, render.runs and wide-tiles; docs\improvement-loop\RADEON-NATIVE.md)" }
    if ($card -and -not $script:Pack -and -not $Usual) { Stop-Loop "This card has the Radeon native renderer, which is what we play and measure. Make its pack once: play\make-native.ps1 (docs\improvement-loop\RADEON-NATIVE.md), then give it here: -Pack <folder>. To measure the usual, translating renderer, or for the drive the pack is made from: -Usual" }
    $c = [ordered]@{ exe = $exe; game = $game; virage = $virage; work = $work; shaders = "$replace"; title = $title; resolution = $Resolution; console = $script:Console; sensors = $script:Sensors; elevate = [bool]$Elevate; clock = $Clock; track = 'lap-day'
        # AMD's driver keeps compiled shaders by the program's name: every build runs under this one. The name you play with has its shaders ready.
        name = $(if ($script:Name) { $script:Name -replace '\.exe$', '' } else { 'vodka-loop' }); cache = $(if ($script:Cache) { $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($script:Cache) } else { Join-Path $work 'cache' }); base = '' }
    if (Test-Path -LiteralPath $ConfigFile) { $c.base = "$((Read-Json $ConfigFile).base)" }     # switches for every start; written by hand they stay
    $renderer = 'LARP_DIRECT', 'LARP_PC_RENDER_PACK', 'LARP_PC_RENDER_SWAP', 'LARP_PC_RUNS_FILE'; $b = ConvertFrom-Switches $c.base
    if ($script:Pack) { $c.base = ConvertTo-Words (Join-Sets $b (Get-OurSwitches $true $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($script:Pack) (Split-Path $exe) $c.cache)) } elseif ($Usual) { foreach ($k in $renderer) { $b.Remove($k) }; $c.base = ConvertTo-Words $b }
    Save-Text $ConfigFile ($c | ConvertTo-Json); "written: $ConfigFile"; $c = Get-Config; New-LapRoutes $c; [void](Test-Setup $c)
}

# The last 45 s of VIrage's fast-drive, the densest streets of it, by night and by day. Made from the VIrage of this PC, so that nothing of it has to be copied into this repository.
function New-LapRoutes($c) {
    $P = Read-Points (Join-Path $c.virage 'tracks\zones\fast-drive.toml'); if ($P.Count -lt 460) { Stop-Loop "VIrage's fast-drive.toml is not as expected: $($P.Count) points" }
    $from = $P[$P.Count - 1][0] - 45; $lap = @($P | Where-Object { $_[0] -ge $from - 1e-6 } | ForEach-Object { , (@($_[0] - $from) + $_[1..5]) })
    [void](Save-Route $c 'lap-night' $lap 22); [void](Save-Route $c 'lap-day' $lap 12)
}

function Read-Points([string]$Path) {
    $n = '([-\d.]+)'; $m = [regex]::Matches([IO.File]::ReadAllText($Path), "(?m)^\s*\[\s*$n\s*,\s*$n\s*,\s*$n\s*,\s*$n\s*,\s*$n\s*,\s*$n\s*\]")
    , @($m | ForEach-Object { $g = $_.Groups; , @(1..6 | ForEach-Object { [double]$g[$_].Value }) })
}

function Save-Route($c, [string]$Route, $Points, [int]$At = 12, [int]$Passes = 1) {
    $one = 1..$Passes | ForEach-Object { "[[passes]]`nname = `"lap$_`"`nhour = $At`nweather = `"sunny`"`n" }
    $rows = $Points | ForEach-Object { '    [' + (($_ | ForEach-Object { ([double]$_).ToString('0.000') }) -join ', ') + '],' }
    $f = Join-Path $c.work "$Route.toml"; Save-Text $f ("# made by scripts/improve/loop.ps1`n[route]`nmotion = `"camera`"`n`n" + ($one -join "`n") + "`n[path]`nsamples = [`n" + ($rows -join "`n") + "`n]`n"); $f
}

# points.txt: one point a line, `x y z pitch heading [seconds from the point before]`. Between them the camera moves evenly, ten points a second.
function Get-Path([string[]]$Lines) {
    $P = New-Object Collections.ArrayList; $t = 0.0
    foreach ($l in $Lines) {
        $v = @(-split ($l -replace '#.*') | Where-Object { $_ } | ForEach-Object { [double]$_ }); if (-not $v.Count) { continue }
        if ($v.Count -notin 5, 6) { Stop-Loop "5 or 6 numbers a line: $l" }
        if ($P.Count) { $t += $(if ($v.Count -eq 6) { $v[5] } else { 3.0 }) }
        [void]$P.Add(@($t) + $v[0..4])
    }
    if ($P.Count -lt 2) { Stop-Loop 'two points at least' }
    $out = New-Object Collections.ArrayList; $round = { param($x) (($x % 360) + 540) % 360 - 180 }     # the short way round
    for ($k = 1; $k -lt $P.Count; $k++) {
        $a = $P[$k - 1]; $b = $P[$k]; $turn = & $round ($b[5] - $a[5]); $n = [math]::Max(1, [math]::Round(($b[0] - $a[0]) * 10))
        for ($i = 0; $i -lt $n; $i++) { $f = $i / $n; [void]$out.Add(@(0..4 | ForEach-Object { $a[$_] + ($b[$_] - $a[$_]) * $f }) + @(& $round ($a[5] + $turn * $f))) }
    }
    [void]$out.Add($P[$P.Count - 1]); , $out.ToArray()
}

function Invoke-Route {
    $c = Get-Config; if ($Rest.Count -lt 2) { Stop-Loop '.\loop.ps1 route <name> <points.txt>' }
    $p = Get-Path ([IO.File]::ReadAllLines($ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Rest[1])))
    '{0}  {1:0} s, {2} points. Fly it: -Track {3}' -f (Save-Route $c $Rest[0] $p $Hour), $p[$p.Count - 1][0], $p.Count, $Rest[0]
}

function Get-Running($c) { Get-Process -Name $c.name, 'vodka', 'vodka-continued', 'larp', 'virage' -ErrorAction SilentlyContinue | Select-Object -ExpandProperty ProcessName -Unique }

# what a reader needs to know of this PC. No names of people or computers
function Get-Machine {
    $p = Get-CimInstance Win32_Processor | Select-Object -First 1; $o = Get-CimInstance Win32_OperatingSystem
    [pscustomobject]@{ cpu = $p.Name.Trim(); cores = $p.NumberOfCores; threads = $p.NumberOfLogicalProcessors; ram = [math]::Round($o.TotalVisibleMemorySize / 1MB); os = "$($o.Caption) $($o.Version)"
        gpu = (Get-CimInstance Win32_VideoController | Where-Object PNPDeviceID -like 'PCI*' | ForEach-Object { "$($_.Name), driver $($_.DriverVersion)" }) -join '; ' }
}

# what the program needs next to it: from its own folder, else from the checkout, where get-runtimes.ps1 puts it
function Get-Beside([string]$Program) {
    $found = [ordered]@{}
    foreach ($d in $Checkout, (Split-Path $Program)) { foreach ($i in Get-ChildItem -LiteralPath $d) { if ($(if ($i.PSIsContainer) { $i.Name -in $Runtimes } else { $i.Extension -eq '.dll' })) { $found[$i.Name] = $i.FullName } } }
    $found
}

# The build under the name all builds share, in a folder of its own, with what belongs beside it: files copied, folders linked. -> the program
function New-Stage($c, [string]$Program) {
    $sha = [Security.Cryptography.SHA256]::Create().ComputeHash([Text.Encoding]::UTF8.GetBytes($Program.ToLowerInvariant())); $here = Join-Path $c.work ('stage\' + [BitConverter]::ToString($sha, 0, 4).Replace('-', ''))
    [void][IO.Directory]::CreateDirectory($here); $b = Get-Beside $Program
    foreach ($n in $b.Keys) { $to = Join-Path $here $n; if ([IO.File]::Exists($b[$n])) { [IO.File]::Copy($b[$n], $to, $true) } elseif (-not [IO.Directory]::Exists($to)) { [void](New-Item -ItemType Junction -Path $to -Target $b[$n]) } }
    $p = Join-Path $here "$($c.name).exe"; [IO.File]::Copy($Program, $p, $true); $p
}

# the lines of a settings.ini that decide how large the picture is drawn and how it is shown
function Get-Picture([string]$Ini) { if (Test-Path -LiteralPath $Ini) { Get-Content -LiteralPath $Ini | Where-Object { $_ -match '^\s*(upscaler|upscaler_mode|frame_generation|frame_generator)\s*=\s*(.+?)\s*$' } | ForEach-Object { "$($Matches[1]) = $($Matches[2])" } } }

function Get-Renderer($c) { if ((ConvertFrom-Switches $c.base)['LARP_DIRECT'] -eq '1') { 'Radeon native renderer' } else { 'usual renderer (translates)' } }
# what makes a run here another one than ours; the PC itself aside
function Get-Differences($c) {
    if ((Get-Renderer $c) -notmatch 'native') { 'usual renderer, not the Radeon native one' }
    if ($c.resolution -ne '3840x2160') { "output $($c.resolution), not 3840x2160" }; if ($c.console -ne 'series-x') { "$($c.console), not series-x" }
    if ($c.track -ne 'lap-day') { "route $($c.track), not lap-day" }
    $p = @(Compare-Picture "$($c.work)\settings\$($c.title)\settings.ini"); if ($p) { "$($p.Count) picture settings: $($p -join ', ')" }
}

function Test-Setup($c) {
    $ok = $true
    foreach ($x in @('the build', $c.exe), @('the game', "$($c.game)\$GameExe"), @('VIrage', "$($c.virage)\virage.exe"), @('the lap', "$($c.work)\lap-night.toml"), @('settings', "$($c.work)\settings\$($c.title)\storage\settings\settings.xml")) {
        $there = Test-Path -LiteralPath $x[1] -PathType Leaf; Write-Host ('{0,-10} {1}' -f $x[0], $(if ($there) { 'ok' } else { $ok = $false; "MISSING: $($x[1])" }))
    }
    if (-not $c.shaders) { $ok = $false; Write-Host 'shaders    MISSING: no shader-replace folder with .dxil files beside the build (setup -Shaders <folder>)' }
    $have = if (Test-Path -LiteralPath $c.exe) { @((Get-Beside $c.exe).Keys) }
    Write-Host ('runtimes   ' + $(if ($have -contains 'D3D12') { $have -join ', ' } else { 'no D3D12 folder beside the build: scripts\get-runtimes.ps1 -Destination <folder of the build> (the Radeon native renderer needs it, upscalers too)' }))
    $free = (New-Object IO.DriveInfo ([IO.Path]::GetPathRoot($c.work))).AvailableFreeSpace / 1GB
    Write-Host ('disk       {0:0} GB free{1}' -f $free, $(if ($free -lt 15) { $ok = $false; ': 15 at the least' }))
    $r = @(Get-Running $c); Write-Host ('running    ' + $(if ($r) { $ok = $false; ($r -join ', ') + ': close it first' } else { 'nothing in the way' }))
    $m = Get-Machine; Write-Host "this PC    $($m.cpu), $($m.threads) threads, $($m.ram) GB, $($m.gpu), $($m.os)"
    Write-Host ('cache      ' + $c.cache + $(if (-not (Test-Path -LiteralPath (Join-Path $c.cache 'pipelines'))) { ': empty, the first start compiles all shaders (setup -Cache <the cache you play with> -Name <the program you play with> saves that)' }))
    Write-Host "picture    output $($c.resolution), $((Get-Picture "$($c.work)\settings\$($c.title)\settings.ini") -join ', ')"
    Write-Host "renderer   $(Get-Renderer $c)"
    $d = @(Get-Differences $c); Write-Host ('conditions ' + $(if ($d) { "NOT ours, so do not put these numbers beside ours: $($d -join '; ') (docs\my-way\OUR-SETUP.md)" } else { 'as ours (docs\my-way\OUR-SETUP.md)' }))
    Write-Host ('sensors    ' + $(if ($c.sensors) { 'yes' } else { 'no: power and load are left out (setup -Sensors <LibreHardwareMonitorLib.dll> -Elevate)' }))
    Write-Host ('clock      ' + $(if ($c.clock -eq 'fixed') { 'fixed: turbo off while the loop flies' } else { 'free, full speed. Equal runs differ more that way: the turbo lasts for a time window and falls with heat. Run `noise` first; to prove a small gain: setup -Clock fixed' }))
    $ok
}

# ---- one start of the game ---------------------------------------------------------------------------------------------------------------------------

# NAME=value after NAME=value; a value may hold spaces (a path) and commas (a list)
function ConvertFrom-Switches([string]$Text) { $d = [ordered]@{}; foreach ($x in [regex]::Split($Text.Trim(), '[;,\s]+(?=[A-Za-z_]\w*=)')) { $k, $v = $x -split '=', 2; if ($null -ne $v) { $d[$k] = $v -replace '[; ,]+$' } }; $d }
function ConvertTo-Words($Set) { ($Set.Keys | ForEach-Object { "$_=$($Set[$_])" }) -join ' ' }
function Join-Sets { $d = [ordered]@{}; foreach ($s in $args) { foreach ($k in $s.Keys) { $d[$k] = $s[$k] } }; $d }
function Format-Arguments([string[]]$List) { ($List | ForEach-Object { if ($_ -match '[\s"]' -or $_ -eq '') { '"' + ($_ -replace '(\\*)"', '$1$1\"' -replace '(\\+)$', '$1$1') + '"' } else { $_ } }) -join ' ' }

function Test-Admin { ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator) }

# One start: a new game without a save, the route, and out
function Start-Flight($c, [string]$Label, $Set, [string]$Route) {
    if ($r = @(Get-Running $c)) { Stop-Loop "$($r -join ', ') is running: one game at a time" }
    $own = Join-Sets $Set; $program = $c.exe; if ($own.Contains('exe')) { $program = $own['exe']; $own.Remove('exe') }
    $staged = New-Stage $c $program
    Get-ChildItem Env: | Where-Object Name -match '^(LARP|VICTORY)_' | ForEach-Object { Remove-Item "Env:$($_.Name)" }
    $e = Join-Sets ([ordered]@{ LARP_GAME_DIR = $c.game; LARP_CACHE_DIR = $c.cache; LARP_DATA_DIR = "$($c.work)\data"; LARP_SHADER_REPLACE = $c.shaders; LARP_LOG = 'info'; NO_COLOR = '1'; LARP_RESOLUTION = $c.resolution;
        LARP_PERF_OVERLAY = '1'; LARP_HITCH_MS = '32'; LARP_LOG_HITCH_DETAIL = '1'; LARP_PC_RENDER_TIMES = '1'; LARP_MODS_DIR = "$($c.work)\mods"; LARP_MODS_DIR_ONLY = '1'; LARP_PIPELINE_WORKERS = "$([math]::Max(4, [Environment]::ProcessorCount - 2))" }) $(
        $p = [ordered]@{}; foreach ($k in $RuntimePaths.Keys) { $f = Join-Path (Split-Path $staged) $RuntimePaths[$k]; if (Test-Path -LiteralPath $f) { $p[$k] = $f } }; $p) $own
    foreach ($k in $e.Keys) { [Environment]::SetEnvironmentVariable($k, $(if ($e[$k] -ne '') { $e[$k].Replace('{work}', $c.work) })) }
    $toml = "$($c.work)\$Route.toml"; if (-not (Test-Path -LiteralPath $toml)) { $toml = $Route }
    # Left by a start that was cut off; VIrage refuses to start over it. Such a game may hold its files for a few seconds more.
    for ($i = 0; $i -lt 20 -and (Test-Path "$($c.work)\mods\virage*.dll"); $i++) { try { Remove-Item "$($c.work)\mods\virage*.dll" } catch { Start-Sleep 1 } }
    $s = @{ c = $c; label = $Label; set = $Set; old = @(Get-ChildItem -LiteralPath $c.runs -Directory | ForEach-Object Name); run = $null; log = $null; at = [long]0; seen = Get-Date; bad = $null; due = Get-Date; turn = 0; ram = [ImproveLoop.Counters]::RamUsed(); counters = (New-Object ImproveLoop.Counters); load = New-Object Collections.ArrayList; threads = New-Object Collections.ArrayList }
    if ($c.sensors) {
        $a = Format-Arguments '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "$Here\sensors.ps1", '-Dll', $c.sensors, '-Out', "$($c.logs)\sensors-$Label.csv", '-Process', $c.name       # it ends with the game
        if ($c.elevate -and -not (Test-Admin)) { try { Start-Process powershell -Verb RunAs -WindowStyle Hidden -ArgumentList $a } catch { Say 'no administrator rights for the sensors: this start goes without them' } } else { Start-Process powershell -WindowStyle Hidden -ArgumentList $a }
    }
    $s.p = Start-Process "$($c.virage)\virage.exe" -PassThru -NoNewWindow -WorkingDirectory $c.virage -RedirectStandardOutput "$($c.logs)\$Label.log" -RedirectStandardError "$($c.logs)\$Label.err.log" -ArgumentList (Format-Arguments '--track', $toml, '--executable', $staged,
        '--game', "$($c.game)\$GameExe", '--title-settings', "$($c.work)\settings\$($c.title)", '--tools', "$($c.virage)\tools", '--runs', $c.runs, '--cache', $c.cache, '--mods-dir', "$($c.work)\mods", '--env-prefix', 'LARP_', '--startup-timeout', '3600',
        '--max-background-cpu', '20', '--max-background-gpu', '20', '--arg=--console', "--arg=$($c.console)")
    [void]$s.p.Handle; $s                                                                      # asked for now, or there is no exit code later
}

# Once a second or so while it flies. Writes down the game's processor time and memory, and ends a start as soon as it is lost:
# its log is silent for two minutes (it writes every 5 to 10 s, while compiling too), or says that the card or the program is gone.
function Watch-Flight($s) {
    $c = $s.c; $now = Get-Date
    if ($now -ge $s.due) {
        $s.due = $now.AddSeconds(3); $g = Get-Process -Name $c.name -ErrorAction SilentlyContinue | Sort-Object WorkingSet64 | Select-Object -Last 1       # the largest: while it compiles it has helpers of the same name
        try {
            if ($g) {
                $u = $s.counters.Read($g.Id); [void]$s.load.Add((@((Get-Now), $g.Id, $g.TotalProcessorTime.TotalMilliseconds, ([ImproveLoop.Counters]::RamUsed() - $s.ram)) + $u) -join ',')
                if ($s.turn++ % 3 -eq 0) { $q = Get-Now; foreach ($t in [ImproveLoop.Threads]::Of($g)) { [void]$s.threads.Add("$q,$($t.Id),$($t.Ms),$($t.Name)") } }
            }
        } catch { }                                                                                # it ended just now
    }
    if (-not $s.log) {
        if (-not $s.run) { $s.run = Get-ChildItem -LiteralPath $c.runs -Directory | Where-Object Name -notin $s.old | Select-Object -Last 1 -ExpandProperty Name }
        if ($s.run -and (Test-Path -LiteralPath "$($c.runs)\$($s.run)\victory.log")) { $s.log = "$($c.runs)\$($s.run)\victory.log"; $s.seen = $now }
        return
    }
    if ($s.go -and -not $s.gone -and (Test-Path -LiteralPath "$($c.runs)\$($s.run)\scenario.jsonl")) {
        $p = [long]0; if ([ImproveLoop.Native]::Tail("$($c.runs)\$($s.run)\scenario.jsonl", [ref]$p).Contains('"name":"flight"')) { if (-not $s.flies) { $s.flies = $now } elseif (($now - $s.flies).TotalSeconds -ge 8) { [IO.File]::WriteAllText($s.go, ''); $s.gone = $true; Say "  recording $Seconds s" } }
    }
    $at = $s.at; $t = [ImproveLoop.Native]::Tail($s.log, [ref]$at); $s.at = $at
    if ($t) { $s.seen = $now; if (-not $s.bad -and ($CardLost.IsMatch($t) -or $t.Contains('panicked at'))) { $s.bad = $now; Say 'the log says that the card or the program is gone' } }
    if (($s.bad -and ($now - $s.bad).TotalSeconds -gt 10) -or ($now - $s.seen).TotalSeconds -gt 120) {
        if (-not $s.bad) { Say 'the game has said nothing for two minutes: it hangs. Closing it' }
        Get-Process -Name $c.name -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue; if (-not $s.p.WaitForExit(20000)) { $s.p.Kill() }; $s.seen = Get-Date
    }
}

# Did the game take the settings, and is the upscaler there that they ask for? If not, the numbers are of another picture.
function Test-Picture($c, [string]$Run) {
    $log = "$($c.runs)\$Run\victory.log"; if (-not $Run -or -not (Test-Path -LiteralPath $log)) { return }
    $want = @(Get-Picture "$($c.work)\settings\$($c.title)\settings.ini"); $got = @(Get-Picture "$($c.runs)\$Run\data\$($c.title)\settings.ini")
    if (($want -join ', ') -ne ($got -join ', ')) { Say "  WARNING: the game did not take the settings. Asked for: $($want -join ', '). It has: $($got -join ', ')" }
    if ("$want" -match 'upscaler = (fsr|dlss)' -and ($l = [IO.File]::ReadAllLines($log) | Where-Object { $_ -match "\b$($Matches[1]) not there" } | Select-Object -First 1)) { Say "  WARNING: the upscaler is missing, the picture is drawn in another way: $($l.Trim())" }
}

function Complete-Flight($s) {
    $c = $s.c; while (-not $s.p.WaitForExit(1000)) { Watch-Flight $s }
    if (-not $s.run) { $s.run = Get-ChildItem -LiteralPath $c.runs -Directory | Where-Object Name -notin $s.old | Select-Object -Last 1 -ExpandProperty Name }
    if ($s.load.Count) { [IO.File]::WriteAllLines("$($c.logs)\load-$($s.label).csv", [string[]](@('qpc,process,cpu_ms,ram_gb,clock,q3d,qcompute,qcopy,vram_gb') + $s.load)); [IO.File]::WriteAllLines("$($c.logs)\threads-$($s.label).csv", [string[]](@('qpc,id,ms,name') + $s.threads)) }
    $log = "$($c.runs)\$($s.run)\victory.log"; $lost = [bool]($s.run -and (Test-Path -LiteralPath $log) -and $CardLost.IsMatch([IO.File]::ReadAllText($log)))
    [IO.File]::AppendAllText("$($c.logs)\starts.csv", ('{0:yyyy-MM-dd HH:mm},{1},{2},{3},{4},"{5}"' -f (Get-Date), $s.label, $s.run, $s.p.ExitCode, $(if ($lost) { 'CARD LOST' }), (ConvertTo-Words $s.set)) + "`r`n")
    Test-Picture $c $s.run
    if ($lost) { Say "$($s.label): THE GRAPHICS CARD STOPPED ANSWERING. Waiting 60 s: Windows gives up after five of these in a minute."; Start-Sleep 60 }
    $why = ''; if ($s.run -and (Test-Path -LiteralPath "$($c.runs)\$($s.run)\run.json")) { $why = "$((Read-Json "$($c.runs)\$($s.run)\run.json").reason)" }
    if (-not $s.run) { $why = "$(Get-Content -LiteralPath "$($c.logs)\$($s.label).err.log", "$($c.logs)\$($s.label).log" | Where-Object { $_.Trim() } | Select-Object -Last 1)" }
    @{ run = $s.run; code = $s.p.ExitCode; lost = $lost; why = $why }
}

# ---- reading a run -----------------------------------------------------------------------------------------------------------------------------------

function Get-Mean($Values) { $v = @($Values | Where-Object { $null -ne $_ }); if ($v.Count) { ($v | Measure-Object -Average).Average } }
function Get-Spread($Values) { $m = Get-Mean $Values; [math]::Sqrt((@($Values) | ForEach-Object { ($_ - $m) * ($_ - $m) } | Measure-Object -Sum).Sum / (@($Values).Count - 1)) }

# VIrage from 1.0 on: when each lap began and ended is in run.json, and the engine's own frame times are in a file of each lap (generated pictures are not among them)
function Read-Passes([string]$D) {
    if (-not (Test-Path -LiteralPath "$D\run.json")) { return }; $hz = [double][Diagnostics.Stopwatch]::Frequency
    foreach ($p in @((Read-Json "$D\run.json").passes)) {
        if (-not $p.document -or -not $p.capture_start_qpc_ns -or -not $p.capture_end_qpc_ns -or $p.status -eq 'failed') { continue }
        $f = [IO.Path]::ChangeExtension((Join-Path $D $p.document), 'csv'); if (-not (Test-Path -LiteralPath $f)) { continue }
        $rows = @([IO.File]::ReadAllLines($f) | Where-Object { $_ -and $_[0] -ne '#' }); $at = [array]::IndexOf($rows[0].Split(','), 'dt_ms'); if ($at -lt 0) { continue }     # (remarks, then the names of the columns)
        $v = [double[]]@($rows | Select-Object -Skip 1 | ForEach-Object { [double]$_.Split(',')[$at] })
        @{ from = [long]([double]$p.capture_start_qpc_ns / 1e9 * $hz); to = [long]([double]$p.capture_end_qpc_ns / 1e9 * $hz); hz = $hz; frames = $v }
    }
}

# -> the laps of a run, each a table of numbers
function Read-Run($c, [string]$Run, [string]$Label) {
    $D = "$($c.runs)\$Run"; if (-not $Run) { return }; $own = @(); $P = $null
    if (-not (Test-Path -LiteralPath "$D\scenario.jsonl") -or -not (Test-Path -LiteralPath "$D\presents.csv")) {
        $own = @(Read-Passes $D); if (-not $own) { return }; $hz = $own[0].hz; $bounds = @($own | ForEach-Object { , @($_.from, $_.to) })
    } else {
        $ev = @([IO.File]::ReadAllLines("$D\scenario.jsonl") | Where-Object { $_.Trim() } | ForEach-Object { $_ | ConvertFrom-Json }); $hz = [double]$ev[0].qpc_hz; $b = $null; $bounds = @()
        foreach ($x in $ev) { if ($x.event -eq 'phase' -and $x.name -eq 'flight') { $b = [long]$x.qpc_ticks } elseif ($x.event -eq 'finish' -and $x.name -eq 'flyover' -and $b) { $bounds += , @($b, [long]$x.qpc_ticks); $b = $null } }
        $P = New-Object ImproveLoop.Presents "$D\presents.csv"
    }
    if (-not $bounds) { return }
    $lines = if (Test-Path -LiteralPath "$D\victory.log") { [IO.File]::ReadAllLines("$D\victory.log") } else { @() }
    $gen = [int](@($lines | Where-Object { $_.Contains(' generated') } | ForEach-Object { if ($_ -match 'frames shown, (\d+) generated') { [int]$Matches[1] } } | Select-Object -Last 1)[0] -gt 100)
    $loads = @(if (Test-Path -LiteralPath "$($c.logs)\load-$Label.csv") { Import-Csv -LiteralPath "$($c.logs)\load-$Label.csv" }); $n = 0
    foreach ($l in $bounds) {
        $n++; $v = if ($P) { [ImproveLoop.Presents]::Real($P.Between($l[0], $l[1], $hz), $gen) } else { $own[$n - 1].frames }; if ($v.Length -lt 50) { continue }
        $sum = ($v | Measure-Object -Sum).Sum; $r = @{ label = $Label; run = $Run; lap = $n; fps = 1000 * $v.Length / $sum; low1 = [ImproveLoop.Presents]::Low($v, .01); low01 = [ImproveLoop.Presents]::Low($v, .001)
            longest = ($v | Measure-Object -Maximum).Maximum; over50 = @($v | Where-Object { $_ -gt 50 }).Count; under30 = 100 * ($v | Where-Object { $_ -gt 33.4 } | Measure-Object -Sum).Sum / $sum }
        $near = @($loads | Where-Object { [long]$_.qpc -ge $l[0] - 5 * $hz -and [long]$_.qpc -le $l[1] + 5 * $hz } | Group-Object process | Sort-Object Count | Select-Object -Last 1 | ForEach-Object Group)
        $x = Get-Between $near $l[0]; $y = Get-Between $near $l[1]; if ($null -ne $x -and $null -ne $y) { $r.cpu = ($y - $x) / $v.Length }
        $r.ram = Get-Mean ($near | Where-Object { [long]$_.qpc -ge $l[0] -and [long]$_.qpc -le $l[1] } | ForEach-Object { [double]$_.ram_gb })
        $in = @($near | Where-Object { [long]$_.qpc -ge $l[0] -and [long]$_.qpc -le $l[1] }); foreach ($k in 'clock', 'q3d', 'qcompute', 'qcopy', 'vram_gb') { $r[$k] = Get-Mean ($in | ForEach-Object { if ("$($_.$k)") { [double]$_.$k } }) }
        $r.threads = Get-Busiest "$($c.logs)\threads-$Label.csv" $l[0] $l[1] $hz
        Add-Sensors $c $r $l[0] $l[1] $hz; Add-Waits $lines $r $l[0] $l[1] $hz; $r
    }
}

# the game's processor time at a moment between two readings
function Get-Between($Rows, [long]$T) {
    for ($i = 1; $i -lt $Rows.Count; $i++) { $a = $Rows[$i - 1]; $b = $Rows[$i]; if ([long]$a.qpc -le $T -and $T -le [long]$b.qpc) { return [double]$a.cpu_ms + ($T - [long]$a.qpc) * ([double]$b.cpu_ms - [double]$a.cpu_ms) / ([long]$b.qpc - [long]$a.qpc) } }
}

# the processor's clock in the laps: if it was not the same, the turbo is part of the result
function Get-ClockWarning($R) {
    $k = @($R | Where-Object { $_.clock } | ForEach-Object { [double]$_.clock } | Sort-Object); if ($k.Count -lt 2 -or $k[-1] -lt 1.01 * $k[0]) { return }
    '', ('**The processor''s clock was not the same in all laps: {0:0.0}% apart.** Turbo, power window or heat are part of these numbers; do not judge small gains by them. `setup -Clock fixed` holds the clock.' -f (100 * ($k[-1] / $k[0] - 1)))
}

# the threads that work most in a lap, in % of one processor thread
function Get-Busiest([string]$File, [long]$From, [long]$To, [double]$Hz) {
    if (-not (Test-Path -LiteralPath $File)) { return }; $a = @{}; $b = @{}
    foreach ($l in [IO.File]::ReadLines($File)) { $q, $id, $ms, $n = $l.Split(','); if ($q -match '^\d' -and [long]$q -ge $From -and [long]$q -le $To) { $v = @([long]$q, [double]$ms, $n); if (-not $a.ContainsKey($id)) { $a[$id] = $v }; $b[$id] = $v } }
    ($b.Keys | Where-Object { $b[$_][0] -gt $a[$_][0] } | ForEach-Object { [pscustomobject]@{ name = $(if ($b[$_][2]) { $b[$_][2] } else { "thread $_" }); share = 100 * ($b[$_][1] - $a[$_][1]) / (($b[$_][0] - $a[$_][0]) * 1000 / $Hz) } } |
        Sort-Object share -Descending | Select-Object -First 4 | ForEach-Object { '{0} {1:0}' -f $_.name, $_.share }) -join ', '
}

function Add-Sensors($c, $r, [long]$From, [long]$To, [double]$Hz) {
    $f = "$($c.logs)\sensors-$($r.label).csv"; if (-not (Test-Path -LiteralPath $f)) { return }
    $l = @(Get-Content -LiteralPath $f -Encoding UTF8); if ($l.Count -lt 3) { return }
    $h = $l[0].TrimStart([char]0xFEFF).Split(','); $rows = @($l[1..($l.Count - 1)] | ForEach-Object { , $_.Split(',') } | Where-Object { $_.Count -eq $h.Count -and [double]$_[0] * $Hz / 1e7 -ge $From -and [double]$_[0] * $Hz / 1e7 -le $To })
    foreach ($m in @('cpu_w', 'CPU Package\|Power'), @('cpu_load', 'CPU Total\|Load'), @('busiest', 'CPU Core Max\|Load'), @('gpu_w', 'GPU (Package|Core|Power)\|Power'), @('gpu_mhz', 'GPU Core\|Clock')) {
        $i = 0..($h.Count - 1) | Where-Object { $h[$_] -match $m[1] } | Select-Object -First 1; if ($null -ne $i) { $r[$m[0]] = Get-Mean ($rows | ForEach-Object { if ($_[$i] -and [double]$_[$i]) { [double]$_[$i] } }) }
    }
}

# What the log says between two moments: the card's work and gaps a frame, and what all threads together did in the long frames. This is where the next idea comes from.
function Add-Waits($Lines, $r, [long]$From, [long]$To, [double]$Hz) {
    $q = Get-Now; $now = [DateTime]::UtcNow; $b, $e = $From, $To | ForEach-Object { $now.AddSeconds(-($q - $_) / $Hz).ToString('yyyy-MM-ddTHH:mm:ss.ffffff') }; $n = $w = $g = 0.0; $T = @{}
    foreach ($l in $Lines) {
        if (-not ($l.Contains("card's time per frame") -or $l.Contains('all threads together')) -or [string]::CompareOrdinal($l, 0, $b, 0, 26) -lt 0 -or [string]::CompareOrdinal($l, 0, $e, 0, 26) -gt 0) { continue }
        if ($l -match 'over (\d+) frames.*?worked ([\d.]+) ms of ([\d.]+)') { $k = [double]$Matches[1]; $n += $k; $w += $k * [double]$Matches[2]; $g += $k * ([double]$Matches[3] - [double]$Matches[2]) }
        elseif (($i = $l.IndexOf('all threads together')) -ge 0) { foreach ($m in [regex]::Matches($l.Substring($i + 20), "[:,] ([a-zA-Z ']+?) ([\d.]+) ms")) { $T[$m.Groups[1].Value] += [double]$m.Groups[2].Value } }
    }
    if ($n) { $r.card = $w / $n; $r.gaps = $g / $n }
    $r.held = ($T.GetEnumerator() | Sort-Object Value -Descending | Select-Object -First 3 | ForEach-Object { '{0} {1:0}' -f $_.Key, $_.Value }) -join ', '
}

function Get-Table($c, [string]$Title, $Groups, $R) {
    $f = { param($x, $d = 1) if ($null -eq $x) { '-' } else { ([double]$x).ToString("F$d") } }
    $T = @('', "### $(Get-Date -Format 'yyyy-MM-dd HH:mm'), $Title", '', '| setting | laps | fps | 1% low | 0.1% low | longest ms | frames over 50 ms | processor ms a frame | card works, gaps (ms a frame) |', ('|' + '---|' * 9))
    $U = @('', '| setting | processor GHz | load % | busiest core % | processor W | RAM GB (what the start added on the PC) | card: drawing, compute, copy queue % | MHz | W | memory GB |', ('|' + '---|' * 10)); $base = $script:Nominal
    if (-not $base) { $base = $script:Nominal = (Get-CimInstance Win32_Processor | Select-Object -First 1).MaxClockSpeed / 1000 }
    foreach ($g in $Groups) {
        $q = @($R | Where-Object { $_.v -eq $g.name }); if (-not $q) { continue }; $a = { param($k, $d = 1) & $f (Get-Mean ($q | ForEach-Object { $_[$k] })) $d }; $ghz = Get-Mean ($q | ForEach-Object { if ($_.clock) { $_.clock * $base / 100 } })
        $T += "| $($g.name) | $($q.Count) | $(& $a fps) | $(& $a low1) | $(& $a low01) | $(& $a longest 0) (worst $(& $f ($q | ForEach-Object { $_.longest } | Measure-Object -Maximum).Maximum 0)) | $(& $a over50) | $(& $a cpu 0) | $(& $a card), $(& $a gaps) |"
        $U += "| $($g.name) | $(& $f $ghz 2) | $(& $a cpu_load 0) | $(& $a busiest 0) | $(& $a cpu_w 0) | $(& $a ram) | $(& $a q3d 0), $(& $a qcompute 0), $(& $a qcopy 0) | $(& $a gpu_mhz 0) | $(& $a gpu_w 0) | $(& $a vram_gb) |"
    }
    $T += $U; $T += Get-ClockWarning $R
    $T += ''; foreach ($g in $Groups) { $T += "- **$($g.name)**: ``$(if ($g.set.Count) { ConvertTo-Words $g.set } else { 'as it is' })``" }
    $T += '- each lap, in the order flown (fps / 1% low): ' + (($R | ForEach-Object { '{0} {1:0.0} / {2:0.0}' -f $_.v, $_.fps, $_.low1 }) -join ', ')
    foreach ($g in $Groups) { $q = $R | Where-Object { $_.v -eq $g.name -and $_.held } | Sort-Object { $_.longest } | Select-Object -Last 1; if ($q) { $T += "- in the long frames of $($g.name), ms of all threads: $($q.held)" } }
    foreach ($g in $Groups) { $q = $R | Where-Object { $_.v -eq $g.name -and $_.threads } | Select-Object -Last 1; if ($q) { $T += "- busiest threads of $($g.name), % of one processor thread: $($q.threads)" } }
    ($T -join "`r`n") + "`r`n"
}

# laps that are held by the screen's refresh rate say nothing of the setting
function Get-Locked($R) {
    foreach ($n in 30, 60) { if (@($R).Count -gt 1 -and @($R | Where-Object { [math]::Abs($_.fps - $n) -lt .15 }).Count * 2 -gt @($R).Count) { "- WARNING: most laps are at exactly $n fps: the screen holds them there. Use a screen with a higher refresh rate or a heavier setting; these numbers compare nothing" } }
}

# a: laps of what is kept, b: with the change -> verdict and why. A difference counts when it is larger than the laps differ among themselves.
function Get-Verdict($a, $b) {
    if (@($a).Count -lt 2 -or @($b).Count -lt 2) { return @{ verdict = 'failed'; why = 'fewer than two good laps on a side' } }
    $better = $small = $false; $why = @()
    foreach ($m in $Measures) {
        $key, $words, $sign, $least = $m; $x = @($a | ForEach-Object { if ($null -ne $_[$key]) { [double]$_[$key] } }); $y = @($b | ForEach-Object { if ($null -ne $_[$key]) { [double]$_[$key] } }); if ($x.Count -lt 2 -or $y.Count -lt 2) { continue }
        $gain = $sign * ((Get-Mean $y) - (Get-Mean $x)); $noise = [math]::Max($least, ((Get-Spread $x) + (Get-Spread $y)) / 2); $why += '{0} {1:0.0} -> {2:0.0}' -f $words, (Get-Mean $x), (Get-Mean $y)
        if ($gain -lt -$noise -and -not $better) { return @{ verdict = 'worse'; why = $why -join '; ' } }
        if ($gain -gt $noise) { $better = $true }
        if ($gain -gt 0 -and ($y | ForEach-Object { $sign * $_ } | Measure-Object -Minimum).Minimum -gt ($x | ForEach-Object { $sign * $_ } | Measure-Object -Maximum).Maximum) { $small = $true }
    }
    @{ verdict = $(if ($better) { 'kept' } elseif ($small) { 'small' } else { 'no change' }); why = $why -join '; ' }
}

# ---- comparing ---------------------------------------------------------------------------------------------------------------------------------------

# A B B A A B ...: neither side always comes first, and a slow drift of the PC falls on both
function Get-Order([int]$N, [int]$Count) { $o = @(); while ($o.Count -lt $Count) { $o += 0..($N - 1); $o += ($N - 1)..0 }; if ($Count) { $o[0..($Count - 1)] } }

# separate starts -> laps. A first one warms up and does not count: it may compile shaders.
# VIrage could not place its camera (2 of 45 starts here): nothing to do with the setting, so the start is flown once more
function Test-Camera($Flight) { -not $Flight.lost -and "$($Flight.why)" -match 'script_camera_not_created|camera_not_on_route' }

function Compare-Starts($c, [string]$Tag, $Groups, [int]$Count, [string]$Route) {
    $good = @(); $lost = $bad = 0; $i = 0
    foreach ($k in @($Groups.Count - 1) + @(Get-Order $Groups.Count $Count)) {
        $g = $Groups[$k]; $label = "$Tag-$i-$($g.name -replace '\W')"; Say "start $i of ${Count}: $($g.name)$(if (-not $i) { ' (warming up, not counted)' })"
        $set = Join-Sets (ConvertFrom-Switches $c.base) $g.set; $x = Complete-Flight (Start-Flight $c $label $set $Route)
        if (Test-Camera $x) { Say "  the test tool could not place its camera ($($x.why)): once more"; $label += '-again'; $x = Complete-Flight (Start-Flight $c $label $set $Route) }; $lost += [int]$x.lost; $L = @(if (-not $x.lost) { Read-Run $c $x.run $label })
        if (-not $L) {
            Say "  no lap came through (exit $($x.code)): $($x.why)  $($c.logs)\$label.log"; $bad++
            if ($bad -eq 2 -and $i -eq 1) { Say 'two starts and no lap: something else is wrong, not the setting. Stopped.'; break }
        } else {
            Say ('  {0:0.0} fps, 1% low {1:0.0}, longest {2:0} ms' -f $L[0].fps, $L[0].low1, $L[0].longest); if ($i) { foreach ($one in $L) { $one.v = $g.name; $good += $one } }
        }
        $i++
    }
    @{ laps = $good; lost = $lost }
}

# ONE start, a switch turned between laps while the game runs: the same start, memory and files for both, so it sees smaller differences than separate starts do
function Compare-Laps($c, [string]$Tag, $Groups, [int]$Count, [string]$Route) {
    foreach ($g in $Groups) { foreach ($k in $g.set.Keys) { if ($k -notin $Live) { Stop-Loop "$k is read at the start only: use ab" } } }
    $f = "$($c.work)\$Route.toml"; $at = [int][regex]::Match([IO.File]::ReadAllText($f), 'hour = (\d+)').Groups[1].Value; [void](Save-Route $c 'laps' (Read-Points $f) $at $Count)
    $file = "$($c.work)\live.txt"; $O = @(0) + @(Get-Order $Groups.Count ($Count - 1)); $turn = { param($i) $s = $Groups[$O[$i]].set; Save-Text $file ((($s.Keys | Where-Object { $s[$_] -ne '' } | ForEach-Object { "$_=$($s[$_])`n" }) -join '') + "`n") }
    & $turn 0; $label = "$Tag-laps"; $s = Start-Flight $c $label (Join-Sets (ConvertFrom-Switches $c.base) @{ LARP_PC_LIVE = $file }) 'laps'; $seen = $due = 0; $turned = $null
    while (-not $s.p.WaitForExit(500)) {
        Watch-Flight $s; $j = "$($c.runs)\$($s.run)\scenario.jsonl"; if (-not $s.run -or -not (Test-Path -LiteralPath $j)) { continue }
        $p = [long]0; $n = [regex]::Matches([ImproveLoop.Native]::Tail($j, [ref]$p), '"event":"finish","name":"flyover"').Count
        if ($n -gt $seen -and $n -lt $Count) { $seen = $n; & $turn $n; Say "lap $($n + 1): $($Groups[$O[$n]].name)"; if ($O[$n] -ne $O[$n - 1]) { $due++; $turned = Get-Date } }
        if ($turned -and ((Get-Date) - $turned).TotalSeconds -gt 4) {
            $turned = $null; $p = [long]0
            if ([regex]::Matches([ImproveLoop.Native]::Tail($s.log, [ref]$p), 'live switches: \w').Count -lt $due) {
                Say 'the game does not say that a switch was turned: this would compare a thing with itself. Closing it.'; Get-Process -Name $c.name -ErrorAction SilentlyContinue | ForEach-Object { [void]$_.CloseMainWindow() }
            }
        }
    }
    $x = Complete-Flight $s; $good = @(); foreach ($one in @(Read-Run $c $x.run $label)) { if ($one.lap -gt 1) { $one.v = $Groups[$O[$one.lap - 1]].name; $good += $one } }
    if (-not $good) { Say "  no lap came through (exit $($x.code)): $($x.why)  $($c.logs)\$label.log" }
    @{ laps = $good; lost = [int]$x.lost }
}

function Save-Result($c, [string]$Title, $Groups, $R, [string[]]$Extra) {
    $d = @(Get-Differences $c); $Extra = @($Extra) + "- Flown with: $(Get-Renderer $c)$(if ($d) { '. NOT our conditions: ' + ($d -join '; ') } else { ', our conditions' })$(if ($c.clock -ne 'fixed') { '. Free clock: equal runs differ more, compare with `noise`' })"
    $T = (Get-Table $c $Title $Groups $R) + ((@($Extra) + @(Get-Locked $R) | Where-Object { $_ }) -join "`r`n") + "`r`n"; $f = "$($c.work)\RESULTS.md"
    if (-not (Test-Path -LiteralPath $f)) {
        $m = Get-Machine; $T = "# Results of the improvement loop`r`n`r`n$($m.cpu), $($m.cores) cores, $($m.threads) threads, $($m.ram) GB RAM, $($m.gpu), $($m.os)`r`n" +
            "Output $($c.resolution), console profile $($c.console), processor clock $($c.clock); $((Get-Picture "$($c.work)\settings\$($c.title)\settings.ini") -join ', '). fps = the game's own frames. 1% low = 1000 / mean of the slowest 1% of frames in ms.`r`n$T"
    }
    [IO.File]::AppendAllText($f, $T); Write-Host $T
}

function Get-Groups([string[]]$Texts) {
    $G = @($Texts | ForEach-Object { $n, $s = $_ -split ':', 2; @{ name = $n; set = (ConvertFrom-Switches "$s") } })
    if ($G.Count -lt 2 -or @($G | ForEach-Object { $_.name } | Sort-Object -Unique).Count -lt $G.Count -or @($G | Where-Object { -not $_.name })) { Stop-Loop 'two settings at least, each with a name of its own: "A:" "B:LARP_X=1"' }
    , $G
}

# a tag is never used twice, even after a crash
function New-Tag($c, [string]$Kind = 't') { $f = "$($c.work)\tags.txt"; $n = 1; if (Test-Path -LiteralPath $f) { $n = 1 + [int][IO.File]::ReadAllText($f) }; [IO.File]::WriteAllText($f, "$n"); "$Kind$n" }
function Select-Side($R, [string]$Side) { @($R | Where-Object { $_.v -eq $Side }) }

function Invoke-Compare {
    $c = Get-Config; $G = Get-Groups $Rest; $route = $(if ($Track) { $Track } else { $c.track }); Enter-Loop $c; $tag = New-Tag $c
    if ($What -eq 'laps') { $x = Compare-Laps $c $tag $G $Laps $route; $title = "${tag}: one start, route $route" } else { $x = Compare-Starts $c $tag $G $Starts $route; $title = "${tag}: separate starts, route $route" }
    $extra = @($G | Select-Object -Skip 1 | ForEach-Object { $v = Get-Verdict (Select-Side $x.laps $G[0].name) (Select-Side $x.laps $_.name); "- $($_.name) against $($G[0].name): **$($v.verdict)** ($($v.why))" }); if ($x.lost) { $extra += "- THE CARD WAS LOST in $($x.lost) starts" }
    Save-Result $c $title $G $x.laps $extra; if (-not $x.laps) { Stop-Loop '' }
}

# What the frames of a recorded stretch hang on, walked back from the thread that hands over the pictures and from the one that works most (or from -Thread)
function Get-TraceText($File, $Presents, [string]$From) {
    $rec = [ImproveLoop.TraceFile]::Load($File); $lines = @(); $first = $null; $m = [long[]]@(); $sec = ($rec.To - $rec.From) / $rec.Hz; $frames = 0
    $by = [Tuple]::Create(0, 0.0); if ($Presents) { $shown = New-Object ImproveLoop.Presents $Presents; $m = $shown.Moments($rec.From, $rec.To); $by = $rec.Presenter($m); $frames = [math]::Round($m.Length * $(if ($by.Item1) { $by.Item2 } else { 1 })) }
    if ($frames -lt 2) { $lines += 'no pictures in this stretch: figures are for each second, not for each frame'; $frames = $sec }
    $lines += '{0:0.0} s recorded, {1:0} frames of the game''s own, {2:0.0} ms each. Everything below in ms a frame.{3}' -f $sec, $frames, ($sec * 1000 / $frames), $(if ($rec.What -match '^[^:]+\.exe$') { ' (No function names: the .pdb of the build was not beside it.)' })
    if ($Function) {
        $all = @($rec.Through($Function, $rec.From, $rec.To, $Depth)); $lines += '', "**Every path through ``$Function``**, all threads: works $((($all | Measure-Object Item1 -Sum).Sum / $frames).ToString('0.00')), sleeps $((($all | Measure-Object Item2 -Sum).Sum / $frames).ToString('0.00'))", '', '| works | sleeps | path, innermost first |', '|---|---|---|'
        $lines += $all | Select-Object -First 25 | ForEach-Object { "| $(($_.Item1 / $frames).ToString('0.00')) | $(($_.Item2 / $frames).ToString('0.00')) | $($_.Item3 -replace '\|', '/') |" }; return $lines -join "`r`n"
    }
    if ($Frame) {
        if (-not $by.Item1) { return ($lines + 'no thread that hands over pictures was found in this recording') -join "`r`n" }
        $own = $rec.Own($m, $by.Item1); $pick = 1..($own.Length - 1) | Sort-Object { $own[$_ - 1] - $own[$_] } | Select-Object -Skip ($Frame - 1) -First 1; $a = $own[$pick - 1]; $b = $own[$pick]; $c = $rec.Walk($a, $b, $by.Item1, $true); $at = { param($t) (($t - $a) * 1000 / $rec.Hz).ToString('0.00') }
        $lines += '', "**Frame number $Frame by length: $(& $at $b) ms,** $((($a - $rec.From) / $rec.Hz).ToString('0.000')) s into the recording. What it hung on, step by step, from the picture before to this one:", '', '| at ms | ms | thread | what | where (innermost first) |', '|---|---|---|---|---|'
        $steps = @($c.Steps); [array]::Reverse($steps); $lines += $steps | Where-Object { ($_.To - $_.From) * 1000 / $rec.Hz -ge .1 } | ForEach-Object { "| $(& $at $_.From) | $((($_.To - $_.From) * 1000 / $rec.Hz).ToString('0.00')) | $($c.Threads[$_.Thread].Name) | $($_.What) | $($rec.Say($_.Path, $Depth, $false) -replace '\|', '/') |" }
        $lines += '', "Steps under 0.1 ms are left out: $((($steps | Where-Object { ($_.To - $_.From) * 1000 / $rec.Hz -lt .1 } | ForEach-Object { ($_.To - $_.From) * 1000 / $rec.Hz } | Measure-Object -Sum).Sum).ToString('0.00')) ms in all."; return $lines -join "`r`n"
    }
    $busy = $rec.Walk($rec.From, $rec.To, 0); $starts = @(if ($From) { $rec.Names.GetEnumerator() | Where-Object Value -like "*$From*" | Select-Object -First 1 | ForEach-Object Key } else { $by.Item1; $busy.Start }) | Where-Object { $_ } | Select-Object -Unique
    if (-not $starts) { $lines += "no thread is called $From" }; $f = { param($v) ($v / $frames).ToString('0.00') }
    foreach ($id in $starts) {
        $c = $rec.Walk($rec.From, $rec.To, $id)
        if ($null -ne $first -and [math]::Abs($c.Outside - $first) -lt .02 * $sec * 1000) { $lines += '', "The chain behind $($c.Threads[$id].Name), which works most, is the same one."; continue }; $first = $c.Outside
        $lines += '', "**The chain behind $($c.Threads[$id].Name)**$(if (-not $From) { if ($id -eq $busy.Start) { ' (works most)' } else { ' (hands over the pictures)' } })", '', "- threads work one after the other: $(& $f $c.Runs)", "- waits that no thread of the game ended (the card, a timer, a file, Windows): $(& $f $c.Outside). Asleep there: $(($c.Threads.Values | Where-Object { $_.Sleeps -gt .05 * $frames } | Sort-Object Sleeps -Descending | Select-Object -First 5 | ForEach-Object { "$($_.Name) $(& $f $_.Sleeps)" }) -join ', ')",
            "- ready, but no processor was free or it had to wake up first: $(& $f $c.Ready)", "- taken off its processor by something else: $(& $f $c.Taken)", "- $([math]::Round($c.HandOvers / $frames)) times a frame one thread waits for the next", '', '| thread on the chain | ms a frame | what it ran |', '|---|---|---|'
        $lines += $c.Threads.Values | Where-Object { $_.OnChain -gt .1 * $frames } | Sort-Object OnChain -Descending | Select-Object -First 12 | ForEach-Object { "| $($_.Name) | $(& $f $_.OnChain) | $(($_.What.GetEnumerator() | Where-Object { $_.Key -and $_.Value -gt .05 * $frames } | Sort-Object Value -Descending | Select-Object -First 4 | ForEach-Object { "$($_.Key -replace '\|', '/') $(& $f $_.Value)" }) -join '; ') |" }
        $lines += '', '| ms a frame | the code on that chain, and who called it (innermost first) |', '|---|---|'
        $lines += $rec.Sum($c.RunPaths, $Depth) | Where-Object { $_.Value -gt .03 * $frames } | Select-Object -First 16 | ForEach-Object { "| $(& $f $_.Value) | $($_.Key -replace '\|', '/') |" }
        $lines += '', '| ms a frame | where the chain sleeps, and who called that |', '|---|---|'
        $lines += $rec.Sum($c.WaitPaths, $Depth) | Where-Object { $_.Value -gt .05 * $frames } | Select-Object -First 10 | ForEach-Object { "| $(& $f $_.Value) | $($_.Key -replace '\|', '/') |" }
    }
    $lines += '', '| all threads: name | works | waits for a processor | times a frame it is woken |', '|---|---|---|---|'
    $lines += $busy.Threads.Values | Sort-Object Runs -Descending | Select-Object -First 16 | ForEach-Object { "| $($_.Name) | $(& $f $_.Runs) | $(& $f $_.Ready) | $(($_.Switches / $frames).ToString('0.0')) |" }
    $lines -join "`r`n"
}

function Invoke-Trace {
    $c = Get-Config
    if ($Read) { $f = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Read); $p = "$f.presents.csv"; Get-TraceText $f $(if (Test-Path -LiteralPath $p) { $p }) $Thread; return }
    $sets = @(if ($Rest) { $Rest | ForEach-Object { $n, $x = $_ -split ':', 2; @{ name = $n; set = (ConvertFrom-Switches "$x") } } } else { @{ name = 'A'; set = [ordered]@{} } }); $route = $(if ($Track) { $Track } else { $c.track }); Enter-Loop $c; $tag = New-Tag $c 'trace'; $good = @(); $text = ''; $i = 0
    foreach ($g in $sets) {
        $label = "$tag-$i-$($g.name -replace '\W')"; $i++; $go = "$($c.logs)\$label.go"; $out = "$($c.logs)\$label.trace"; $program = $(if ($g.set.Contains('exe')) { $g.set['exe'] } else { $c.exe }); Say "${label}: one start with a trace"
        foreach ($try in 1, 2) {
            Remove-Item -LiteralPath $go, "$out.txt" -ErrorAction SilentlyContinue
            $a = Format-Arguments '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "$Here\trace.ps1", '-Process', $c.name, '-Go', $go, '-Out', $out, '-Pdb', (Split-Path $program), '-Seconds', "$Seconds"
            try { if (Test-Admin) { Start-Process powershell -WindowStyle Hidden -ArgumentList $a } else { Start-Process powershell -Verb RunAs -WindowStyle Hidden -ArgumentList $a } } catch { Stop-Loop 'a trace needs administrator rights, and Windows did not give them' }
            $s = Start-Flight $c $label (Join-Sets (ConvertFrom-Switches $c.base) @{ LARP_CARD_TIMES = '1' } $g.set) $route; $s.go = $go; $x = Complete-Flight $s; for ($k = 0; $k -lt 30 -and -not (Test-Path "$out*"); $k++) { Start-Sleep 1 }
            if ($try -eq 2 -or -not (Test-Camera $x)) { break }; Say "  the test tool could not place its camera ($($x.why)): once more"
        }
        if (-not (Test-Path -LiteralPath $out)) { Say "  no trace: $(Get-Content "$out.txt" -ErrorAction SilentlyContinue)  $($x.why)"; continue }
        Copy-Item -LiteralPath "$($c.runs)\$($x.run)\presents.csv" "$out.presents.csv"; foreach ($r in @(Read-Run $c $x.run $label)) { $r.v = $g.name; $good += $r }; $text += "`r`n#### $($g.name): what the frames wait for`r`n`r`n" + (Get-TraceText $out "$out.presents.csv" $Thread) + "`r`n"
        Say "  $out"
    }
    if (-not $text) { Stop-Loop '' }; Save-Result $c "${tag}: traced, route $route (tracing costs a little: compare these fps with nothing)" $sets $good $text
}

function Invoke-Noise {
    $c = Get-Config; Enter-Loop $c; $tag = New-Tag $c 'noise'; $G = @(@{ name = 'A'; set = [ordered]@{} }, @{ name = 'same'; set = [ordered]@{} }); $x = Compare-Starts $c $tag $G 4 $c.track; $m = $x.laps | ForEach-Object { $_.fps } | Measure-Object -Minimum -Maximum
    Save-Result $c "${tag}: the same build and switches four times" $G $x.laps $(if ($m.Count -gt 1) { "- **Nothing smaller than $(($m.Maximum - $m.Minimum).ToString('0.0')) fps is a result on this PC** (the largest difference between two equal starts)" } else { '- not enough laps' })
    if ($m.Count -lt 2) { Stop-Loop '' }
}

function Invoke-Improve {
    $c = Get-Config; $f = "$($c.work)\improve-state.json"; $S = @{ kept = ''; done = @() }; if (Test-Path -LiteralPath $f) { $j = Read-Json $f; $S = @{ kept = "$($j.kept)"; done = @($j.done) } }
    $all = @((Read-Json $(if ($Candidates) { $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Candidates) } else { "$Here\candidates.json" })).candidates)
    if (-not $Status) {
        Enter-Loop $c; $gpu = (Get-Machine).gpu; $route = $(if ($Track) { $Track } else { $c.track }); $flown = 0
        foreach ($x in $all | Where-Object { $_.name -notin $S.done.name -and (-not $Group -or $Group -in $_.for) }) {
            if ($flown -ge $Most) { break }
            $old = ConvertFrom-Switches $S.kept; $add = ConvertFrom-Switches $x.set; $new = Join-Sets $old $add; $base = ConvertFrom-Switches $c.base
            if ($x.direct -and -not (Join-Sets $base $old).Contains('LARP_DIRECT')) { Say "$($x.name): for the Radeon native renderer only, passed over"; continue }
            $on = Join-Sets $base $old; if (-not @($add.Keys | Where-Object { "$($on[$_])" -ne $add[$_] })) { Say "$($x.name): is in our set already, passed over"; continue }
            if ($x.card -and $gpu -notmatch $x.card) { Say "$($x.name): not for this card, passed over"; continue }
            $flown++; $tag = New-Tag $c 'im'; Say "== ${tag}: $($x.name) ($($x.set))"; $G = @(@{ name = 'kept'; set = $old }, @{ name = 'new'; set = $new }); $lost = 0
            foreach ($again in 0, 1) {
                if ($x.direct -and -not @($add.Keys | Where-Object { $_ -notin $Live })) {                   # one start, turned while it runs: finer
                    $was = [ordered]@{}; foreach ($k in $add.Keys) { $was[$k] = "$($old[$k])" }; $on = $c.PSObject.Copy(); $on.base = ConvertTo-Words (Join-Sets $base $old)
                    $r = Compare-Laps $on $tag @(@{ name = 'kept'; set = $was }, @{ name = 'new'; set = $add }) $Laps $route
                } else { $r = Compare-Starts $c $tag $G $Starts $route }
                $lost += $r.lost; if (-not $r.lost -or @($r.laps | ForEach-Object { $_.v } | Sort-Object -Unique).Count -eq 2) { break }; Say 'the card stopped answering; once more, for that happens without the change as well'
            }
            $v = Get-Verdict (Select-Side $r.laps 'kept') (Select-Side $r.laps 'new'); if ($lost) { $v.why = "THE CARD STOPPED ANSWERING in $lost starts; $($v.why)"; if ($v.verdict -ne 'worse') { $v.verdict = 'failed' } }
            if (-not $r.laps) { Stop-Loop 'nothing was measured: read the logs before going on' }
            if ($v.verdict -eq 'kept') { $S.kept = ConvertTo-Words $new }
            $S.done += [pscustomobject]@{ name = $x.name; verdict = $v.verdict; why = $v.why; set = $x.set; tag = $tag; look = [bool]$x.look }; Save-Text $f ($S | ConvertTo-Json -Depth 5)
            Save-Result $c "${tag}: candidate $($x.name)" $G $r.laps "- **$($v.verdict)**: $($v.why)"; Say "-> $($v.verdict): $($v.why)$(if ($v.verdict -eq 'kept' -and $x.look) { '. LOOK AT THE PICTURE before you play with it' })"
        }
    }
    Write-Host "`nkept so far: $(if ($S.kept) { $S.kept } else { 'nothing yet' })"
    foreach ($v in 'kept', 'small', 'no change', 'worse', 'failed') { $S.done | Where-Object { $_ -and $_.verdict -eq $v } | ForEach-Object { Write-Host ('  {0,-10} {1,-26} {2}' -f $v, $_.name, $_.why) } }
    $left = @($all | Where-Object { $_.name -notin $S.done.name } | ForEach-Object { $_.name }); Write-Host "to try: $(if ($left) { $left -join ', ' } else { 'none' })"
    $small = @($S.done | Where-Object { $_ -and $_.verdict -eq 'small' } | ForEach-Object { $_.set }); if ($small.Count -gt 1) { Write-Host "small gains may add up. Try them together:`n  .\loop.ps1 ab `"kept:$($S.kept)`" `"all:$("$($S.kept) $($small -join ' ')".Trim())`"" }
}

# takes out what names a person, a computer or a folder
function Remove-Names([string]$Text, $c) {
    foreach ($p in @($c.exe, $c.game, $c.virage, $c.work, $c.shaders, $c.sensors, $c.cache, $(if ($c.exe) { Split-Path $c.exe })) | Where-Object { $_ } | Sort-Object Length -Descending -Unique) { $Text = [regex]::Replace($Text, [regex]::Escape($p), '<folder>', 'IgnoreCase') }
    $Text = [regex]::Replace($Text, '[A-Za-z]:\\[^\s`|<>"]*', '<folder>'); $Text = [regex]::Replace($Text, '\\\\\?\\\S+', '<screen>')
    foreach ($n in $env:USERNAME, $env:COMPUTERNAME, $env:USERDOMAIN | Where-Object { $_ -and $_.Length -gt 2 }) { $Text = [regex]::Replace($Text, "\b$([regex]::Escape($n))\b", '<name>', 'IgnoreCase') }
    $Text
}

function Invoke-Report {
    $c = Get-Config; $f = "$($c.work)\RESULTS.md"; if (-not (Test-Path -LiteralPath $f)) { Stop-Loop 'no results yet' }
    Save-Text "$($c.work)\REPORT.md" (Remove-Names ([IO.File]::ReadAllText($f)) $c); "$($c.work)\REPORT.md"; 'Read it before you post it. Search the open issues and pull requests first.'
}

if ($MyInvocation.InvocationName -eq '.') { return }             # test-loop.ps1 takes the functions alone
$code = 0
try {
    switch ($What) {
        'setup' { Invoke-Setup } 'check' { if (-not (Test-Setup (Get-Config))) { $code = 1 } } 'status' { Show-Status } 'noise' { Invoke-Noise } 'improve' { Invoke-Improve } 'ab' { Invoke-Compare } 'laps' { Invoke-Compare } 'trace' { Invoke-Trace }
        'route' { Invoke-Route } 'report' { Invoke-Report } 'after' { Invoke-After }
    }
} catch { if ($_.Exception.Message -match '^exit:(\d+)$') { $code = [int]$Matches[1] } else { Say "failed: $_`r`n$($_.ScriptStackTrace)"; $code = 1 } }
finally { if ($script:Turbo) { Restore-Clock (Get-Config) } }
exit $code
