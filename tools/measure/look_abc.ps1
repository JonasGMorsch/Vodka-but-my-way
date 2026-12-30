# 12/25: drives one after another on a track with pictures beside, for a look by eye. usage: look_abc.ps1 -Order a,b,c -Tag tag [-Track t]
param([Parameter(Mandatory)][string]$Order,[Parameter(Mandatory)][string]$Tag,[string]$Track='fast-drive-short-day',[int]$Skip=52,[double]$Every=2,[int]$Max=24,[string]$Scale='performance')
$s='@WORK@\victory-cache\scripts'; $b='@WORK@\GTA6\PrivateBuildV6\bin'; $i=0
foreach ($o in $Order.Split(',')) { $i++
  $out="@WORK@\victory-cache\reports\look-$Tag\$i-$o"
  $p=Start-Process powershell -WindowStyle Hidden -PassThru -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File',"$s\drive_shots.ps1",'-Out',$out,'-Skip',$Skip,'-Every',$Every,'-Max',$Max
  & "$b\ab_interleave.ps1" -Order $o -Track $Track -Scale $Scale -Tag "$Tag$i" | Out-Null
  if (-not $p.HasExited) { $null=$p.WaitForExit(20000); if (-not $p.HasExited) { Stop-Process -Id $p.Id } }
  "drive $i done: $((Get-ChildItem $out -EA 0).Count) pictures"
}
"installed exe: $((Get-FileHash "$b\larp-134-v6.exe").Hash.Substring(0,8))"
