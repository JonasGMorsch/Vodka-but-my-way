# Translate shaders + warm used pipelines for ours, into @DATA@ (as the PLAY-REVICTORY-OURS launchers).
$env:VICTORY_FIDELITYFX_DIR = '@WORK@\runners\revictory-src\bin\fidelityfx-2.4.0'
$env:VICTORY_DATA_DIR = '@DATA@'
$env:VICTORY_CACHE_DIR = '@DATA@\cache'
$env:VICTORY_GAME_DIR = '@GAME@'
$play = '@WORK@\runners\revictory-src\scripts\play.ps1'
$t0 = Get-Date
"== shaders $(Get-Date -Format T)"; & $play -Shaders -Build release; "shaders exit $LASTEXITCODE"
"== warm $(Get-Date -Format T)"; & $play -Warm -Build release; "warm exit $LASTEXITCODE"
"== done in $([int]((Get-Date)-$t0).TotalMinutes) min"
