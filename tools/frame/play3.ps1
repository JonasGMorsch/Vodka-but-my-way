$me=Get-Process -Id $PID; $me.PriorityClass='Idle'; $me.ProcessorAffinity=[IntPtr]0xF00000000
Add-Type -Path '@WORK@\GTA6\PrivateBuildV8\prs\big\scripts\improve\native.cs','@WORK@\GTA6\PrivateBuildV8\cache\loop-fly\px.cs' -ReferencedAssemblies System.Core
$t=[ImproveLoop.TraceFile]::Load('@WORK@\GTA6\PrivateBuildV8\cache\loop-fly\play1.trace'); $k=1000/$t.Hz
$on=[ImproveLoop.Px]::On($t.Rows,15724); $g=($on | group Value | ? { $_.Count -gt 1400 -and $_.Count -lt 1500 } | select -First 1); $m=[long[]]@($g.Group | % Key); $d=@(for($i=1;$i -lt $m.Length;$i++){ ($m[$i]-$m[$i-1])*$k })
$s=$d | sort; "frames $($d.Count), mean $([math]::Round(($d|measure -Average).Average,1)), median $([math]::Round($s[$s.Count/2],1)), 90% $([math]::Round($s[.9*$s.Count],1)), over 50: $(@($d|?{$_ -gt 50}).Count), over 80: $(@($d|?{$_ -gt 80}).Count)"
"fps by 2 s: " + ((0..29 | % { $a=$t.From+2*$_*$t.Hz; $b=$a+2*$t.Hz; [math]::Round(@($m|?{$_ -ge $a -and $_ -lt $b}).Count/2,0) }) -join ' ')
$idx=0..($d.Count-1) | sort { -$d[$_] } | select -First 14; "longest: " + (($idx | % { "$([math]::Round($d[$_])) ms at $([math]::Round(($m[$_]-$t.From)/$t.Hz,1))" }) -join '; ')
$say={ param($p) if($p -lt 0){'-'}else{ $a=@($t.Paths[$p] | % { $t.What[$_] } | ? { $_ -notmatch '^ntdll|^KERNEL|begin_short|FnOnce|thread_start|spawn' }); (($a | select -First 4) -join ' < ') -replace '^(.{170}).*','$1' } }
foreach($i in ($idx | select -First 4)){ $c=$t.Walk($m[$i],$m[$i+1],15724,$true); "`n### $([math]::Round($d[$i],1)) ms at $([math]::Round(($m[$i]-$t.From)/$t.Hz,2)) s: works $([math]::Round($c.Runs,1)), sleeps for card/disk/timer $([math]::Round($c.Outside,1)), waits for a core $([math]::Round($c.Ready,1)), taken off $([math]::Round($c.Taken,1))"
 $st=@($c.Steps); [array]::Reverse($st); $st | ? { ($_.To-$_.From)*$k -ge 1.2 } | select -First 16 | % { "  $([math]::Round(($_.From-$m[$i])*$k,1)) +$([math]::Round(($_.To-$_.From)*$k,1)) $($c.Threads[$_.Thread].Name) | $($_.What) | $(& $say $_.Path)" } }
