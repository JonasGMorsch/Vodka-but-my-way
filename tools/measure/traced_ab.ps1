# 12/25: drives with the profiler on in every one, then what got cheaper and what dearer by setting. The way to judge an idea.
#   .\traced_ab.ps1 -Order tr0,rjw,rjw,tr0 -Tag rr1 -Exe D:\...\pdb-xxx\vodka.exe -Base tr0
param([Parameter(Mandatory)][string]$Order, [Parameter(Mandatory)][string]$Tag, [Parameter(Mandatory)][string]$Exe, [string]$Base = 'tr0', [int]$Rows = 60)
$b = '@WORK@\GTA6\PrivateBuildV6\bin'; $d = '@WORK@\victory-cache\xperf'; $s = '@WORK@\victory-cache\scripts'
$x = 'C:\Program Files (x86)\Windows Kits\10\Windows Performance Toolkit\xperf.exe'
$i = 0; $L = $Order.Split(',') | ForEach-Object { $i++; "$Tag-$i-$_" }
Start-Process powershell -Verb RunAs -WindowStyle Hidden -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File',"$b\prof_at_flight.ps1",'-Labels',($L -join ',')
& "$b\ab_interleave.ps1" -Order $Order -Track fast-drive-short -Tag $Tag | Out-Null
Start-Sleep 15
$r = py -3.11 -I @HOME@/AppData/Local/Temp/claude/s/283522513477/scratchpad/judge/improve_here.py --read $Tag; $r
$a = @(foreach ($l in $L) {
    $m = $r | Select-String ("^" + [regex]::Escape($l) + "\s+fps\s+([0-9.]+)") | Select-Object -First 1
    if ($m -and (Test-Path "$d\$l-prof.etl")) { & $x -i "$d\$l-prof.etl" -o "$d\$l-prof.txt" -a dumper 2>$null | Out-Null; if (Test-Path "$d\$l-prof.txt") { Remove-Item "$d\$l-prof.etl"; "${l}:" + $m.Matches[0].Groups[1].Value } }
})
"traced: $($a -join ' ')"
& py -3.11 -I "$s\prof_groups.py" $Exe $Base $Rows $a
"installed exe: " + (Get-FileHash "$b\larp-134-v6.exe").Hash.Substring(0, 8)
