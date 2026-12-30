# 12/30: the long drive with pictures, the fork WITHOUT 1.1.4: are the black things at 126 s and the bare city at 246 s its own?
$v = '@WORK@\GTA6\PrivateBuildV8'; $w = "$v\cache\loop-fly"; $l = "$v\prs\ports\scripts\improve"; $sets = & "$w\v114-fly.ps1" -Show
$p = Start-Process powershell -WindowStyle Hidden -PassThru -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File',"$w\shots-window.ps1",'-Out',"$w\c114-pics-long-vmain2",'-Every','15','-Skip','66','-Max','40','-Process','larp-134-v6'
$q = Start-Process powershell -WindowStyle Hidden -PassThru -Wait -RedirectStandardOutput "$w\c114-3-vmain2.out" -ArgumentList "-NoProfile -ExecutionPolicy Bypass -File `"$l\loop.ps1`" ab `"$($sets[1])`" `"$($sets[0])`" -Starts 0 -Track laps"
if (-not $p.HasExited) { Stop-Process -Id $p.Id }; "$(Get-Date -Format HH:mm:ss) long drive without 1.1.4, exit $($q.ExitCode)"
