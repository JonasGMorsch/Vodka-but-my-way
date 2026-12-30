# Elevated: while it runs, each time $Name starts, records DXGI presents (Microsoft-Windows-DXGI) until it
# exits, into victory-cache\xperf\presents-<Name>-<start>.etl: one trace per run, for per-frame times.
# usage: Start-Process powershell -Verb RunAs -WindowStyle Hidden -ArgumentList '-File',<this>,'-Name','larp-2289','-Runs','5'
param([string]$Name = 'larp-2289', [int]$Runs = 5, [int]$MaxHours = 3)
$x = 'C:\Program Files (x86)\Windows Kits\10\Windows Performance Toolkit\xperf.exe'
$dir = '@WORK@\victory-cache\xperf'
$log = "$dir\presents-$Name.txt"
"watch start $(Get-Date -Format s), $Runs runs" | Add-Content $log
$t0 = Get-Date
$done = 0
while ($done -lt $Runs -and ((Get-Date) - $t0).TotalHours -lt $MaxHours) {
    $p = Get-Process -Name $Name -ErrorAction SilentlyContinue | Select-Object -First 1
    if (-not $p) { Start-Sleep -Milliseconds 500; continue }
    $etl = "$dir\presents-$Name-$(Get-Date -Format yyyyMMdd-HHmmss).etl"
    & $x -stop presents 2>&1 | Out-Null
    & $x -start presents -on CA11C036-0102-4A2D-A6AD-F03CFED5D3C9:0xFFFFFFFFFFFFFFFF:5 -BufferSize 256 -MinBuffers 32 -MaxBuffers 256 -f $etl 2>&1 | Add-Content $log
    "run $($done + 1): pid $($p.Id) started, tracing to $etl" | Add-Content $log
    $p.WaitForExit()
    & $x -stop presents 2>&1 | Add-Content $log
    "run $($done + 1): pid $($p.Id) exited $(Get-Date -Format s)" | Add-Content $log
    $done++
}
"watch end $(Get-Date -Format s)" | Add-Content $log
