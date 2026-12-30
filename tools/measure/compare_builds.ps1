# 12/27: Vodka Continued's main (8d539d40) and the original 0.9.2 (330ec304), each unchanged, by the recipe of our play build v7dp: fat LTO, one unit, native, NO profile.
# Run through lastcore.py while somebody plays (idle, last two cores). Nothing goes near the play folder: the exes are put into runners\compare.
$r = '@WORK@'; $out = "$r\runners\compare"; New-Item -ItemType Directory -Force $out | Out-Null
foreach ($b in @(@('vc', "$r\runners\vodka-continued", '8d539d4'), @('v092', "$r\runners\vodka092-original", '330ec30'))) {
    $tag, $repo, $want = $b; $t0 = Get-Date
    $head = (& git -C $repo rev-parse HEAD); if (-not $head.StartsWith($want) -or (& git -C $repo status --porcelain --untracked-files=no)) { "$tag`: not the unchanged source: left out"; continue }
    if ((Get-PSDrive D).Free -lt 9GB) { 'less than 9 GB free on D: stopped'; exit 1 }
    $env:RUSTFLAGS = '-C target-cpu=native'; $env:CARGO_TARGET_DIR = "$out\target-$tag"
    & "$r\victory-cache\scripts\larp_build_watched.ps1" -Tag "compare-$tag" -Jobs 2 -Repo $repo | Select-Object -Last 4
    $x = "$out\target-$tag\release\vodka.exe"
    if (-not (Test-Path $x) -or (Get-Item $x).LastWriteTime -lt $t0) { "$tag`: no exe; see victory-cache\logs\larp-build-compare-$tag.log.err"; continue }
    Copy-Item $x "$out\$tag.exe"; "$tag built in $([int]((Get-Date) - $t0).TotalMinutes) min: $((Get-FileHash $x).Hash.Substring(0,8)), $([math]::Round((Get-Item $x).Length/1MB,1)) MB"
}
