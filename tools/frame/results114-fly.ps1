# 12/30: numbers for the fork's page: the official 1.1.4 as downloaded (its own settings, the same picture settings), then both renderers of v9h by turns. lap-day, 2.30 GHz.
$ErrorActionPreference = 'Stop'
$v = '@WORK@\GTA6\PrivateBuildV8'; $w = "$v\cache\loop-fly"; $l = "$v\prs\ports\scripts\improve"
$usual = ((& "$w\usual114-fly.ps1" -Show) -join ' ').Trim(); $native = ((& "$w\long-fly.ps1" -Name v9h -Show) -join ' ').Trim() + " LARP_PC_RENDER_SWAP=$v\bin\direct\wide-nospill-peng"
"$(Get-Date -Format HH:mm:ss) official"; $null = Start-Process powershell -WindowStyle Hidden -Wait -PassThru -RedirectStandardOutput "$w\r114-official.out" -ArgumentList "-NoProfile -ExecutionPolicy Bypass -File `"$w\improve-official114\loop.ps1`" ab `"official:`" `"official2:LARP_LOG=info`" -Starts 4 -Track lap-day"
"$(Get-Date -Format HH:mm:ss) ours"; $null = Start-Process powershell -WindowStyle Hidden -Wait -PassThru -RedirectStandardOutput "$w\r114-ours.out" -ArgumentList "-NoProfile -ExecutionPolicy Bypass -File `"$l\loop.ps1`" ab `"usual:$usual`" `"native:$native`" -Starts 4 -Track lap-day"
"$(Get-Date -Format HH:mm:ss) done"
