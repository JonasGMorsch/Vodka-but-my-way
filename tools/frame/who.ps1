(Get-Process -Id $PID).PriorityClass='Idle'; Add-Type -Path '@WORK@\GTA6\PrivateBuildV8\cache\loop-fly\edit\native.cs' -ReferencedAssemblies System.Core
$f='@WORK@\GTA6\PrivateBuildV8\cache\loop-fly\work\logs\trace9-0-A.trace'; $t=[ImproveLoop.TraceFile]::Load($f); $p=New-Object ImproveLoop.Presents "$f.presents.csv"; $m=$p.Moments($t.From,$t.To); "presents $($m.Length)"
$d=@(for($i=1;$i -lt [math]::Min(24,$m.Length);$i++){ '{0:0.0}' -f (($m[$i]-$m[$i-1])*1000/$t.Hz) }); "gaps ms: $($d -join ' ')"
# who is on a processor at the presents
$on=New-Object 'Collections.Generic.HashSet[int]'; $n=@{}; $i=0; foreach($x in $m){ while($i -lt $t.Rows.Count -and $t.Rows[$i].T -le $x){ $r=$t.Rows[$i]; if($r.Kind -eq 0){ [void]$on.Remove($r.B); if($t.Names.ContainsKey($r.A)){[void]$on.Add($r.A)} }; $i++ }; foreach($o in $on){ $n[$o]=1+$n[$o] } }
$n.GetEnumerator() | sort Value -Desc | select -First 12 | % { "$($_.Key) $($t.Names[$_.Key]): $($_.Value)" }; 'named: ' + (($t.Names.Values | ? { $_ } | sort -Unique) -join ' | ')
