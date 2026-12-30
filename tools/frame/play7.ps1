param([double]$A,[double]$B)
$me=Get-Process -Id $PID; $me.PriorityClass='Idle'; $me.ProcessorAffinity=[IntPtr]0xF00000000
Add-Type -Path '@WORK@\GTA6\PrivateBuildV8\prs\big\scripts\improve\native.cs','@WORK@\GTA6\PrivateBuildV8\cache\loop-fly\px7.cs' -ReferencedAssemblies System.Core
$t=[ImproveLoop.TraceFile]::Load('@WORK@\GTA6\PrivateBuildV8\cache\loop-fly\play5.trace')
[ImproveLoop.Px7]::Compare($t,$A,$B,62,68)
