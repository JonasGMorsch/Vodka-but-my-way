# 12/29: v8n (FSR beside the next frame) against v8m as they are played, then one long flight with shots
$l='@WORK@\GTA6\PrivateBuildV8\prs\ports\scripts\improve'; $w='@WORK@\GTA6\PrivateBuildV8\cache\loop-fly'; $d='@WORK@\GTA6\PrivateBuildV8\bin\direct'
$old="exe=$w\full-v8m\vodka.exe LARP_PC_RENDER_PACK=$d\v7k.pack LARP_PC_RUNS_FILE=$d\v7k-rows.runs LARP_PC_RENDER_SWAP=$d\wide-nospill LARP_PC_ASLEEP=2"
$new="exe=$w\full-v8n\vodka.exe LARP_PC_RENDER_PACK=$d\v7k.pack LARP_PC_RUNS_FILE=$d\v7k-rows.runs LARP_PC_RENDER_SWAP=$d\wide-nospill LARP_PC_ASLEEP=2 LARP_PC_UPSCALE_BESIDE=1"
& "$l\loop.ps1" ab "v8m:$old" "v8n:$new" -Starts 6 -Track lap-day *> "$w\v8n-laps.out"
$p = Start-Process powershell -WindowStyle Hidden -PassThru -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File',"$l\shots.ps1",'-Out',"$w\v8n-stand",'-Every','12','-Skip','20','-Max','28','-Process','larp-134-v6'
Start-Sleep 15
& "$l\loop.ps1" ab "a:$new" "b:$new" -Starts 0 -Track stand3s *> "$w\v8n-stand.out"; if (-not $p.HasExited) { Stop-Process -Id $p.Id }
