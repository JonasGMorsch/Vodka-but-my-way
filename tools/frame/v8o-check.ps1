# 12/29: v8o (shadow maps beside the lighting, pack with the missing programs) against v8n as they are played, after one long drive (7 laps in one start) with info logs and shots
$l='@WORK@\GTA6\PrivateBuildV8\prs\ports\scripts\improve'; $w='@WORK@\GTA6\PrivateBuildV8\cache\loop-fly'; $d='@WORK@\GTA6\PrivateBuildV8\bin\direct'
$both="LARP_PC_RUNS_FILE=$d\v7k-rows.runs LARP_PC_RENDER_SWAP=$d\wide-nospill LARP_PC_ASLEEP=2 LARP_PC_UPSCALE_BESIDE=1"
$old="exe=$w\full-v8n\vodka.exe LARP_PC_RENDER_PACK=$d\v7k.pack $both"
$new="exe=$w\full-v8o\vodka.exe LARP_PC_RENDER_PACK=$d\v8o.pack $both LARP_PC_SHADOWS_BESIDE=1"
$p = Start-Process powershell -WindowStyle Hidden -PassThru -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File',"$l\shots.ps1",'-Out',"$w\v8o-long",'-Every','12','-Skip','66','-Max','30','-Process','larp-134-v6'
& "$l\loop.ps1" ab "a:$new" "b:$new LARP_LOG=info" -Starts 0 -Track laps *> "$w\v8o-long.out"; if (-not $p.HasExited) { Stop-Process -Id $p.Id }
Start-Sleep 15
& "$l\loop.ps1" ab "v8n:$old" "v8o:$new" -Starts 6 -Track lap-day *> "$w\v8o-laps.out"
