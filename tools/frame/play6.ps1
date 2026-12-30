param([string]$F='play5')
$me=Get-Process -Id $PID; $me.PriorityClass='Idle'; $me.ProcessorAffinity=[IntPtr]0xF00000000
Add-Type -Path '@WORK@\GTA6\PrivateBuildV8\prs\big\scripts\improve\native.cs','@WORK@\GTA6\PrivateBuildV8\cache\loop-fly\px6.cs' -ReferencedAssemblies System.Core
$t=[ImproveLoop.TraceFile]::Load("@WORK@\GTA6\PrivateBuildV8\cache\loop-fly\$F.trace"); $hz=$t.Hz; $k=1000/$hz
# every hand-over of a picture by the game: the thread wakes the presenter inside Paced::give (it is woken by someone or sleeps there)
$give=New-Object 'Collections.Generic.HashSet[int]'; for($p=0;$p -lt $t.Paths.Count;$p++){ foreach($a in $t.Paths[$p]){ if($t.What[$a] -match 'Paced::give|show_evenly'){ [void]$give.Add($p); break } } }
$m=[ImproveLoop.Px6]::Ticks($t.Rows,$give,[long](.004*$hz)); $d=@(for($i=1;$i -lt $m.Length;$i++){ ($m[$i]-$m[$i-1])*$k })
$s=$d | sort; "$F : $([math]::Round(($t.To-$t.From)/$hz)) s, pictures $($m.Length), median $([math]::Round($s[$s.Count/2],1)) ms, 95% $([math]::Round($s[.95*$s.Count],1)), over 50: $(@($d|?{$_ -gt 50}).Count), over 80: $(@($d|?{$_ -gt 80}).Count), over 150: $(@($d|?{$_ -gt 150}).Count)"
"fps by 5 s: " + ((0..[int](($t.To-$t.From)/$hz/5-1) | % { $a=$t.From+5*$_*$hz; $b=$a+5*$hz; [math]::Round(@($m|?{$_ -ge $a -and $_ -lt $b}).Count/5,0) }) -join ' ')
$idx=@(0..($d.Count-1) | sort { -$d[$_] } | select -First 16); "longest: " + (($idx | % { "$([math]::Round($d[$_])) ms at $([math]::Round(($m[$_]-$t.From)/$hz,1))" }) -join '; ')
$say={ param($p) if($p -lt 0){'-'}else{ $a=@($t.Paths[$p] | % { $t.What[$_] } | ? { $_ -notmatch '^ntdll|^KERNEL|begin_short|FnOnce|thread_start|spawn' }); (($a | select -First 4) -join ' < ') -replace '^(.{170}).*','$1' } }
$who=[ImproveLoop.Px6]::Giver($t.Rows,$give)
foreach($i in ($idx | select -First 4)){ $c=$t.Walk($m[$i],$m[$i+1],$who,$true); "`n### $([math]::Round($d[$i],1)) ms at $([math]::Round(($m[$i]-$t.From)/$hz,2)) s: works $([math]::Round($c.Runs,1)), sleeps for card/disk/timer $([math]::Round($c.Outside,1)), waits for a core $([math]::Round($c.Ready,1)), taken off $([math]::Round($c.Taken,1))"
 $st=@($c.Steps); [array]::Reverse($st); $st | ? { ($_.To-$_.From)*$k -ge 2 } | select -First 14 | % { "  $([math]::Round(($_.From-$m[$i])*$k,1)) +$([math]::Round(($_.To-$_.From)*$k,1)) $($c.Threads[$_.Thread].Name) | $($_.What) | $(& $say $_.Path)" } }
