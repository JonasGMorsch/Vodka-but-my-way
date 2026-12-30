# Writes a new build down and makes it the one manual.ps1 starts, if it earned it. The build before stays, one word away.
#   .\promote.ps1 -File <vodka.exe> -Name v9a -What "one line" -Against v8o -Numbers "35.1 against 34.6 real fps, 1% low 30.4 against 30.0" -LongDrive passed
#   .\promote.ps1 -Back                      the build it was measured against is the best again
#   -Switches LARP_X=1,LARP_Y=0              what this build needs other than switches.json
#   -Force                                   although it was not measured or driven: says so in the list
# SPDX-License-Identifier: GPL-3.0-or-later
param([string]$File = '', [string]$Name = '', [string]$What = '', [string]$Against = '', [string]$Numbers = '', [string]$LongDrive = 'not yet', [string[]]$Switches = @(), [switch]$Back, [switch]$Force)
$ErrorActionPreference = 'Stop'
$mine = Join-Path $PSScriptRoot 'builds.local.json'; $own = Join-Path $PSScriptRoot 'config.local.json'
$all = $(if (Test-Path -LiteralPath $mine) { [IO.File]::ReadAllText($mine) | ConvertFrom-Json } else { [pscustomobject]@{ best = ''; builds = @() } })
function Save { [IO.File]::WriteAllText($mine, ($all | ConvertTo-Json -Depth 6)); Write-Host "best: $($all.best)" }
if ($Back) {
    $now = $all.builds | Where-Object { $_.name -eq $all.best } | Select-Object -First 1
    if (-not $now -or -not ($all.builds | Where-Object { $_.name -eq $now.against })) { throw 'there is no build before this one in the list' }
    $all.best = $now.against; Save; return
}
if (-not $File -or $Name -notmatch '^[A-Za-z0-9._-]+$') { throw 'give -File <vodka.exe> and -Name <letters, digits, . _ ->' }
if (-not (Test-Path -LiteralPath $own)) { throw 'run manual.ps1 once first: it asks for your folders' }
if ($all.builds | Where-Object { $_.name -eq $Name }) { throw "'$Name' is in the list already: take another name, so that old numbers stay true" }
if (-not $Force) {
    if (-not $Numbers -or -not $Against) { throw 'not measured: loop.ps1 ab "old:exe=..." "new:exe=..." first, then give -Against and -Numbers (or -Force)' }
    if ($LongDrive -eq 'not yet') { throw 'not driven: at least 3 minutes with info logs, then -LongDrive passed (or -Force)' }
}
$c = [IO.File]::ReadAllText($own) | ConvertFrom-Json; $to = Join-Path $c.bin "$Name.exe"
if ((Resolve-Path -LiteralPath $File).ProviderPath -ne $to) {       # (build.ps1 puts it there itself)
    if (Test-Path -LiteralPath $to) { throw "$Name.exe is in the folder already" }
    Copy-Item -LiteralPath $File $to
}
$s = [ordered]@{}; foreach ($x in ($Switches -split ',')) { if ($x) { $k, $v = $x -split '=', 2; $s[$k.Trim()] = "$v" } }
$all.builds = @($all.builds) + [pscustomobject]@{ name = $Name; file = "$Name.exe"; sha = (Get-FileHash -LiteralPath $to).Hash.Substring(0,8); made = (Get-Date -Format 'yyyy-MM-dd'); what = $What; against = $Against; numbers = $(if ($Numbers) { $Numbers } else { '' }); long_drive = $LongDrive; switches = [pscustomobject]$s }
$all.best = $Name; Save
