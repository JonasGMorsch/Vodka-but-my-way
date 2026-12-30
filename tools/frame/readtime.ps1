Add-Type -Path '@WORK@\GTA6\PrivateBuildV8\prs\big\scripts\improve\native.cs' -ReferencedAssemblies System.Core
$f=(Get-ChildItem @WORK@\GTA6\PrivateBuildV8\cache\loop-fly\work\logs\trace12*.trace)[0].FullName; $w=[Diagnostics.Stopwatch]::StartNew(); $c0=(Get-Process -Id $PID).TotalProcessorTime
$t=[ImproveLoop.TraceFile]::Load($f); "load $($w.ElapsedMilliseconds) ms, $($t.Rows.Count) events, memory $([int]((Get-Process -Id $PID).PrivateMemorySize64/1MB)) MB"; $w.Restart(); $c=$t.Walk($t.From,$t.To,0); "walk $($w.ElapsedMilliseconds) ms"; "cpu $([int]((Get-Process -Id $PID).TotalProcessorTime-$c0).TotalMilliseconds) ms"
$t.Rows | group Kind | % { "kind $($_.Name): $($_.Count)" }
