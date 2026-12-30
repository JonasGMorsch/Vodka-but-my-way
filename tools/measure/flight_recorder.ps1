# 12/28: flight recorder of the card's queues while somebody plays. Elevated. The last minute or so lies in RAM only; a file <go> beside it has it written to disk.
# usage: flight_recorder.ps1 [-Minutes 60] [-Most 4]     ends by itself, when the game ends, or when a file <stop> is there
param([int]$Minutes = 60, [int]$Most = 4, [int]$KernelMB = 700, [int]$GpuMB = 500)
$me = Get-Process -Id $PID; $me.PriorityClass = 'Idle'; $me.ProcessorAffinity = [IntPtr]0xF00000000
$x = 'C:\Program Files (x86)\Windows Kits\10\Windows Performance Toolkit\xperf.exe'; $dir = '@WORK@\victory-cache\xperf\flight'; New-Item -ItemType Directory -Force $dir | Out-Null; $log = "$dir\recorder.txt"
"start $(Get-Date -Format s)" | Set-Content $log; Remove-Item "$dir\go", "$dir\stop" -ErrorAction SilentlyContinue
if ((Get-PSDrive D).Free -lt 36GB) { 'D: under 36 GB: nothing recorded' | Add-Content $log; exit 7 }
& $x -on PROC_THREAD+LOADER+CSWITCH+DISPATCHER -buffering -BufferSize 1024 -MinBuffers $KernelMB -MaxBuffers $KernelMB 2>&1 | Add-Content $log
& $x -start gpu -on '802ec45a-1e99-4b83-9920-87c98277ba9d:0xC008011:5' -buffering -BufferSize 1024 -MinBuffers $GpuMB -MaxBuffers $GpuMB 2>&1 | Add-Content $log
"recording $(Get-Date -Format s)" | Add-Content $log; $end = (Get-Date).AddMinutes($Minutes); $n = 0
for ($k = 0; $k -lt 240 -and -not (Get-Process larp-134-v6 -ErrorAction SilentlyContinue); $k++) { Start-Sleep -Milliseconds 500 }   # (manual.ps1 starts this before the game)
try {
    while ((Get-Date) -lt $end -and $n -lt $Most -and -not (Test-Path "$dir\stop") -and (Get-Process larp-134-v6 -ErrorAction SilentlyContinue)) {
        if (Test-Path "$dir\go") {
            $why = "$(Get-Content "$dir\go" -ErrorAction SilentlyContinue)"; Remove-Item "$dir\go" -ErrorAction SilentlyContinue; $n++; $s = Get-Date -Format HHmmss
            & $x -flush gpu -f "$dir\f$s-gpu.etl" 2>&1 | Add-Content $log; & $x -flush 'NT Kernel Logger' -f "$dir\f$s-kernel.etl" 2>&1 | Add-Content $log
            "written f$s ($why) $(Get-Date -Format s)" | Add-Content $log
        }
        Start-Sleep -Milliseconds 300
    }
} finally { & $x -stop gpu 2>&1 | Add-Content $log; & $x -stop 2>&1 | Add-Content $log; "end $(Get-Date -Format s), $n written" | Add-Content $log }
