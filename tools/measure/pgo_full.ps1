# NOT DURING DEVELOPMENT (user, 12/25, twice): PGO comes last, when the owner says the code work is done.
# 12/25: profile-guided full build done so that the profile REACHES our code: training and final build from the same folder, source, target
# and release settings, only RUSTFLAGS differ. (12/24-12/25 builds used a profile of another folder: no name of our crates matched.)
# steps: gen (instrumented exe, bin\larp-134-v7gen.exe) | drive (setting gp7) | merge | use (bin\larp-134-<Name>.exe) ; usage: pgo_full.ps1 -Name v7pf [-Steps gen,drive,merge,use]
param([string]$Name = 'v7pf', [string]$Steps = 'gen,drive,merge,use', [string]$Prof = '@WORK@\pgo\v7b', [ValidateSet('fat','thin')][string]$Lto = 'fat', [int]$Units = 1)
# -Lto thin -Units 16: works on all threads (minutes; fat optimises the whole program on ONE thread). Each kind needs its own -Prof folder: these settings are in the names too.
$r = '@WORK@'; $b = "$r\GTA6\PrivateBuildV6\bin"; $s = "$r\victory-cache\scripts"; $repo = "$r\runners\vodka077v5-build"; $do = $Steps -split ','
function Stop-Here([string]$why) { "STOPPED: $why"; exit 1 }
function Invoke-Full([string]$tag, [string]$flags, [string]$dir) {
    if (Get-Process larp-134-v6 -EA 0) { Stop-Here 'the game is running' }
    $env:RUSTFLAGS = $flags; $env:CARGO_TARGET_DIR = "$r\runners\vodka077v5\$dir"; $env:CARGO_BUILD_TARGET = 'x86_64-pc-windows-msvc'; $t0 = Get-Date
    $env:CARGO_PROFILE_RELEASE_LTO = $Lto; $env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = "$Units"
    $x = "$env:CARGO_TARGET_DIR\x86_64-pc-windows-msvc\release\vodka.exe"
    & "$s\larp_build_watched.ps1" -Tag $tag -Jobs 34 -Repo $repo | Out-Null; $code = $LASTEXITCODE
    Remove-Item Env:RUSTFLAGS, Env:CARGO_TARGET_DIR, Env:CARGO_BUILD_TARGET, Env:CARGO_PROFILE_RELEASE_LTO, Env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS
    if ($code -or -not (Test-Path $x) -or (Get-Item $x).LastWriteTime -lt $t0) { Get-Content "$r\victory-cache\logs\larp-build-$tag.log" -Tail 4 | ForEach-Object { $_.Substring(0, [Math]::Min(300, $_.Length)) } | Out-Host; Stop-Here "$tag gave no new exe" }
    $w = @(Get-WinEvent -FilterHashtable @{LogName='System'; ProviderName='Microsoft-Windows-WHEA-Logger'; StartTime=$t0} -EA 0).Count
    "$tag built in $([int]((Get-Date) - $t0).TotalMinutes) min: $((Get-FileHash $x).Hash.Substring(0,8)), memory/CPU errors reported by Windows: $w" | Out-Host
    if ($w) { Stop-Here 'memory errors' }
    return $x
}
if ($do -contains 'gen') {
    New-Item -ItemType Directory -Force $Prof | Out-Null
    $x = Invoke-Full "v7gen$(if ($Lto -eq 'thin') {'-thin'})" "-C target-cpu=native -Cprofile-generate=$Prof --cfg=feature=`"pgo-flush`"" "target-pgogen$(if ($Lto -eq 'thin') {'-thin'})"
    Copy-Item $x "$b\larp-134-v7gen.exe" -Force
}
if ($do -contains 'drive') {
    if (Get-Process larp-134-v6 -EA 0) { Stop-Here 'the game is running' }
    Get-ChildItem $Prof -Filter *.profraw | Move-Item -Destination { "$Prof\before-$($_.Name).old" } -Force
    & "$b\ab_interleave.ps1" -Order 'gp7' -Track fast-drive-short -Tag 'gp7' | Out-Null
    "installed exe: $((Get-FileHash "$b\larp-134-v6.exe").Hash.Substring(0,8))"
}
if ($do -contains 'merge') {
    $raw = @(Get-ChildItem $Prof -Filter *.profraw | Where-Object Length -gt 1MB); if (-not $raw) { Stop-Here 'no raw profile written' }
    $raw | ForEach-Object { "$($_.Name) $([int]($_.Length/1MB)) MB $($_.LastWriteTime.ToString('HH:mm:ss'))" }
    $m = (Get-ChildItem "$HOME\.rustup\toolchains\1.98.1-*\lib\rustlib\*\bin\llvm-profdata.exe" | Select-Object -First 1).FullName
    & $m merge -o "$Prof\vodka.profdata" $raw.FullName; if ($LASTEXITCODE) { Stop-Here 'merge failed' }
    & $m show "$Prof\vodka.profdata" | Select-Object -First 6
}
if ($do -contains 'use') {
    $x = Invoke-Full $Name "-C target-cpu=native -Cprofile-use=$Prof\vodka.profdata" $(if ($Lto -eq 'thin') {'target-pgothin'} else {'target-pgofat'})
    $h = (Get-FileHash $x).Hash.Substring(0,8); Copy-Item $x "$b\larp-134-$Name.exe" -Force; Copy-Item $x "@WORK@/old\larp-134-$Name-$h.exe" -Force
    $d = "$r\victory-cache\xperf\pdb-$Name-$h"; New-Item -ItemType Directory -Force $d | Out-Null; Copy-Item $x, ($x -replace '\.exe$', '.pdb') $d
    $e = Get-Content "$r\victory-cache\logs\larp-build-$Name.log.err"; "functions compiled without counts: $(@($e -match 'no profile data available').Count), with counts of another shape: $(@($e -match 'hash mismatch|control flow').Count)"
}
exit 0
