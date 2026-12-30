$me=Get-Process -Id $PID; $me.PriorityClass='Idle'; $me.ProcessorAffinity=[IntPtr]0xF00000000
Add-Type -Path '@WORK@\GTA6\PrivateBuildV8\prs\big\scripts\improve\native.cs','@WORK@\GTA6\PrivateBuildV8\cache\loop-fly\px.cs' -ReferencedAssemblies System.Core
$t=[ImproveLoop.TraceFile]::Load('@WORK@\GTA6\PrivateBuildV8\cache\loop-fly\play1.trace')
$say={ param($p) if($p -lt 0){"($p)"}else{ $a=@($t.Paths[$p] | % { $t.What[$_] } | ? { $_ -notmatch 'ntdll|KERNEL|the game' }); ($a | select -First 4) -join ' < ' } }
foreach($id in 15724,29336,5352,16196){ $on=[ImproveLoop.Px]::On($t.Rows,$id); "== $($t.Names[$id]) comes on $($on.Count)"; $on | group Value | sort Count -Descending | select -First 7 | % { "$($_.Count)  $((& $say ([int]$_.Name)) -replace '^(.{190}).*','$1')" } }
