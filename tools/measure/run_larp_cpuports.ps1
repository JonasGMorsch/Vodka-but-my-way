# Launched by PLAY-LARP-CPUPORTS-*.cmd: puts the cpu-ports build in as Larp\bin\larp.exe
# (1.3.1 stays as larp-131.exe; PLAY-LARP-131-SERIESS-1080P.cmd's runs then use this build too:
# copy larp-131.exe back over larp.exe to return), runs Series S, snapshots the log per run.
# AB_LARP_ENV="NAME=value;NAME=value": extra LARP_* switches for this run only. launch.ps1 clears
# every LARP_* it inherits, so they go into a copy of it, bin\launch-ab.ps1, set after its own.
$ErrorActionPreference = 'Continue'
$bin = '@WORK@\runners\Larp\bin'
$built = '@WORK@\runners\larp-amd-rdna2\target\release\larp.exe'
# Read before launch.ps1 runs: it clears LARP_* in this session.
$tag = $env:LARP_TAG
if (-not $tag) { $tag = 'cpuports-seriess-1080p' }
$extra = $env:AB_LARP_ENV
if (Get-Process larp -ErrorAction SilentlyContinue) {
    Write-Host 'larp.exe is running: close it first.'; exit 1
}
if (-not (Test-Path $built)) { Write-Host "no build at $built"; exit 1 }
Copy-Item $built (Join-Path $bin 'larp-cpuports.exe') -Force
Copy-Item $built (Join-Path $bin 'larp.exe') -Force
$launch = Join-Path $bin 'launch.ps1'
if ($extra) {
    $sets = foreach ($pair in $extra -split ';') {
        $name, $value = $pair -split '=', 2
        if ($name -notmatch '^LARP_[A-Z0-9_]+$') { Write-Host "AB_LARP_ENV: not a LARP_ switch: $pair"; exit 1 }
        "`$env:$name = '$value'"
    }
    $text = Get-Content $launch -Raw
    $anchor = "`$env:LARP_TRAINER = '1'"
    if (-not $text.Contains($anchor)) { Write-Host "launch.ps1 changed: no $anchor line"; exit 1 }
    $text = $text.Replace($anchor, $anchor + "`r`n# AB_LARP_ENV (run_larp_cpuports.ps1):`r`n" + ($sets -join "`r`n"))
    $launch = Join-Path $bin 'launch-ab.ps1'
    Set-Content -LiteralPath $launch -Value $text -Encoding UTF8
    Write-Host "extra switches: $($sets -join '  ')"
}
& $launch -SeriesS
$code = $LASTEXITCODE
$ts = Get-Date -Format 'yyyyMMdd-HHmmss'
Copy-Item '@WORK@\runners\Larp\logs\play.log' "@WORK@\runners\Larp\logs\play-$ts-$tag.log" -Force
Copy-Item '@WORK@\runners\Larp\logs\play.log.err' "@WORK@\runners\Larp\logs\play-$ts-$tag.err.log" -Force -ErrorAction SilentlyContinue
# The frame log of LARP_FRAME_CSV, where this run wrote one.
$frames = '@WORK@\runners\Larp\logs\frames.csv'
if ($extra -and $extra.Contains('LARP_FRAME_CSV') -and (Test-Path $frames)) {
    Move-Item $frames "@WORK@\runners\Larp\logs\frames-$ts-$tag.csv" -Force
}
exit $code
