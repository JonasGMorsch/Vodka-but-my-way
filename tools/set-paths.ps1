# The tools name five folders of the PC they were written on. This writes yours in their place, in all of them; run it again to change them.
#   .\set-paths.ps1 -Work <where builds, logs and results go> -Game <the game> -Data <vodka's data folder>
# Do not commit the result: `git checkout tools` takes it back. SPDX-License-Identifier: GPL-3.0-or-later
param([Parameter(Mandatory)][string]$Work, [string]$Game = '', [string]$Data = '')
$ErrorActionPreference = 'Stop'
$new = [ordered]@{ '@WORK@' = $Work.TrimEnd('\','/'); '@GAME@' = $Game.TrimEnd('\','/'); '@DATA@' = $Data.TrimEnd('\','/'); '@HOME@' = $env:USERPROFILE }
$n = 0
foreach ($f in Get-ChildItem -LiteralPath $PSScriptRoot -Recurse -File -Include *.py,*.ps1,*.sh) {
    if ($f.FullName -eq $PSCommandPath) { continue }
    $t = [IO.File]::ReadAllText($f.FullName); $u = $t
    foreach ($k in $new.Keys) { if ($new[$k]) { $v = $new[$k]; if ($f.Extension -ne '.ps1') { $v = $v.Replace('\','/') }; $u = $u.Replace($k, $v) } }
    if ($u -ne $t) { $b = [IO.File]::ReadAllBytes($f.FullName); $bom = $b.Length -gt 2 -and $b[0] -eq 0xEF -and $b[1] -eq 0xBB; [IO.File]::WriteAllText($f.FullName, $u, (New-Object Text.UTF8Encoding $bom)); $n++ }
}
"$n tools changed"
