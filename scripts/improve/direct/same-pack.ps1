# Does this PC make the same shader files as ours? Compares a folder of make-pack.ps1 with the fingerprints in expected\<card>.json: hashes only, nothing of the game.
#   .\same-pack.ps1 <folder> -Card rdna2          compare
#   .\same-pack.ps1 <folder> -Card rdna2 -Write   make the fingerprints (for us)
# The programs are counted in 256 parts, so that one more or less spoils one part and not all. A pack from another drive may have a few programs more or less; that is no fault.
# SPDX-License-Identifier: GPL-3.0-or-later
param([Parameter(Mandatory, Position = 0)][string]$Folder, [Parameter(Mandatory)][ValidateSet('rdna2', 'rdna3', 'rdna4', 'nvidia', 'intel')][string]$Card, [switch]$Write)
$ErrorActionPreference = 'Stop'; if (-not ('VodkaPack.Steps' -as [type])) { Add-Type -Path (Join-Path $PSScriptRoot 'pack.cs') -ReferencedAssemblies System.Core }
$p = New-Object VodkaPack.Pack (Join-Path $Folder 'render.pack'); try { $n = $p.Rows.Count; $parts = [VodkaPack.Steps]::Parts($p) } finally { $p.Close() }
$swap = [ordered]@{}; Get-ChildItem -LiteralPath (Join-Path $Folder 'wide-tiles') -File | Sort-Object Name | ForEach-Object { $swap[$_.Name] = [VodkaPack.Steps]::Sha([IO.File]::ReadAllBytes($_.FullName)).Substring(0, 16) }
$file = Join-Path $PSScriptRoot "expected\$(if ($Card -eq 'intel') { 'nvidia' } else { $Card }).json"      # (an Arc gets the same files)
if ($Write) { [void][IO.Directory]::CreateDirectory((Split-Path $file)); [IO.File]::WriteAllText($file, (([ordered]@{ programs = $n; parts = $parts; swap = $swap } | ConvertTo-Json) -replace "`r", '') + "`n"); "written: $n programs, $($swap.Count) files beside"; return }
if (-not (Test-Path -LiteralPath $file)) { "no fingerprints for $Card yet"; return }
$o = [IO.File]::ReadAllText($file) | ConvertFrom-Json; $same = 0; for ($i = 0; $i -lt 256; $i++) { if ($parts[$i] -eq $o.parts[$i]) { $same++ } }
if (-not $o.swap.'3c0e984537499224.pixel.dxil') {       # fingerprints from before the programs for hair and soft shadows (12/31): those are not compared
    $new = @(@($swap.Keys) | Where-Object { $_ -match '^(191ecaed66eea3b1|1d44a723bdebbf27|240cb516c1af0bc3|2d0cace65bc05bb2|3c0e984537499224|abd7a22106898c66|b4b0427232707598|b6df66af105d8b2d|edc43d3e658a4b9d)\.' }); $new | ForEach-Object { $swap.Remove($_) }
    if ($new) { "$($new.Count) files for hair and soft shadows are newer than our fingerprints for this card: not compared" }
}
$names = @($o.swap.PSObject.Properties.Name); $other = @(@($names) + @($swap.Keys) | Sort-Object -Unique | Where-Object { $swap[$_] -ne $o.swap.$_ })
"programs: $n here, $($o.programs) in ours; $same of 256 parts are the same to the bit"
"programs beside the pack: $(if ($other) { "$($names.Count - @($other | Where-Object { $_ -in $names }).Count) of $($names.Count) the same; not: $(($other | Select-Object -First 12) -join ', ')" } else { "all $($names.Count) the same to the bit" })"
if ($same -eq 256 -and -not $other) { 'SAME: this is what our PC makes too.' }
elseif ($same -ge 200) { 'NEARLY: a few programs more, less or different. Usual when the drive saw other places, or with another version of dxc (the programs beside the pack).' }
else { 'NOT THE SAME: another state of the source, another build of the game, or other options. It may work all the same, but it is not what our PC makes.' }
