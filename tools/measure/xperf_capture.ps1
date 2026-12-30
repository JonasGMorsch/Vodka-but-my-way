# Elevated: 20 s kernel trace (CPU samples 1 kHz + context switches with stacks) + DxgKrnl GPU queue events.
param([int]$Seconds = 20, [string]$Name = "cap-$(Get-Date -Format yyyyMMdd-HHmmss)", [switch]$Gpu)   # -Gpu (12/23): GPU queue packets + thread switches, no CPU samples or stacks
$x = 'C:\Program Files (x86)\Windows Kits\10\Windows Performance Toolkit\xperf.exe'
$dir = '@WORK@\victory-cache\xperf'
if ((Get-PSDrive D).Free -lt 33GB) { "D: under 33 GB: no capture" | Set-Content "$dir\$Name.txt"; exit 7 }
$log = "$dir\$Name.txt"
"start $(Get-Date -Format s)" | Set-Content $log
& $x -stop 2>&1 | Out-Null; & $x -stop gpu 2>&1 | Out-Null
if ($Gpu) { & $x -on PROC_THREAD+LOADER+CSWITCH+DISPATCHER -BufferSize 1024 -MinBuffers 256 -MaxBuffers 1024 -f "$dir\$Name-kernel.etl" 2>&1 | Add-Content $log }
else { & $x -on PROC_THREAD+LOADER+PROFILE+CSWITCH+DISPATCHER -stackwalk Profile+CSwitch -SetProfInt 10000 -BufferSize 1024 -MinBuffers 256 -MaxBuffers 1024 -f "$dir\$Name-kernel.etl" 2>&1 | Add-Content $log }
& $x -start gpu -on "802ec45a-1e99-4b83-9920-87c98277ba9d:$(if ($Gpu) { '0xC008011' } else { '0xC009A1D' }):5" -BufferSize 1024 -MinBuffers 64 -MaxBuffers 512 -f "$dir\$Name-gpu.etl" 2>&1 | Add-Content $log
Start-Sleep -Seconds $Seconds
& $x -stop gpu 2>&1 | Add-Content $log
& $x -stop 2>&1 | Add-Content $log
& $x -merge "$dir\$Name-kernel.etl" "$dir\$Name-gpu.etl" "$dir\$Name.etl" 2>&1 | Add-Content $log
"done $(Get-Date -Format s)" | Add-Content $log
