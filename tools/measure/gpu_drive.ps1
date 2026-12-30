# 12/26: one drive with the GPU queue trace (5 s) of each setting. usage: gpu_drive.ps1 -Order li0 -Tag lig [-Track fast-drive-short]
param([Parameter(Mandatory)][string]$Order, [Parameter(Mandatory)][string]$Tag, [string]$Track = 'fast-drive-short')
& '@WORK@\GTA6\PrivateBuildV6\bin\ab_interleave.ps1' -Order $Order -Track $Track -Tag $Tag -GpuTrace | ForEach-Object { "$_".Substring(0, [math]::Min(110, "$_".Length)) }
Get-ChildItem "@WORK@\victory-cache\xperf\$Tag-*" | ForEach-Object { "$($_.Name) $([int]($_.Length/1MB)) MB" }
