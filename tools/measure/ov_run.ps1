# 12/25: when tests and build are green, install the quick exe under its own name and run the trace pair, then the counting drive.
$T='@HOME@\AppData\Local\Temp\claude\25e1fe6ad443e90b\90bad788-1ca6-4200-b34d-1553b9fa2391\tasks'
$t0=Get-Date
foreach ($f in 'b4i3bdla1','bt046smab') { while (-not (Select-String -Path "$T\$f.output" -Pattern ': exit \d+' -Quiet)) { Start-Sleep 2; if (((Get-Date)-$t0).TotalMinutes -gt 20) { 'waited too long'; exit 1 } } }
if (-not (Select-String -Path "$T\b4i3bdla1.output" -Pattern 'test: exit 0' -Quiet)) { 'tests failed'; exit 1 }
if (-not (Select-String -Path "$T\bt046smab.output" -Pattern 'build: exit 0' -Quiet)) { 'build failed'; exit 1 }
if (Get-Process larp-134-v6,cargo,rustc -EA 0) { 'busy'; exit 1 }
$b='@WORK@\GTA6\PrivateBuildV6\bin'; $r='@WORK@\runners\vodka077v5\target-dev-build\release'
Copy-Item "$r\vodka.exe" "$b\larp-134-v7ov.exe" -Force
$h=(Get-FileHash "$b\larp-134-v7ov.exe").Hash.Substring(0,8); $p="@WORK@\victory-cache\xperf\pdb-v7ov-$h"
New-Item -ItemType Directory -Force $p | Out-Null; Copy-Item "$r\vodka.pdb" $p; Copy-Item "$b\larp-134-v7ov.exe" $p
"v7ov $h"
& '@WORK@\victory-cache\scripts\trace_drives.ps1' -Order 'ov1,ov0' -Tag 'ovt' -Pdb $p
& "$b\ab_interleave.ps1" -Order 'ovc' -Track fast-drive-short -Tag 'ovn' | Out-Null
"installed exe: $((Get-FileHash "$b\larp-134-v6.exe").Hash.Substring(0,8))"
