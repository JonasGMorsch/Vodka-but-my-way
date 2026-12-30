# Starts the game to play it, with the best build you have and the switches that were kept. Windows PowerShell 5.1, nothing to install.
#   .\manual.ps1              the best build (builds.local.json says which)
#   .\manual.ps1 -List        your builds, with what they brought
#   .\manual.ps1 -Exe v8n     another one, for this time only
#   .\manual.ps1 -Picture ours    our picture settings into yours: FSR performance, XeSS frame generation 2x (settings.ini here); -Picture before: yours again
#   .\manual.ps1 -Usual       the usual (translating) renderer. The native renderer is what we play and measure, on every card that can run it; it needs a pack
#   .\manual.ps1 -Set LARP_PC_SORT=0,LARP_THIN_THREADS=8     switches of your own, for this time only
#   .\manual.ps1 -Show        starts nothing: says what it would do
# The first time it asks for your folders and keeps them in config.local.json, which stays on this PC. How to change the best build: README.md here.
# SPDX-License-Identifier: GPL-3.0-or-later
param([string]$Exe = '', [switch]$Usual, [string]$Resolution = '', [ValidateSet('series-s','series-x')][string]$Console = 'series-x', [ValidateSet('4.1','3.1')][string]$Fsr = '4.1',
    [string[]]$Set = @(), [ValidateSet('warn','info')][string]$LogLevel = 'warn', [ValidateSet('','ours','before')][string]$Picture = '', [switch]$NoSaveCopy, [switch]$List, [switch]$Show)
$ErrorActionPreference = 'Stop'
$here = $PSScriptRoot; $own = Join-Path $here 'config.local.json'; $mine = Join-Path $here 'builds.local.json'
function Read-Json($path) { [IO.File]::ReadAllText($path) | ConvertFrom-Json }
function Say($text) { Write-Host $text }
. (Join-Path $here 'ours.ps1')

# --- the folders of this PC
if (-not (Test-Path -LiteralPath $own)) {
    if ([Console]::IsInputRedirected) { throw "play\config.local.json is missing. Write it as config.example.json shows." }
    Say 'Your folders, once. They are kept in play\config.local.json and go nowhere else.'
    $c = [ordered]@{}
    $c.game  = Read-Host 'The game (the folder with its program)'
    $c.start = Read-Host "The game's program in it [game_scarlett_master.exe]"; if (-not $c.start) { $c.start = 'game_scarlett_master.exe' }
    $c.data  = Read-Host 'Vodka''s data folder (settings and saves)'
    $c.bin   = Read-Host 'The folder with your builds'
    $c.cache = Read-Host 'A folder for the caches (SSD, 40 GB free)'
    $c.pack  = Read-Host 'The pack of the Radeon native renderer (Enter: none yet)'
    $c.run_as = Read-Host 'The name the program runs under [vodka-play.exe]'; if (-not $c.run_as) { $c.run_as = 'vodka-play.exe' }
    [IO.File]::WriteAllText($own, ($c | ConvertTo-Json))
}
$c = Read-Json $own
foreach ($k in 'game','data','bin') { if (-not $c.$k -or -not (Test-Path -LiteralPath $c.$k)) { throw "config.local.json: '$k' is not a folder of this PC ($($c.$k))" } }

# --- the build
if (-not (Test-Path -LiteralPath $mine)) { throw 'No build is written down yet: .\build.ps1 -Name first makes one, as ours is built' }
$all = Read-Json $mine
if ($List) {
    foreach ($b in $all.builds) { Say ('{0} {1,-10} {2}  {3}' -f $(if ($b.name -eq $all.best) { '*' } else { ' ' }), $b.name, $b.made, $b.what); if ($b.numbers) { Say "             against $($b.against): $($b.numbers); long drive: $($b.long_drive)" } }
    return
}
$name = $(if ($Exe) { $Exe -replace '\.exe$','' } else { $all.best }); $b = $all.builds | Where-Object { $_.name -eq $name } | Select-Object -First 1
if (-not $b) { throw "no build is called '$name' (.\manual.ps1 -List)" }
$file = Join-Path $c.bin $b.file; if (-not (Test-Path -LiteralPath $file)) { throw "$($b.file) is not in the folder with your builds" }
$sha = (Get-FileHash -LiteralPath $file).Hash.Substring(0,8)
if ($b.sha -and $b.sha -ne $sha) { throw "$($b.file) is $sha and was written down as $($b.sha): another program under the same name. promote.ps1 writes it down anew." }

# --- the switches: the shared ones, the renderer's, the build's, yours. Nothing is taken over from the window this is started in.
$native = -not $Usual -and (Test-Pack "$($c.pack)"); $card = Get-NativeCard
if (-not $native -and -not $Usual -and ($card -or $c.pack)) {
    # Said and stopped, not passed over: people measured the usual renderer for days and took it for ours.
    throw "The Radeon native renderer is what we play and measure, and its pack is not here$(if ($c.pack) { " (config.local.json: 'pack' needs render.pack, render.runs and wide-tiles)" }). Make it once, from your own game: .\make-native.ps1 (it says what it needs; docs\improvement-loop\RADEON-NATIVE.md). Until then, or for the drive it asks for: .\manual.ps1 -Usual"
}
$e = Get-OurSwitches $native "$($c.pack)" $c.bin "$($c.cache)"
if ($b.switches) { foreach ($q in $b.switches.PSObject.Properties) { $e[$q.Name] = [string]$q.Value } }
$e.LARP_GAME_DIR = $c.game; $e.LARP_DATA_DIR = $c.data; $e.LARP_CACHE_DIR = $c.cache; $e.LARP_FSR_PATH = Join-Path $c.bin 'fsr'; $e.LARP_XESS_PATH = Join-Path $c.bin 'xess'
if (Test-Path -LiteralPath (Join-Path $c.bin 'shader-replace')) { $e.LARP_SHADER_REPLACE = Join-Path $c.bin 'shader-replace' }
$e.LARP_FSR_VERSION = $Fsr; $e.LARP_LOG = $LogLevel
if (-not $Resolution) {
    Add-Type 'using System; using System.Runtime.InteropServices; public class PlayScreen { [DllImport("user32.dll")] public static extern IntPtr GetDC(IntPtr h); [DllImport("gdi32.dll")] public static extern int GetDeviceCaps(IntPtr d, int i); }'
    $d = [PlayScreen]::GetDC([IntPtr]::Zero); $Resolution = '{0}x{1}' -f [PlayScreen]::GetDeviceCaps($d, 118), [PlayScreen]::GetDeviceCaps($d, 117)     # the main screen's own pixels, not the scaled ones
}
$e.LARP_RESOLUTION = $Resolution
foreach ($s in ($Set -split ',')) { if ($s) { $k, $v = $s -split '=', 2; $e[$k.Trim()] = "$v" } }
foreach ($k in @($e.Keys)) { $e[$k] = $e[$k].Replace('{bin}', $c.bin).Replace('{pack}', "$($c.pack)").Replace('{cache}', "$($c.cache)") }

Say "$name ($sha), $(if ($native) { 'Radeon native renderer' } else { 'usual renderer (translates)' }), $Resolution, FSR $Fsr, $Console"
$ini = Get-ChildItem -LiteralPath $c.data -Recurse -Depth 1 -Filter settings.ini -File -ErrorAction SilentlyContinue | Sort-Object LastWriteTime | Select-Object -Last 1 -ExpandProperty FullName
if ($Picture -and $ini -and -not $Show) { Say (Set-Picture $ini $Picture) } elseif ($Picture -and -not $ini) { Say 'picture: no settings.ini in the data folder yet. Start the game once first' }
$other = @(if ($ini) { Compare-Picture $ini }); if ($other) { Say "picture: $($other.Count) settings are not as we play (.\manual.ps1 -Picture ours):"; $other | ForEach-Object { Say "  $_" } } elseif ($ini) { Say 'picture: as we play' }
if ($Show) { foreach ($k in $e.Keys) { Say "$k=$($e[$k])" }; return }
$as = $c.run_as; $short = $as -replace '\.exe$',''
if (Get-Process -Name $short -ErrorAction SilentlyContinue) { throw 'The game or a test is still running.' }

# --- a copy of the saves, before anything is started
$saves = Get-ChildItem -LiteralPath $c.data -Directory -Recurse -Depth 2 -Filter saves -ErrorAction SilentlyContinue | Where-Object { $_.FullName -notmatch 'saves-copies' } | Select-Object -First 1
if ($saves -and -not $NoSaveCopy) {
    $to = Join-Path $c.data ('saves-copies\' + (Get-Date -Format 'yyyyMMdd-HHmmss')); New-Item -ItemType Directory -Force $to | Out-Null; Copy-Item -LiteralPath $saves.FullName $to -Recurse
    $n = @(Get-ChildItem -LiteralPath $saves.FullName -Recurse -File).Count; $m = @(Get-ChildItem -LiteralPath (Join-Path $to 'saves') -Recurse -File).Count
    if ($n -ne $m) { throw "the copy of the saves is not whole ($m of $n files): not starting" }
    Say "saves copied: $m files"
}

# --- the start. A window of low priority or few cores hands both on to the game: ours once had one core and 7 fps.
$self = Get-Process -Id $PID; $self.PriorityClass = 'Normal'
try { $self.ProcessorAffinity = [IntPtr][int64]([math]::Pow(2, [math]::Min(62, [Environment]::ProcessorCount)) - 1) } catch { }
Get-ChildItem env:LARP_* | ForEach-Object { Remove-Item "env:$($_.Name)" }
foreach ($k in $e.Keys) { if ($e[$k] -ne '') { [Environment]::SetEnvironmentVariable($k, $e[$k]) } }
$run = Join-Path $c.bin $as     # always the same name: AMD's driver keeps compiled shaders by it
if (-not (Test-Path -LiteralPath $run) -or (Get-FileHash -LiteralPath $run).Hash.Substring(0,8) -ne $sha) { Copy-Item -LiteralPath $file $run -Force }
$logs = Join-Path $here 'logs'; New-Item -ItemType Directory -Force $logs | Out-Null; $log = Join-Path $logs ("$name-" + (Get-Date -Format 'yyyyMMdd-HHmmss') + '.log')
Say "log: $log"
$line = '/d /s /c ""{0}" run "{1}" --execute --console {2} -- -skipToIIS > "{3}" 2>&1"' -f $run, (Join-Path $c.game $c.start), $Console, $log
$p = Start-Process -FilePath $env:ComSpec -ArgumentList $line -NoNewWindow -Wait -PassThru
$bad = @(Select-String -LiteralPath $log -Pattern ' ERROR |device (removed|is gone)|a pipeline that will not draw')
Say "closed ($($p.ExitCode)); lines to look at in the log: $($bad.Count)"; $bad | Select-Object -Last 5 | ForEach-Object { Say ('  ' + $_.Line.Substring(0, [math]::Min(200, $_.Line.Length))) }
