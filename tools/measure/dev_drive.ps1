# 12/25: installs the quick build of dev.sh under its own name, then counting and trace drives of it, no hands. PowerShell 5.1.
# usage: dev_drive.ps1 -Exe larp-134-v7xx.exe -Tag tag [-Trace 'a,b'] [-Count c]   (dev_batch.sh runs tests and build first)
param([Parameter(Mandatory)][string]$Exe,[string]$Trace='',[Parameter(Mandatory)][string]$Tag,[string]$Count='')
$b='@WORK@\GTA6\PrivateBuildV6\bin'; $r='@WORK@\runners\vodka077v5\target-dev-build\release'; $s='@WORK@\victory-cache\scripts'
if ($Exe -in 'larp-134-v7va.exe','larp-134-v7ur.exe','larp-134-v5.exe','larp-134-v6.exe') { 'not over a kept exe'; exit 1 }
if (Get-Process larp-134-v6 -EA 0) { 'a game is running'; exit 1 }
if (Get-Process larp-134-v6 -EA 0) { 'a game is running'; exit 1 }
Copy-Item "$r\vodka.exe" "$b\$Exe" -Force
$h=(Get-FileHash "$b\$Exe").Hash.Substring(0,8); $p="@WORK@\victory-cache\xperf\pdb-$($Exe -replace 'larp-134-|\.exe')-$h"
New-Item -ItemType Directory -Force $p | Out-Null; Copy-Item "$r\vodka.pdb" $p; Copy-Item "$b\$Exe" $p; "$Exe $h"
if ($Count) { & "$b\ab_interleave.ps1" -Order $Count -Track fast-drive-short -Tag "${Tag}n" | Out-Null; 'counted' }
if ($Trace) { & "$s\trace_drives.ps1" -Order $Trace -Tag $Tag -Pdb $p }
"installed exe: $((Get-FileHash "$b\larp-134-v6.exe").Hash.Substring(0,8))"
