param([string]$Track)
$l='@WORK@\GTA6\PrivateBuildV8\prs\ports\scripts\improve'; $w='@WORK@\GTA6\PrivateBuildV8\cache\loop-fly'; $t='@WORK@\to-team'
$s="exe=$w\full-v8l\vodka.exe LARP_PC_RENDER_PACK=$t\base-pack\render.pack LARP_PC_RUNS_FILE=$t\base-pack\render.runs LARP_PC_RENDER_SWAP=@WORK@\GTA6\PrivateBuildV8\bin\direct\wide-nospill"
$p = Start-Process powershell -WindowStyle Hidden -PassThru -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File',"$l\shots.ps1",'-Out',"$w\v8l-$Track",'-Every','8','-Skip','20','-Max','16','-Process','larp-134-v6'
& "$l\loop.ps1" ab "a:$s" "b:$s" -Starts 0 -Track $Track *> "$w\v8l-$Track.out"; if (-not $p.HasExited) { Stop-Process -Id $p.Id }
