# The programs our scripts need from outside: are they here, and how to get them. Loaded by build.ps1 and make-native.ps1; does nothing by itself.
# SPDX-License-Identifier: GPL-3.0-or-later
$Tools = [ordered]@{
    rust  = @{ name = 'Rust'; why = 'builds everything'; get = 'Rustlang.Rustup' }
    msvc  = @{ name = 'Visual C++ build tools'; why = 'linker and Windows libraries for Rust'; get = 'Microsoft.VisualStudio.2022.BuildTools'; more = '--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended' }
    clang = @{ name = 'clang (LLVM)'; why = 'the C and C++ parts, as in our builds. Without it the build takes the slower compiler and only prints a warning'; get = 'LLVM.LLVM' }
    sdk   = @{ name = 'Windows SDK 10.0.26100 or newer'; why = 'dxc, the shader compiler'; get = 'Microsoft.WindowsSDK.10.0.26100' }
}

# The folder a tool is in, or nothing. Looks where the installers put it too: a window that was open before does not know a new PATH
function Find-Tool([string]$Key) {
    $first = { param($Name, [string[]]$Folders) $c = Get-Command $Name -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1; if ($c) { Split-Path $c.Source } else { $Folders | Where-Object { Test-Path -LiteralPath (Join-Path $_ $Name) } | Select-Object -First 1 } }
    switch ($Key) {
        'rust' { & $first 'cargo.exe' @("$env:USERPROFILE\.cargo\bin") }
        'clang' { & $first 'clang-cl.exe' @($env:VODKA_CLANG_DIR, "$env:ProgramFiles\LLVM\bin" | Where-Object { $_ }) }
        'msvc' { $w = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"; if (Test-Path -LiteralPath $w) { & $w -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -latest -property installationPath | Select-Object -First 1 } }
        'sdk' {
            if ($env:VODKA_DXC_DIR) { $env:VODKA_DXC_DIR; return }
            Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64\dxc.exe" -ErrorAction SilentlyContinue | Where-Object { [version]$_.Directory.Parent.Name -ge [version]'10.0.26100.0' } |
                Sort-Object { [version]$_.Directory.Parent.Name } | Select-Object -Last 1 -ExpandProperty DirectoryName
        }
    }
}

# Which of these are missing; with -Install they are fetched with winget, Windows' own installer, from their makers
function Get-MissingTools([string[]]$Keys, [switch]$Install) {
    $missing = @($Keys | Where-Object { -not (Find-Tool $_) })
    if ($Install -and $missing) {
        if (-not (Get-Command winget -ErrorAction SilentlyContinue)) { throw 'winget is not here (it is in "App Installer" of the Microsoft Store)' }
        foreach ($k in $missing) {
            $t = $Tools[$k]; Write-Host "installing $($t.name): winget install $($t.get)"
            $a = @('install', '--id', $t.get, '-e', '--accept-source-agreements', '--accept-package-agreements'); if ($t.more) { $a += '--override', $t.more }; & winget @a | Out-Host
        }
        $missing = @($Keys | Where-Object { -not (Find-Tool $_) })
    }
    $missing
}
function Show-MissingTools([string[]]$Missing, [string]$Script) {
    'Missing:'; foreach ($k in $Missing) { "  - $($Tools[$k].name): $($Tools[$k].why)  (winget install $($Tools[$k].get))" }
    "  $Script -Install fetches them from their makers, with Windows' own installer. It may ask for administrator rights."
}
