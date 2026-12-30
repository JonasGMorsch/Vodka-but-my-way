# 12/25: full build v7ur (1 GB of upload heaps ready), drives against v7su, then pictures of a long drive
$r = '@WORK@'; $b = "$r\GTA6\PrivateBuildV6\bin"; $s = "$r\victory-cache\scripts"; $t0 = Get-Date
$env:RUSTFLAGS = '-C target-cpu=native -Cprofile-use=@WORK@\pgo\v7\vodka.profdata -Cllvm-args=-no-pgo-warn-mismatch'
$env:CARGO_TARGET_DIR = "$r\runners\vodka077v5\target-pgofat"
$x = "$env:CARGO_TARGET_DIR\release\vodka.exe"; $was = (Get-FileHash $x -EA 0).Hash
& "$s\larp_build_watched.ps1" -Tag v7ur -Jobs 24 -Repo "$r\runners\vodka077v5-build" | Select-Object -Last 6
$h = (Get-FileHash $x).Hash
"built in $([int]((Get-Date) - $t0).TotalMinutes) min: $($h.Substring(0,8))"
if ($h -eq $was -or (Get-Item $x).LastWriteTime -lt $t0) { 'no new exe: stopped'; exit 1 }
$w = @(Get-WinEvent -FilterHashtable @{LogName='System'; ProviderName='Microsoft-Windows-WHEA-Logger'; StartTime=$t0} -EA 0).Count; "memory/CPU errors reported by Windows: $w"
if ($w) { 'stopped'; exit 1 }
Copy-Item $x "$b\larp-134-v7ur.exe"; Copy-Item $x "@WORK@/old\larp-134-v7ur-$($h.Substring(0,8)).exe"
$d = "$r\victory-cache\xperf\pdb-v7ur-$($h.Substring(0,8))"; New-Item -ItemType Directory -Force $d | Out-Null; Copy-Item $x, ($x -replace '\.exe$', '.pdb') $d
Remove-Item Env:RUSTFLAGS, Env:CARGO_TARGET_DIR
if (Get-Process larp-134-v6, larp-134-v7su -EA 0) { 'game open: drives not started'; exit 0 }
& "$b\ab_interleave.ps1" -Order 'ur1,su1,ur1,urr,urr,ur1,su1,ur1,urr,su1,ur1,urr,ur1' -Track fast-drive-short -Tag ur1x | Out-Null
py -3.11 -I @HOME@/AppData/Local/Temp/claude/s/283522513477/scratchpad/judge/improve_here.py --read ur1x; py -3.11 -I "$s\lows.py" ur1x
foreach ($k in 'urr','su1') {
    $o = "$r\victory-cache\shots-1225\pic4-$k"
    $sh = Start-Process powershell -WindowStyle Hidden -PassThru -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File',"$s\drive_shots.ps1",'-Out',$o,'-Every','6','-Skip','40','-Max','24','-Burst','6'
    & "$b\ab_interleave.ps1" -Order $k -Track fast-drive -Tag "pic4$k" | Out-Null
    if (-not $sh.HasExited) { Stop-Process -Id $sh.Id -Force -Confirm:$false }
    "pictures ${k}: " + @(Get-ChildItem $o -Filter *.jpg).Count
}
'installed exe: ' + (Get-FileHash "$b\larp-134-v6.exe").Hash.Substring(0, 8)
exit 0
