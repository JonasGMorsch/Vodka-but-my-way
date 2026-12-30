# Re-translate every shader and pre-make the used pipelines for the Series S stats launcher's
# cache folders (after an upstream merge that changed the shader translator). 2026-12-04.
# "victory shaders" needs the game folder (read only).
$env:VICTORY_FIDELITYFX_DIR = '@WORK@\runners\revictory-src\bin\fidelityfx-2.4.0'
$env:VICTORY_DATA_DIR = '@DATA@'
$env:VICTORY_CACHE_DIR = '@DATA@\cache'
Set-Location '@WORK@\runners\revictory-src'
$t = Get-Date
Write-Host "== shaders $(Get-Date -Format T)"
& .\target\release\victory.exe shaders '@GAME@'
Write-Host "== warm $(Get-Date -Format T) (shaders took $([int]((Get-Date)-$t).TotalSeconds) s)"
$t = Get-Date
& .\scripts\play.ps1 -Build release -Console series-s -Warm
Write-Host "== done $(Get-Date -Format T) (warm took $([int]((Get-Date)-$t).TotalSeconds) s)"
