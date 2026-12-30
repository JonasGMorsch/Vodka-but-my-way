$me=Get-Process -Id $PID; $me.PriorityClass='Idle'; $me.ProcessorAffinity=[IntPtr]0xF00000000; $w='@WORK@\GTA6\PrivateBuildV8\cache\loop-fly'
Add-Type -Path '@WORK@\GTA6\PrivateBuildV8\prs\big\scripts\improve\native.cs',"$w\px6.cs","$w\px8.cs" -ReferencedAssemblies System.Core
$t=[ImproveLoop.TraceFile]::Load("$w\play5.trace"); $give=New-Object 'Collections.Generic.HashSet[int]'; for($p=0;$p -lt $t.Paths.Count;$p++){ foreach($a in $t.Paths[$p]){ if($t.What[$a] -match 'Paced::give|show_evenly'){ [void]$give.Add($p); break } } }
[ImproveLoop.Px8]::Frames($t,$give,150)
