param([string]$Part='laps', [string]$Only)
$l='@WORK@\GTA6\PrivateBuildV8\prs\ports\scripts\improve'; $w='@WORK@\GTA6\PrivateBuildV8\cache\loop-fly'; $x="exe=$w\build9\vodka.exe"; $t='@WORK@\to-team'; $n='@WORK@\GTA6\PrivateBuildV8\bin\direct\wide-nospill'
function Set-Of($p,$s) { "$x LARP_PC_RENDER_PACK=$t\$p\render.pack LARP_PC_RUNS_FILE=$t\$p\render.runs LARP_PC_RENDER_SWAP=$s" }
$old = Set-Of 'base-pack' $n; $mesh = Set-Of 'mesh-pack' $n; $all = Set-Of 'mesh-pack' "$t\mesh-pack\swap"
if ($Part -eq 'compile') {
    . "$t\v8j-testers-20261229\bin\common.ps1"; $c=[IO.File]::ReadAllText("$l\config.local.json") | ConvertFrom-Json
    foreach ($set in $old,$all,$mesh) {
        Clear-Switches; foreach ($m in [regex]::Matches("$($c.base) $set",'(?<=^|\s)(LARP_\w+)=(.*?)(?=\s+\w+=|$)')) { Set-Item "env:$($m.Groups[1].Value)" $m.Groups[2].Value }
        $env:LARP_CACHE_DIR=$c.cache; $env:LARP_PC_RENDER_COMPILE='36'; $env:LARP_LOG='info'; $env:NO_COLOR='1'; New-Item -ItemType Directory -Force "$w\comp" | Out-Null; Copy-Item "$w\build9\*" "$w\comp" -Recurse -Force; Copy-Item "$w\build9\vodka.exe" "$w\comp\larp-134-v6.exe" -Force
        $q = Start-Process "$w\comp\larp-134-v6.exe" -WorkingDirectory "$w\comp" -RedirectStandardOutput "$w\comp\o.log" -RedirectStandardError "$w\comp\e.log" -NoNewWindow -PassThru; $null=$q.Handle; $q.WaitForExit(); "exit $($q.ExitCode)"; (Get-Content "$w\comp\e.log" -Tail 1).Substring(28,240)
    }; Clear-Switches
}
if ($Part -eq 'pics') {
    foreach ($p in @(@('old',$old),@('all',$all)) | Where-Object { -not $Only -or $_[0] -eq $Only }) {
        Remove-Item "$w\pics-$($p[0])" -Recurse -Force -ErrorAction SilentlyContinue
        $s = Start-Process powershell -WindowStyle Hidden -PassThru -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File',"$l\shots.ps1",'-Out',"$w\pics-$($p[0])",'-Every','3','-Skip','20','-Max','34','-Process','larp-134-v6'
        & "$l\loop.ps1" ab "$($p[0]):$($p[1])" "none:$($p[1])" -Starts 0 -Track pics3 *> "$w\pics-$($p[0]).out"; if (-not $s.HasExited) { Stop-Process -Id $s.Id }
    }
}
if ($Part -eq 'laps') { & "$l\loop.ps1" ab "old:$old" "mesh:$mesh" "all:$all" -Starts 9 *> "$w\mesh-laps.out" }
$c = ' LARP_PC_RENDER_EVERY=60 LARP_PC_RENDER_TIMES_NAMED=900'
if ($Part -eq 'census') { & "$l\loop.ps1" ab "census:$($old -replace 'build9','build11') LARP_PC_SENT_CENSUS=1 LARP_PC_KNOWN_CHECK=1 LARP_PC_RENDER_EVERY=60" "none:$($old -replace 'build9','build11') LARP_PC_SENT_CENSUS=1 LARP_PC_KNOWN_CHECK=1 LARP_PC_RENDER_EVERY=60" -Starts 0 -Track pics3 *> "$w\census.out" }
if ($Part -eq 'stand') { & "$l\loop.ps1" ab "old:$old$c" "mesh:$mesh$c" "all:$all$c" -Starts 6 -Track pics3 *> "$w\stand.out" }
