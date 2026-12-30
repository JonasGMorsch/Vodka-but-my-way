. '@WORK@\GTA6\PrivateBuildV8\prs\big\scripts\improve\loop.ps1'
$c = Get-Config; $w = [Diagnostics.Stopwatch]::StartNew()
foreach ($l in 'noise4-1-A','noise4-2-same','noise4-3-same','noise4-4-A') { $run = (Import-Csv "$($c.logs)\starts.csv" -Header t,label,run | ? label -eq $l).run; $r = Read-Run $c $run $l; '{0} {1} {2} {3} {4} {5} {6} {7}' -f $l,$r.fps,$r.low1,$r.low01,$r.longest,$r.over50,$r.under30,$r.gpu_w }
$c.runs = '@WORK@\GTA6\PrivateBuildV6\benchmarks'; $r = Read-Run $c '20261228T052302Z-8a1848d3' 'none'; "$($r.fps) $($r.low1) $($r.card) $($r.gaps) [$($r.held)]"; "took $($w.Elapsed.TotalSeconds) s"
