# What play\manual.ps1 and scripts\improve\loop.ps1 both know about our setup, so that playing and measuring are the same thing. Loaded by both; does nothing by itself.
# SPDX-License-Identifier: GPL-3.0-or-later
$OurFolder = $PSScriptRoot

# The card in this PC as make-pack.ps1 calls it, or nothing: a card the native renderer cannot run on yet, or one we do not know by name (then: make-native.ps1 -Card).
# It needs mesh shaders, ray tracing out of ordinary programs and Resizable BAR. RX 5000 and older and GTX lack the first two, RTX 20 the last.
function Get-NativeCard([string]$Gpu = '') {
    if (-not $Gpu) { $Gpu = (Get-CimInstance Win32_VideoController | ForEach-Object { $_.Name }) -join '; ' }
    if ($Gpu -match 'Radeon.*\bRX (6[3-9]|7[3-9]|90)\d\d') { @{ '6' = 'rdna2'; '7' = 'rdna3'; '9' = 'rdna4' }[$Matches[1].Substring(0, 1)] }
    elseif ($Gpu -match '\bRTX (3|4|5)0\d\d') { 'nvidia' } elseif ($Gpu -match '\bArc\b.*\b[AB]\d{3}') { 'intel' }
}

# Is this the folder make-pack.ps1 wrote? Without its wide-tiles shadows are striped, so half a pack is none
function Test-Pack([string]$Pack) { [bool]($Pack -and -not ('render.pack', 'render.runs', 'wide-tiles' | Where-Object { -not (Test-Path -LiteralPath (Join-Path $Pack $_)) })) }

# switches.json for one renderer, with the folders of this PC in it
function Get-OurSwitches([bool]$Native, [string]$Pack, [string]$Bin, [string]$Cache) {
    $sw = [IO.File]::ReadAllText((Join-Path $OurFolder 'switches.json')) | ConvertFrom-Json; $e = [ordered]@{}
    foreach ($p in $sw.both, $(if ($Native) { $sw.native } else { $sw.usual })) { foreach ($q in $p.PSObject.Properties) { $e[$q.Name] = [string]$q.Value } }
    if ($Native -and (Test-Path -LiteralPath (Join-Path $Pack 'render-rows.runs'))) { $e.LARP_PC_RUNS_FILE = '{pack}\render-rows.runs' }     # pixel programs' rows as well (docs/my-way/SHADERS.md)
    foreach ($k in @($e.Keys)) { if ($e[$k] -eq '') { $e.Remove($k) } else { $e[$k] = $e[$k].Replace('{bin}', $Bin).Replace('{pack}', $Pack).Replace('{cache}', $Cache) } }
    $e
}

function Read-Picture([string]$Ini) {
    $d = [ordered]@{}; if ($Ini -and (Test-Path -LiteralPath $Ini)) { foreach ($l in [IO.File]::ReadAllLines($Ini)) { if ($l -match '^\s*(\w+)\s*=\s*(.*?)\s*$') { $d[$Matches[1]] = $Matches[2] } } }; $d
}

# Where a settings.ini differs from ours, a line each
function Compare-Picture([string]$Ini) {
    $o = Read-Picture (Join-Path $OurFolder 'settings.ini'); $t = Read-Picture $Ini
    foreach ($k in $o.Keys) { if ("$($t[$k])" -ne $o[$k]) { "$k = $(if ($t[$k]) { $t[$k] } else { 'not set' }) (ours: $($o[$k]))" } }
}

# Our picture into a settings.ini, or what stood there before back again. Every other setting and all comments stay, both ways
function Set-Picture([string]$Ini, [ValidateSet('ours', 'before')][string]$To) {
    $kept = "$Ini.before-ours.json"; $lines = New-Object 'Collections.Generic.List[string]'
    if (Test-Path -LiteralPath $Ini) { $lines.AddRange([string[]][IO.File]::ReadAllLines($Ini)) }
    if ($To -eq 'ours') { $o = Read-Picture (Join-Path $OurFolder 'settings.ini'); $was = [ordered]@{} }
    else {
        if (-not (Test-Path -LiteralPath $kept)) { 'picture: nothing was kept, your settings stay as they are'; return }
        $o = [ordered]@{}; foreach ($p in ([IO.File]::ReadAllText($kept) | ConvertFrom-Json).PSObject.Properties) { $o[$p.Name] = $p.Value }
    }
    foreach ($k in $o.Keys) {
        $at = $lines.FindIndex([Predicate[string]] { param($l) $l -match "^\s*$k\s*=" })
        if ($To -eq 'ours') { $was[$k] = $(if ($at -ge 0) { $lines[$at] } else { $null }); $new = "$k = $($o[$k])" } else { $new = $o[$k] }
        if ($null -eq $new) { if ($at -ge 0) { $lines.RemoveAt($at) } } elseif ($at -ge 0) { $lines[$at] = $new } else { $lines.Add($new) }
    }
    if ($To -eq 'ours' -and -not (Test-Path -LiteralPath $kept)) { [IO.File]::WriteAllText($kept, ($was | ConvertTo-Json)) }     # the first time only: a second one would keep ours as theirs
    [IO.File]::WriteAllText("$Ini.part", ($lines -join "`r`n") + "`r`n"); Move-Item -LiteralPath "$Ini.part" $Ini -Force
    if ($To -eq 'ours') { 'picture: ours is in (back: .\manual.ps1 -Picture before)' } else { Move-Item -LiteralPath $kept "$kept.last" -Force; 'picture: yours is back' }
}
