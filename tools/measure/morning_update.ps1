# Morning update (scheduled): fetch ReVIctory upstream, build it, rebase "ours" onto it, build ours,
# warm the shader/pipeline cache. Writes everything to @WORK@\runners\updates\update-<stamp>.txt
# and prints that path last. Safe to rerun. Never pushes, never deletes.
$ErrorActionPreference = 'Continue'
$u = '@WORK@\runners\revictory-upstream'
$s = '@WORK@\runners\revictory-src'
$dir = '@WORK@\runners\updates'
New-Item -ItemType Directory -Force $dir | Out-Null
$stamp = Get-Date -Format 'yyyyMMdd-HHmm'
$out = Join-Path $dir "update-$stamp.txt"
function Note($t) { Add-Content -Path $out -Value $t -Encoding utf8; Write-Host $t }

Note "# Morning update $(Get-Date -Format 'yyyy-MM-dd HH:mm')"
if (Get-Process victory -ErrorAction SilentlyContinue) {
    Note "STOPPED: victory.exe is running (the game is open); nothing built. Builds lock its exe."
    Write-Host $out; exit 2
}

$before = (git -C $u rev-parse --short HEAD).Trim()
git -C $u fetch -q origin 2>&1 | Out-Null
$after = (git -C $u rev-parse --short origin/main).Trim()
Note "upstream: $before -> $after"
$new = @(git -C $u log --format='%h %ad %an | %s' --date=format:'%m-%d %H:%M' "$before..origin/main")
Note "new upstream commits: $($new.Count)"
$new | ForEach-Object { Note "  $_" }
if ($new.Count -gt 0) {
    Note "files changed:"
    git -C $u diff --stat "$before" origin/main | ForEach-Object { Note "  $_" }
}
if ($new.Count -eq 0) {
    Note "NOTHING NEW: no build needed; warming the cache anyway (user 12/04)."
    $w = Join-Path $dir "warm-nothing-new-$stamp.out"
    powershell -NoProfile -ExecutionPolicy Bypass -File '@WORK@\victory-cache\scripts\warm_ours.ps1' *> $w
    Note "cache warm-up:"
    Select-String $w -Pattern 'do not translate|made in|exit' | ForEach-Object { Note "  $($_.Line)" }
    Write-Host $out; exit 0
}

git -C $u merge -q --ff-only origin/main 2>&1 | ForEach-Object { Note "  $_" }
$t0 = Get-Date
Push-Location $u; cargo build --release -p victory *> (Join-Path $dir "build-upstream-$after.log"); $ue = $LASTEXITCODE; Pop-Location
Note "upstream build: exit $ue ($([int]((Get-Date)-$t0).TotalMinutes) min) log build-upstream-$after.log"

$oursBefore = (git -C $s rev-parse --short ours).Trim()
git -C $s tag -f "ours-before-$after" ours 2>&1 | Out-Null
git -C $s fetch -q origin 2>&1 | Out-Null
$rb = git -C $s rebase origin/main 2>&1 | Out-String
if ($LASTEXITCODE -ne 0) {
    git -C $s rebase --abort 2>&1 | Out-Null
    Note "REBASE CONFLICT: ours left at $oursBefore (tag ours-before-$after). Output:"
    Note $rb
    Write-Host $out; exit 3
}
$oursAfter = (git -C $s rev-parse --short ours).Trim()
Note "ours: $oursBefore -> $oursAfter; ours-only commits now:"
git -C $s log --oneline origin/main..ours | ForEach-Object { Note "  $_" }

$t0 = Get-Date
Push-Location $s; cargo build --release -p victory *> (Join-Path $dir "build-ours-$oursAfter.log"); $oe = $LASTEXITCODE; Pop-Location
Note "ours build: exit $oe ($([int]((Get-Date)-$t0).TotalMinutes) min) log build-ours-$oursAfter.log"
if ($oe -ne 0) {
    Note "last build errors:"
    Select-String (Join-Path $dir "build-ours-$oursAfter.log") -Pattern '^error' | Select-Object -First 15 | ForEach-Object { Note "  $($_.Line)" }
    Write-Host $out; exit 4
}

$w = Join-Path $dir "warm-$oursAfter.out"
powershell -NoProfile -ExecutionPolicy Bypass -File '@WORK@\victory-cache\scripts\warm_ours.ps1' *> $w
Note "cache warm-up:"
Select-String $w -Pattern 'do not translate|made in|exit' | ForEach-Object { Note "  $($_.Line)" }
Note "DONE $(Get-Date -Format 'HH:mm')"
Write-Host $out
