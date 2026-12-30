# 12/25: is a job worker's 1 ms look worth it (lk2 untraced, lk1 traced), and what the long frame at the start waits for (sg1). Packs last.
$b = '@WORK@\GTA6\PrivateBuildV6\bin'; $s = '@WORK@\victory-cache\scripts'
$pdb = (Get-ChildItem '@WORK@\victory-cache\xperf' -Directory -Filter 'pdb-v7nq-*' | Select-Object -Last 1).FullName
& "$b\ab_interleave.ps1" -Order 'nq0,nq0,nqm,nqm,nq0,nq0,nqm' -Track fast-drive-short -Tag lk2 | Out-Null
$o = 'nqj','nqj','nqm','nqj'; $i = 0; $L = ($o | ForEach-Object { $i++; "sg1-$i-$_" }) -join ','
$w = Start-Process powershell -Verb RunAs -WindowStyle Hidden -PassThru -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File',"$s\trace_at_start.ps1",'-Labels',$L
& "$b\ab_interleave.ps1" -Order ($o -join ',') -Track fast-drive-short -Tag sg1 | Out-Null
& "$b\ab_interleave.ps1" -Order 'nq0,nqm,nq0,nqm' -Track fast-drive-short -Tag lk1 -Trace | Out-Null
Start-Sleep 30
py -3.11 -I "$s\lows.py" lk2; py -3.11 -I "$s\lows.py" sg1
py -3.11 -I @HOME@/AppData/Local/Temp/claude/s/283522513477/scratchpad/judge/improve_here.py --read lk2
foreach ($t in 'sg1','lk1') { & "$s\trace_drives.ps1" -Order none -Tag $t -Pdb $pdb }
Get-ChildItem '@WORK@\victory-cache\xperf' | Where-Object { $_.Name -match '^(sg1|lk1)-' } | ForEach-Object { "$($_.Name) $([int]($_.Length/1MB)) MB" }
exit 0
