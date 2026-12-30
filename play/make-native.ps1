# Makes the shader files of the Radeon native renderer for the card in this PC, out of your own game, and tells play and the test loop about them. One command, once.
#   .\make-native.ps1              all of it; cut off, it goes on where it stopped
#   .\make-native.ps1 -Show        starts nothing: what is there and what is missing
#   .\make-native.ps1 -Install      fetches the tools that are missing with Windows' own installer, then goes on
#   .\make-native.ps1 -Missing     adds the programs the game asked for in play and the files did not have (run it now and then)
#   .\make-native.ps1 -Again       makes the files anew, for instance after the source changed
#   -Card rdna2|rdna3|rdna4        for another card than the one in this PC;  -Lists <folder>  the lists of another cache;  -Out <folder>
# It needs: Rust, Python 3.9 or newer, the Windows SDK 10.0.26100 or newer (dxc), 6 GB free, and one drive with the usual renderer before. It says which is missing.
# The files hold the game's programs: they are yours alone. Never share or commit them. What each step does: docs\improvement-loop\RADEON-NATIVE.md
# SPDX-License-Identifier: GPL-3.0-or-later
param([ValidateSet('', 'rdna2', 'rdna3', 'rdna4')][string]$Card = '', [string]$Lists = '', [string]$Out = '', [string]$Shaders = '', [int]$Threads = 0, [switch]$Again, [switch]$Missing, [switch]$Install, [switch]$Show)
$ErrorActionPreference = 'Stop'; . (Join-Path $PSScriptRoot 'ours.ps1'); . (Join-Path $PSScriptRoot 'tools.ps1')
$checkout = Split-Path $PSScriptRoot; $direct = Join-Path $checkout 'scripts\improve\direct'; $own = Join-Path $PSScriptRoot 'config.local.json'
$c = $(if (Test-Path -LiteralPath $own) { [IO.File]::ReadAllText($own) | ConvertFrom-Json }); $loop = Join-Path $checkout 'scripts\improve\config.local.json'; $l = $(if (Test-Path -LiteralPath $loop) { [IO.File]::ReadAllText($loop) | ConvertFrom-Json })
$need = @(); function Need([string]$What) { $script:need += $What }

# --- what is here
if (-not $Card) { $Card = Get-NativeCard; if (-not $Card) { Need 'an RX 6000, 7000 or 9000 card (or -Card for another PC)' } }
$tools = @(Get-MissingTools 'rust', 'msvc', 'sdk' -Install:$Install); $env:PATH = "$(Find-Tool 'rust');$env:PATH"; $dxc = Find-Tool 'sdk'
$py = $null; foreach ($x in @('py', '-3'), @('python')) { try { if ((& $x[0] @($x | Select-Object -Skip 1) -c 'import sys; print(sys.version_info >= (3, 9))' 2>$null) -eq 'True') { $py = $x; break } } catch { } }
if (-not $py) { Need 'Python 3.9 or newer (winget install Python.Python.3.12)' }
$caches = @(@($c.cache, $l.cache, "$env:LOCALAPPDATA\larp\cache") | Where-Object { $_ })
if (-not $Lists) { $Lists = $caches | ForEach-Object { Join-Path $_ 'pipelines' } | Where-Object { (Test-Path -LiteralPath "$_\created-pipelines.bin") -and (Test-Path -LiteralPath "$_\created-shaders.bin") -and (Get-Item -LiteralPath "$_\created-shaders.bin").Length -gt 150MB } | Select-Object -First 1 }
if (-not $Lists) { Need "the list of the game's shaders: play once with the usual renderer until you stand in the world (play\manual.ps1 -Usual), or let the loop drive (loop.ps1 setup -Usual, then loop.ps1 noise)" }
if (-not $Shaders) { $Shaders = @($(if ($c.bin) { Join-Path $c.bin 'shader-replace' }), $l.shaders, (Join-Path $checkout 'target\release\shader-replace')) | Where-Object { $_ -and (Get-ChildItem -LiteralPath $_ -Filter *.dxil -ErrorAction SilentlyContinue | Select-Object -First 1) } | Select-Object -First 1 }
if (-not $Shaders) { Need 'the folder shader-replace beside your build (a build makes it: target\release\shader-replace), or -Shaders' }
if (-not $Out) { $Out = $(if ($c.pack) { $c.pack } elseif ($caches) { Join-Path $caches[0] "native-$Card" }) }; if (-not $Out) { Need '-Out, a folder for the files (or run play\manual.ps1 once: it asks for your folders)' }
if (-not $Threads) { $Threads = [math]::Max(1, [Environment]::ProcessorCount - 2) }

"card       $Card"; "lists      $Lists"; "shaders    $Shaders"; "dxc        $dxc"; "files to   $Out$(if ($Out -and (Test-Pack $Out)) { ' (whole)' })"
if ($tools) { ''; Show-MissingTools $tools '.\make-native.ps1' }; if ($need) { ''; 'Needed first:'; $need | ForEach-Object { "  - $_" } }; if ($Show) { return }; if ($tools -or $need) { exit 1 }
if (Get-Process -Name (@("$($c.run_as)".Replace('.exe', ''), "$($l.name)", 'vodka-play', 'vodka-loop', 'vodka') | Where-Object { $_ }) -ErrorAction SilentlyContinue) { 'The game is running. Close it first: this keeps the processor busy, and the game reads these files.'; exit 1 }
$free = (New-Object IO.DriveInfo ([IO.Path]::GetPathRoot([IO.Path]::GetFullPath($Out)))).AvailableFreeSpace / 1GB; if ($free -lt 6) { 'Only {0:0} GB free there; 6 at the least.' -f $free; exit 1 }
$me = Get-Process -Id $PID; if ("$($me.PriorityClass)" -ne 'Idle') { $me.PriorityClass = 'BelowNormal' }; $env:VODKA_DXC_DIR = $dxc; [void][IO.Directory]::CreateDirectory($Out)
function Invoke-Python { & $py[0] @($py | Select-Object -Skip 1) @args; if ($LASTEXITCODE) { throw "that did not work ($LASTEXITCODE): the lines above, and the step-*.log files in $Out" } }
function Build([string]$Folder, [string]$Target, [string]$What) {
    Write-Host "$What ..."; $e = "$Target\release\make-pack.exe"; Push-Location $Folder
    try { $was = $env:CARGO_TARGET_DIR, $env:CARGO_PROFILE_RELEASE_LTO, $env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS; $env:CARGO_TARGET_DIR = $Target; $env:CARGO_PROFILE_RELEASE_LTO = 'off'; $env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = '16'; $env:VODKA_SLOW_C = '1'     # (sound and unpacking do not matter here)
        $ErrorActionPreference = 'Continue'; & cargo build --release --locked -p hustler-pack -q 2>&1 | ForEach-Object { "$_" } | Where-Object { $_ -match '^error' } | Out-Host; if ($LASTEXITCODE) { throw "the build failed in $Folder" }
    } finally { $ErrorActionPreference = 'Stop'; $env:CARGO_TARGET_DIR, $env:CARGO_PROFILE_RELEASE_LTO, $env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = $was; Remove-Item env:VODKA_SLOW_C -ErrorAction SilentlyContinue; Pop-Location }
    $e
}
# (Each source tree has a target folder of its own: two in one mix without a word.)
$ours = Build $checkout (Join-Path $checkout 'target\make-pack') '[1 of 4] our pack maker'
if ($Missing) {
    if (-not (Test-Pack $Out)) { throw "there are no files yet in $Out" }
    $pc = @($caches | ForEach-Object { "$_\direct\pipelines\pc" }) | Where-Object { Test-Path -LiteralPath "$_\programs-wanted.bin" } | Select-Object -First 1; if (-not $pc) { 'Nothing was missing in play.'; return }
    $in = Join-Path $Out 'missing'; [void][IO.Directory]::CreateDirectory("$in\in"); Copy-Item "$pc\created.bin" "$in\in\created-pipelines.bin" -Force; Copy-Item "$pc\programs-wanted.bin" "$in\in\created-shaders.bin" -Force
    if ($Card -eq 'rdna2') { $env:LARP_AMD_FAST_FP = '1'; $env:LARP_KILLS_GO_ON = 'all' }
    & $ours --card $Card --without 'depth_of_field,vignette' "$in\in" "$in\small.pack" | Select-Object -Last 4; Remove-Item env:LARP_AMD_FAST_FP, env:LARP_KILLS_GO_ON -ErrorAction SilentlyContinue
    if (-not (Test-Path -LiteralPath "$in\small.pack")) { throw 'none of them could be made: send the hashes above in an issue' }
    $new = Join-Path $Out 'render.new.pack'; Invoke-Python "$checkout\tools\packs\add_programs.py" "$Out\render.pack" "$in\small.pack" $new
    Move-Item -LiteralPath "$Out\render.pack" "$Out\render.before.pack" -Force; Move-Item -LiteralPath $new "$Out\render.pack"; Remove-Item -LiteralPath "$Out\render.new.pipelines" -ErrorAction SilentlyContinue
    "Added. The files before: $Out\render.before.pack (delete it when the game looks right)."; return
}
$theirs = Build (Join-Path $checkout 'tools\pack-base') (Join-Path $checkout 'target\make-pack-base') '[2 of 4] the pack maker of Hustler AMD, for the programs that trace rays'
if ($Again) { foreach ($n in 'render.pack', 'render.pipelines', 'render.runs', 'render.pixels', 'render.reads', 'base.pack', 'base.pipelines') { Remove-Item -LiteralPath "$Out\$n" -ErrorAction SilentlyContinue }; foreach ($n in 'wide-tiles', 'wide-tiles-pengvin', 'cured') { if (Test-Path -LiteralPath "$Out\$n") { Remove-Item -LiteralPath "$Out\$n" -Recurse } } }
"[3 of 4] the shader files for $Card, 10 to 40 minutes"
Invoke-Python -u "$direct\make_pack.py" --lists $Lists --card $Card --base-maker $theirs --base-choice "$checkout\tools\pack-base\amd-choice.txt" --maker $ours --shaders $Shaders --out $Out --threads $Threads
# Nine programs after PengVIn. cards.json says for which family they are proven (in use) and for which they are a trial, in a folder of its own beside the one in use.
$trial = Join-Path $Out 'wide-tiles-pengvin'; $pengvin = "$(Invoke-Python "$direct\cards.py" state $Card)".Trim()
if ($pengvin -eq 'in use') { Invoke-Python "$direct\ported.py" --pack "$Out\render.pack" --out "$Out\wide-tiles" }
elseif ($pengvin -eq 'trial') {
    [void][IO.Directory]::CreateDirectory($trial); Copy-Item "$Out\wide-tiles\*" $trial -Force
    try { Invoke-Python "$direct\ported.py" --pack "$Out\render.pack" --out $trial } catch { "The trial with PengVIn's programs could not be made; everything else is fine. $_"; Remove-Item -LiteralPath $trial -Recurse }
}
if (-not (Test-Pack $Out)) { throw "the files are not whole: $Out" }
'[4 of 4] are they what our PC makes too?'
Invoke-Python "$direct\same_pack.py" $Out --card $Card
if ($c -and "$($c.pack)" -ne $Out) { $c | Add-Member pack $Out -Force; [IO.File]::WriteAllText($own, ($c | ConvertTo-Json)); 'play\config.local.json has them now.' }
''; 'Ready.'; '  To play:     .\manual.ps1 -Picture ours'; "  To measure:  ..\scripts\improve\loop.ps1 setup -Pack `"$Out`""
if (Test-Path -LiteralPath $trial) { "  A trial we would love to see, PengVIn's nine programs on this card: ..\scripts\improve\loop.ps1 ab `"ours:`" `"pengvin:LARP_PC_RENDER_SWAP=$trial`"  (look at the picture too, by day and by night). If it holds, everybody with this card can have them from the start: docs\my-way\CONTRIBUTE-BACK.md" }
'The first start compiles for your card, 10 to 60 minutes. Save your game first: this renderer is young.'
