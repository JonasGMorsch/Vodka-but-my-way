# 12/25: who makes memory during a drive (two with the makers' log, one traced over the start with deep stacks)
$b = '@WORK@\GTA6\PrivateBuildV6\bin'; $s = '@WORK@\victory-cache\scripts'
$pdb = (Get-ChildItem '@WORK@\victory-cache\xperf' -Directory -Filter 'pdb-v7nq-*' | Select-Object -Last 1).FullName
& "$b\ab_interleave.ps1" -Order 'nqd,nqd' -Track fast-drive-short -Tag md1 | Out-Null
Start-Process powershell -Verb RunAs -WindowStyle Hidden -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File',"$s\trace_at_start.ps1",'-Labels','sg2-1-nq0,sg2-2-nq0','-Delay','12','-Seconds','20'
& "$b\ab_interleave.ps1" -Order 'nq0,nq0' -Track fast-drive-short -Tag sg2 | Out-Null
Start-Sleep 40; & "$s\trace_drives.ps1" -Order none -Tag sg2 -Pdb $pdb
exit 0
