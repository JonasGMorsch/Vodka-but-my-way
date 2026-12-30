# Per-thread CPU of a process over N seconds (reads thread times twice).
# Usage: thread_cpu.ps1 -ProcessId <pid> [-Seconds 3] [-Top 16]
param([int]$ProcessId, [double]$Seconds = 3, [int]$Top = 16)
function Get-ThreadTimes([int]$id) {
    $h = @{}
    foreach ($t in (Get-Process -Id $id).Threads) {
        try { $h[$t.Id] = $t.UserProcessorTime.TotalMilliseconds + $t.PrivilegedProcessorTime.TotalMilliseconds } catch { }
    }
    $h
}
$a = Get-ThreadTimes $ProcessId
$sw = [Diagnostics.Stopwatch]::StartNew()
Start-Sleep -Milliseconds ([int]($Seconds * 1000))
$b = Get-ThreadTimes $ProcessId
$el = $sw.Elapsed.TotalMilliseconds
$rows = foreach ($k in $b.Keys) { if ($a.ContainsKey($k)) { [pscustomobject]@{ Tid = $k; Pct = [math]::Round(100 * ($b[$k] - $a[$k]) / $el, 1) } } }
"threads read: before {0}, after {1}; window {2:N0} ms; sum {3:N0}% of one core" -f $a.Count, $b.Count, $el, ($rows | Measure-Object Pct -Sum).Sum
$rows | Sort-Object Pct -Descending | Select-Object -First $Top | Format-Table -AutoSize
