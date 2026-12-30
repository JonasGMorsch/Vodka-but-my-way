$me=Get-Process -Id $PID; $me.PriorityClass='Idle'; $me.ProcessorAffinity=[IntPtr]0xF00000000
Add-Type -Path '@WORK@\GTA6\PrivateBuildV8\prs\big\scripts\improve\native.cs','@WORK@\GTA6\PrivateBuildV8\cache\loop-fly\px.cs' -ReferencedAssemblies System.Core
$t=[ImproveLoop.TraceFile]::Load('@WORK@\GTA6\PrivateBuildV8\cache\loop-fly\play1.trace'); $hz=$t.Hz
$say={ param($p) if($p -lt 0){'-'}else{ $a=@($t.Paths[$p] | % { $t.What[$_] } | ? { $_ -notmatch '^ntdll|^KERNEL|begin_short|FnOnce|thread_start|spawn' }); (($a | select -First 3) -join ' < ') -replace '^(.{130}).*','$1' } }
$A=$t.From+[long](52.50*$hz); $B=$t.From+[long](52.78*$hz)
foreach($id in 2156,5352,29336,15724){ "== $($t.Names[$id]) $id"; [ImproveLoop.Px]::On($t.Rows,$id) | ? { $_.Key -ge $A -and $_.Key -le $B } | % { $x=& $say $_.Value; if($x -match 'give|present|hold|Air|Submission|sleep|wait|event|begin|show|make|load|Ordinal' ){ "$([math]::Round(($_.Key-$t.From)/$hz*1000-52500,1)) $x" } } | select -First 34 }
"== busiest from 52.55 to 52.72 against 52.0 to 52.17 (ms)"; $q=@{}; $r=@{}; foreach($x in $t.Rows){ if($x.Kind -eq 2){ $s=($x.T-$t.From)/$hz; if($s -ge 52.55 -and $s -lt 52.72){$q[$x.A]++} elseif($s -ge 52.0 -and $s -lt 52.17){$r[$x.A]++} } }
$q.GetEnumerator() | sort Value -Descending | select -First 14 | % { "$($t.Names[$_.Key]) $($_.Key): $($_.Value) (before $($r[$_.Key]))" }
