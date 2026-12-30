param([string]$More='', [string]$Tag='a')
$w='@WORK@\GTA6\PrivateBuildV8\cache\loop-fly'; $e=(Get-Content "$w\empty-resolves.txt" -Raw).Trim()
& "$w\live-turns.ps1" -Switch LARP_PC_RENDER_SKIP_NOW -Build build14 -Seconds 6 -Track stand3s -More "LARP_PC_RENDER_SKIP=$e $More"
