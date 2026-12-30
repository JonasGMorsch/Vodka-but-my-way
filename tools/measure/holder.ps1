# 12/25: play settings, few drives: ps1 = the play build as manual.ps1 plays it, pur = v7ur the same way (first pur thrown away), then ONE trace of pur from 2 s before the start on.
$b = '@WORK@\GTA6\PrivateBuildV6\bin'; $s = '@WORK@\victory-cache\scripts'
$pdb = (Get-ChildItem '@WORK@\victory-cache\xperf' -Directory -Filter 'pdb-v7ur-*' | Select-Object -Last 1).FullName
& "$b\ab_interleave.ps1" -Order 'pur,ps1,pur,pur,ps1' -Track fast-drive-short -Tag fh1 | Out-Null
Start-Process powershell -Verb RunAs -WindowStyle Hidden -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File',"$s\trace_at_start.ps1",'-Labels','fh2-1-pur','-Delay','12','-Seconds','24'
& "$b\ab_interleave.ps1" -Order 'pur' -Track fast-drive-short -Tag fh2 | Out-Null
Start-Sleep 30
py -3.11 -I @HOME@/AppData/Local/Temp/claude/s/283522513477/scratchpad/judge/improve_here.py --read fh1; py -3.11 -I "$s\lows.py" fh1
& "$s\trace_drives.ps1" -Order none -Tag fh2 -Pdb $pdb
exit 0
