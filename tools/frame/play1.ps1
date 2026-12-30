$me=Get-Process -Id $PID; $me.PriorityClass='Idle'; $me.ProcessorAffinity=[IntPtr]0xF00000000
Add-Type -Path '@WORK@\GTA6\PrivateBuildV8\prs\big\scripts\improve\native.cs' -ReferencedAssemblies System.Core
$w='@WORK@\GTA6\PrivateBuildV8\cache\loop-fly'; $t=[ImproveLoop.TraceFile]::Load("$w\play1.trace"); $hz=$t.Hz; "seconds $([math]::Round(($t.To-$t.From)/$hz,1)) rows $($t.Rows.Count)"
"named threads: " + (($t.Names.GetEnumerator() | ? { $_.Value -match 'pc-|title|present|XeSS|submit' } | select -First 40 | % { "$($_.Key)=$($_.Value)" }) -join '; ')
$t.Rows | Group-Object Kind | % { "kind $($_.Name): $($_.Count)" }
"mem, by second (MB card game, shared game, card all, pages in/s, disk B/s):"; Get-Content "$w\play1.mem.csv" | % { $p=$_ -split ','; $q=([long]$p[0]-$t.From)/$hz; if([int]$p[4] -gt 4000 -or [math]::Abs([int]$p[2]-1890) -gt 120){ "$([math]::Round($q,1)) s: $($p[1]) $($p[2]) $($p[3]) $($p[4]) $($p[5])" } } | select -First 40
