Add-Type -Path '@WORK@\GTA6\PrivateBuildV8\prs\big\scripts\improve\native.cs' -ReferencedAssemblies System.Core
$f=(Get-ChildItem '@WORK@\GTA6\PrivateBuildV8\cache\loop-fly\work\logs\trace14*.trace')[0].FullName; $t=[ImproveLoop.TraceFile]::Load($f)
$hit=@{}; for($i=0;$i -lt $t.Paths.Length;$i++){ foreach($k in $t.Paths[$i]){ if($t.What[$k] -match 'virage.dll'){ $hit[$i]= [bool](@($t.Paths[$i] | ? { $t.What[$_] -match 'Toolhelp|Process32' }).Count); break } } }
$by=@{}; $ev=New-Object Collections.ArrayList; foreach($r in $t.Rows){ if($r.Kind -eq 2 -and $r.Path -ge 0 -and $hit.ContainsKey($r.Path)){ $by["$($r.A)"]++; if($hit[$r.Path]){ [void]$ev.Add(($r.T-$t.From)*1000/$t.Hz) } } }
"virage.dll samples by thread: " + (($by.GetEnumerator()|sort Value -Desc|select -First 6|%{"$($_.Key) $($t.Names[[int]$_.Key]) $($_.Value) ms"}) -join '; ')
$b=@(); $s=$ev[0]; $p=$ev[0]; $n=0; foreach($x in $ev){ if($x-$p -gt 30){ $b+=,@($s,$p,$n); $s=$x; $n=0 }; $p=$x; $n++ }; $b+=,@($s,$p,$n)
"searches: $($b.Count)"; $P=New-Object ImproveLoop.Presents "$f.presents.csv"; $m=$P.Moments($t.From,$t.To); $pr=$t.Presenter($m).Item1; $own=$t.Own($m,$pr); $fr=@(for($i=1;$i -lt $own.Length;$i++){ ,@((($own[$i-1]-$t.From)*1000/$t.Hz),(($own[$i]-$t.From)*1000/$t.Hz)) })
$in=@(); $out=@(); foreach($q in $fr){ $h=$false; foreach($x in $b){ if($q[0] -lt $x[1] -and $q[1] -gt $x[0]){$h=$true;break} }; if($h){$in+=$q[1]-$q[0]}else{$out+=$q[1]-$q[0]} }
"begins (ms): " + (($b|select -First 16|%{[int]$_[0]}) -join ' '); "lengths (ms): " + (($b|select -First 16|%{[int]($_[1]-$_[0])}) -join ' ')
foreach($z in @('with a search',$in),@('without',$out)){ $v=@($z[1]|sort); "{0}: {1} frames, mean {2:0.0} ms, 90% under {3:0.0}, longest {4:0.0}" -f $z[0],$v.Count,($v|measure -Average).Average,$v[[int](.9*($v.Count-1))],$v[-1] }
