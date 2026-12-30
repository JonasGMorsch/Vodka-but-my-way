# 12/25: distant trees: play build at 720p and 960p inside, then the fixed quick build with the card check, on the day street.
$b='@WORK@\GTA6\PrivateBuildV6\bin'; $r='@WORK@\runners\vodka077v5\target-dev-build\release'; $s='@WORK@\victory-cache\scripts'
if (Get-Process larp-134-v6 -EA 0) { 'a game is running'; exit 1 }
Copy-Item "$r\vodka.exe" "$b\larp-134-v7me.exe" -Force
$h=(Get-FileHash "$b\larp-134-v7me.exe").Hash.Substring(0,8); $p="@WORK@\victory-cache\xperf\pdb-v7me-$h"
New-Item -ItemType Directory -Force $p | Out-Null; Copy-Item "$r\vodka.pdb" $p; Copy-Item "$b\larp-134-v7me.exe" $p; "v7me $h"
& "$s\look_abc.ps1" -Order pwc -Tag treeD
& "$s\look_abc.ps1" -Order pwc -Tag treeE -Scale quality
& "$s\look_abc.ps1" -Order mec -Tag treeF
