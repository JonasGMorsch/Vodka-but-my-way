# 12/26: pictures (stills and bursts for motion) of a build before it becomes the play build. usage: pics.ps1 -Set li0 -Tag lip
param([Parameter(Mandatory)][string]$Set, [Parameter(Mandatory)][string]$Tag)
$r = '@WORK@'; $b = "$r\GTA6\PrivateBuildV6\bin"; $s = "$r\victory-cache\scripts"
foreach ($x in @($Set,'fast-drive',"${Tag}1"), @($Set,'fast-drive-short-day',"${Tag}2")) {
    $o = "$r\victory-cache\shots-1226\$($x[2])"; New-Item -ItemType Directory -Force $o | Out-Null
    $sh = Start-Process powershell -WindowStyle Hidden -PassThru -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File',"$s\drive_shots.ps1",'-Out',$o,'-Every','6','-Skip','40','-Max','24','-Burst','6'
    & "$b\ab_interleave.ps1" -Order $x[0] -Track $x[1] -Tag $x[2] | ForEach-Object { "$_".Substring(0, [math]::Min(90, "$_".Length)) }
    if (-not $sh.HasExited) { Stop-Process -Id $sh.Id -Force -Confirm:$false }
    "pictures $($x[2]): " + @(Get-ChildItem $o -Filter *.jpg).Count
}
'installed: ' + (Get-FileHash "$b\larp-134-v6.exe").Hash.Substring(0, 8)
