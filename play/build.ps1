# Builds the program the way ours is built, from this checkout, and writes it down for manual.ps1.
#   .\build.ps1 -Name first           the full build, to play: one piece (fat LTO), clang for the C and C++ parts, for this processor. 10 to 40 minutes
#   .\build.ps1 -Name try1 -Quick     to judge a change by: 1 to 5 minutes. Compare quick with quick, and full with full
#   .\build.ps1 -Show                 builds nothing: what is here, what is missing
#   .\build.ps1 -Install              fetches the tools that are missing (Rust, Visual C++ build tools, clang, Windows SDK) with Windows' own installer
# clang is not optional: without it the program works, is slower, and the code gets the blame. The build itself stops without it too.
# A new build is not the best one yet: promote.ps1 decides that, but for the very first. More: docs\my-way\BUILD.md
# SPDX-License-Identifier: GPL-3.0-or-later
param([string]$Name = '', [switch]$Quick, [switch]$Install, [switch]$Show, [string]$To = '')
$ErrorActionPreference = 'Stop'; . (Join-Path $PSScriptRoot 'tools.ps1')
$checkout = Split-Path $PSScriptRoot; $own = Join-Path $PSScriptRoot 'config.local.json'; $c = $(if (Test-Path -LiteralPath $own) { [IO.File]::ReadAllText($own) | ConvertFrom-Json })
$keys = 'rust', 'msvc', 'clang', 'sdk'; $missing = @(Get-MissingTools $keys)
if ($missing -and -not $Install -and -not $Show -and -not [Console]::IsInputRedirected) { Show-MissingTools $missing '.\build.ps1'; $Install = (Read-Host 'Fetch them now? [Y/n]') -notmatch '^[nN]' }
if ($missing -and $Install) { $missing = @(Get-MissingTools $keys -Install) }
foreach ($k in $keys) { '{0,-34} {1}' -f $Tools[$k].name, $(if ($f = Find-Tool $k) { $f } else { 'missing' }) }
if ($missing) { ''; Show-MissingTools $missing '.\build.ps1' }; if ($Show) { return }; if ($missing) { exit 1 }; if ($Install -and -not $Name) { 'All there.'; return }
if (-not $Name) { throw 'give the build a name: -Name first' }; if ($Name -notmatch '^[A-Za-z0-9._-]+$') { throw 'the name: letters, digits, . _ -' }
if (-not $To) { $To = "$($c.bin)" }; if (-not $To) { $To = Join-Path $checkout 'builds' }; [void][IO.Directory]::CreateDirectory($To)
if (Test-Path -LiteralPath (Join-Path $To "$Name.exe")) { throw "$Name.exe is in $To already. Take another name, so that old numbers stay true" }
if (Get-Process -Name (@("$($c.run_as)".Replace('.exe', ''), 'vodka-play', 'vodka-loop') | Where-Object { $_ }) -ErrorAction SilentlyContinue) { 'The game or a test is running. A build beside it spoils both.'; exit 1 }
$free = (New-Object IO.DriveInfo ([IO.Path]::GetPathRoot($checkout))).AvailableFreeSpace / 1GB; if ($free -lt 15) { 'Only {0:0} GB free on the drive of the checkout; 15 at the least.' -f $free; exit 1 }
$commit = "$(& git -C $checkout rev-parse --short HEAD 2>$null)"; if (& git -C $checkout status --porcelain 2>$null) { $commit += ' with changes that are not committed' }

$clang = Find-Tool 'clang'; $env:PATH = "$(Find-Tool 'rust');$clang;$env:PATH"
$env:CC_PREFER_CLANG_CL_OVER_MSVC = '1'; Remove-Item env:VODKA_SLOW_C, env:CC -ErrorAction SilentlyContinue
$env:RUSTFLAGS = '-C target-cpu=native'; $env:CARGO_INCREMENTAL = '0'; $kind = $(if ($Quick) { 'quick' } else { 'full' })
$env:CARGO_TARGET_DIR = Join-Path $checkout "target\$kind"; $env:CARGO_PROFILE_RELEASE_LTO = $(if ($Quick) { 'off' } else { 'fat' }); $env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = $(if ($Quick) { '16' } else { '1' })
$log = Join-Path $To "$Name.build.log"; $me = Get-Process -Id $PID; if ("$($me.PriorityClass)" -ne 'Idle') { $me.PriorityClass = 'BelowNormal' }
"$kind build of $commit, log: $log"; $w = [Diagnostics.Stopwatch]::StartNew(); $ErrorActionPreference = 'Continue'; Push-Location $checkout
& cargo build --release --locked -p larp -j ([math]::Max(1, [Environment]::ProcessorCount - 2)) 2>&1 | ForEach-Object { "$_" } | Out-File -LiteralPath $log -Encoding utf8; $code = $LASTEXITCODE
Pop-Location; $ErrorActionPreference = 'Stop'
if ($code) { Select-String -LiteralPath $log -Pattern '^error' -Context 0, 8 | Select-Object -First 4 | ForEach-Object { "$_" }; throw "the build failed: $log" }
$slow = @(Select-String -LiteralPath $log -Pattern 'WITHOUT clang'); if ($slow) { throw "clang was not used although it is here: $($slow[0].Line)" }
$made = Join-Path $env:CARGO_TARGET_DIR 'release'; Copy-Item (Join-Path $made 'vodka.exe') (Join-Path $To "$Name.exe"); if (Test-Path (Join-Path $made 'vodka.pdb')) { Copy-Item (Join-Path $made 'vodka.pdb') (Join-Path $To 'vodka.pdb') -Force }
$sr = Join-Path $To 'shader-replace'; [void][IO.Directory]::CreateDirectory($sr); Copy-Item (Join-Path $checkout 'target\shader-replace\*') $sr -Recurse -Force      # our hand-written shaders, compiled by the same build
'{0}.exe ({1}) after {2:0} minutes, with clang' -f $Name, (Get-FileHash -LiteralPath (Join-Path $To "$Name.exe")).Hash.Substring(0, 8), $w.Elapsed.TotalMinutes
if (-not (Test-Path -LiteralPath (Join-Path $To 'D3D12'))) { "Beside it the program needs Microsoft's, AMD's and Intel's files, once: ..\scripts\get-runtimes.ps1 -Destination `"$To`" -Components D3D12,FSR,XeSS,SDL3   (NVIDIA: leave -Components out)" }
if ($c -and -not (Test-Path -LiteralPath (Join-Path $PSScriptRoot 'builds.local.json'))) { & (Join-Path $PSScriptRoot 'promote.ps1') -File (Join-Path $To "$Name.exe") -Name $Name -What "$kind build of $commit" -Force; 'It is your first one: .\manual.ps1 starts it.' }
elseif ($c) { "To play it once: .\promote.ps1 -File `"$(Join-Path $To "$Name.exe")`" -Name $Name ... (README.md, 'Switch to a better build')" }
