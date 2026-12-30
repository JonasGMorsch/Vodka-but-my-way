param([string]$Part='census', [int]$Starts=6, [string]$Track='stand3s', [string]$Build='build13')
$l='@WORK@\GTA6\PrivateBuildV8\prs\ports\scripts\improve'; $w='@WORK@\GTA6\PrivateBuildV8\cache\loop-fly'; $t='@WORK@\to-team'
$s="exe=$w\$Build\vodka.exe LARP_PC_RENDER_PACK=$t\base-pack\render.pack LARP_PC_RUNS_FILE=$t\base-pack\render.runs LARP_PC_RENDER_SWAP=@WORK@\GTA6\PrivateBuildV8\bin\direct\wide-nospill"
if ($Part -eq 'census') { $c="$s LARP_PC_BOTH_CENSUS=1 LARP_PC_RENDER_EVERY=300 LARP_LOG=info"; & "$l\loop.ps1" ab "a:$c" "b:$c" -Starts 0 -Track pics3 *> "$w\fsr-census.out" }
if ($Part -eq 'laps') { & "$l\loop.ps1" ab "old:$s LARP_FSR_PLAIN=0 LARP_FSR_FASTER=0" "new:$s" -Starts $Starts -Track $Track *> "$w\fsr-laps.out" }
