# 12/29: starts the play script with a new build once that build is there AND the game before it is closed. usage: play_when_ready.ps1 -Exe v8p.exe -Built <file that says "<name> from ...">
param([string]$Exe, [string]$Built, [switch]$Blur)
$More = $(if ($Blur) { '-Blur' } else { '-Console' }); $its = $(if ($Blur) { @($More) } else { @($More, 'series-x') })
$b = '@WORK@\GTA6\PrivateBuildV8\bin'; $name = [IO.Path]::GetFileNameWithoutExtension($Exe)
while ($true) {
    $said = [string](Get-Content -LiteralPath $Built -Raw -ErrorAction SilentlyContinue)
    if ($said -match '(?m)^error|not committed|under .* GB') { "the build failed: $said"; exit 1 }
    if ($said -match "(?m)^$name from ") { break }
    Start-Sleep 3
}
"$(Get-Date -Format HH:mm:ss) built: " + ($said -split "`n" | Where-Object { $_ -like "$name from*" })
while (Get-Process -Name 'larp-134-v6' -ErrorAction SilentlyContinue) { Start-Sleep 1 }
Start-Sleep 6     # (the script of the session before ends its sensors and puts Windows' settings back)
if (Get-Process -Name 'larp-134-v6' -ErrorAction SilentlyContinue) { 'somebody has started the game already: nothing done'; exit 0 }
$p = Start-Process powershell -PassThru -WorkingDirectory $b -ArgumentList (@('-NoProfile','-NoExit','-ExecutionPolicy','Bypass','-File',"$b\manual.ps1",'-Exe',$Exe) + $its)
"$(Get-Date -Format HH:mm:ss) started manual.ps1 -Exe $Exe $More, window $($p.Id)"
$t = Get-Date; while (((Get-Date) - $t).TotalSeconds -lt 60 -and -not (Get-Process -Name 'larp-134-v6' -ErrorAction SilentlyContinue)) { Start-Sleep 1 }
$g = Get-Process -Name 'larp-134-v6' -ErrorAction SilentlyContinue; if ($g) { "game is open, $($g.Id)" } else { 'NO GAME after 60 s' }
