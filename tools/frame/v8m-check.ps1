# 12/29: the play builds against each other with the play pack (v8l as it is played, v8m with pixel rows and reflections' empty programs left out), then one long flight with shots
$l='@WORK@\GTA6\PrivateBuildV8\prs\ports\scripts\improve'; $w='@WORK@\GTA6\PrivateBuildV8\cache\loop-fly'; $d='@WORK@\GTA6\PrivateBuildV8\bin\direct'
$old="exe=$w\full-v8l\vodka.exe LARP_PC_RENDER_PACK=$d\v7k.pack LARP_PC_RUNS_FILE=$d\v7k.runs LARP_PC_RENDER_SWAP=$d\wide-nospill"
$new="exe=$w\full-v8m\vodka.exe LARP_PC_RENDER_PACK=$d\v7k.pack LARP_PC_RUNS_FILE=$d\v7k-rows.runs LARP_PC_RENDER_SWAP=$d\wide-nospill LARP_PC_ASLEEP=2"
& "$l\loop.ps1" ab "v8l:$old" "v8m:$new" -Starts 6 -Track lap-day *> "$w\v8m-laps.out"
$p = Start-Process powershell -WindowStyle Hidden -PassThru -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File',"$l\shots.ps1",'-Out',"$w\v8m-stand",'-Every','12','-Skip','20','-Max','28','-Process','larp-134-v6'
& "$l\loop.ps1" ab "a:$new" "b:$new" -Starts 0 -Track stand3s *> "$w\v8m-stand.out"; if (-not $p.HasExited) { Stop-Process -Id $p.Id }
