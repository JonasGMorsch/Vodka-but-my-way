# Elevated: memory-traffic trace without extra drivers. The CPU's own LLC miss/reference
# counters, read by xperf at every context switch (exact per-thread totals). Then dumps text
# and runs llc_threads.py. (-pmcprofile sampling fails on this box, likely Hyper-V.)
param([int]$Seconds = 10, [string]$Name = "llc-$(Get-Date -Format yyyyMMdd-HHmmss)")
$x = 'C:\Program Files (x86)\Windows Kits\10\Windows Performance Toolkit\xperf.exe'
$dir = '@WORK@\victory-cache\xperf'
$log = "$dir\$Name.log"
"start $(Get-Date -Format s)" | Out-File -Encoding ascii $log
& $x -stop 2>&1 | Out-Null
& $x -on PROC_THREAD+LOADER+CSWITCH -pmc LLCMisses,LLCReference CSWITCH -BufferSize 1024 -MinBuffers 256 -MaxBuffers 1024 -f "$dir\$Name.etl" 2>&1 | Out-File -Append -Encoding ascii $log
Start-Sleep -Seconds $Seconds
& $x -stop 2>&1 | Out-File -Append -Encoding ascii $log
"stopped $(Get-Date -Format s)" | Out-File -Append -Encoding ascii $log
& $x -i "$dir\$Name.etl" -o "$dir\$Name.txt" -a dumper 2>&1 | Out-Null
python "@WORK@\victory-cache\scripts\llc_threads.py" "$dir\$Name.txt" 2>&1 | Out-File -Append -Encoding ascii $log
"done $(Get-Date -Format s)" | Out-File -Append -Encoding ascii $log
