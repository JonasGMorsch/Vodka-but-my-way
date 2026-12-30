$p = Get-Process victory -ErrorAction SilentlyContinue
if ($p) { Stop-Process -InputObject $p -Force }
Start-Sleep -Seconds 5
Get-Process victory -ErrorAction SilentlyContinue | Select-Object Id
'--- R89 base keys ---'
Select-String -Path '@WORK@\victory-cache\scripts\launch_r89.ps1' -Pattern "VICTORY_(INDIRECT_BATCH|OUTPUT|FRAME_INTERVAL_MS|NEUTRAL_EYES|POOL_SECTIONS|UPLOAD_POOL|INPLACE_BIG)='[^']*'" | Select-Object -ExpandProperty Line
