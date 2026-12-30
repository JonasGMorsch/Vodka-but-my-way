# Stack samples of the busiest victory.exe thread: waits $Delay s, finds the hottest thread over 2 s,
# then takes $N non-invasive cdb snapshots of its stack (each pauses the game ~0.3 s). Output: $Out.
param([int]$Delay = 10, [int]$N = 15, [string]$Out = '@WORK@\victory-cache\logs\hotstack.txt')
$cdb = 'C:\Program Files (x86)\Windows Kits\10\Debuggers\x64\cdb.exe'
Start-Sleep $Delay
$p = Get-Process victory -ErrorAction Stop
$a = @{}; $p.Threads | ForEach-Object { $a[$_.Id] = $_.TotalProcessorTime.TotalMilliseconds }
Start-Sleep 2; $p.Refresh()
$top = $p.Threads | ForEach-Object { [pscustomobject]@{ Id = $_.Id; Pct = [math]::Round(($_.TotalProcessorTime.TotalMilliseconds - ($a[$_.Id] -as [double])) / 20, 1) } } |
    Sort-Object Pct -Descending | Select-Object -First 5
"=== $(Get-Date -Format 'HH:mm:ss') pid $($p.Id) top threads (% of a core over 2 s):" | Set-Content $Out
$top | ForEach-Object { "  tid $($_.Id)  $($_.Pct)%" } | Add-Content $Out
$tid = $top[0].Id
$hex = '0x{0:x}' -f $tid
for ($i = 1; $i -le $N; $i++) {
    "--- sample $i tid $tid" | Add-Content $Out
    & $cdb -pv -p $p.Id -c "lm1m; ~~[$hex]s; k 30; qd" 2>&1 | Where-Object { $_ -match '^[0-9a-f]{8}`[0-9a-f]{8} ' } | Add-Content $Out
    Start-Sleep -Milliseconds 300
}
'done' | Add-Content $Out
