param([string]$Match = 'D3D Background', [string]$File = '')
Add-Type -Path '@WORK@\GTA6\PrivateBuildV8\prs\big\scripts\improve\native.cs' -ReferencedAssemblies System.Core
if (-not $File) { $File = (Get-ChildItem '@WORK@\GTA6\PrivateBuildV8\cache\loop-fly\work\logs\trace*.trace' | sort LastWriteTime | select -Last 1).FullName }
$t=[ImproveLoop.TraceFile]::Load($File); $c=$t.Walk($t.From,$t.To,0); $sec=($t.To-$t.From)/$t.Hz; "$([IO.Path]::GetFileName($File)): $([math]::Round($sec,1)) s; all threads $([math]::Round(($c.Threads.Values | measure Runs -Sum).Sum/$sec/10)) % of one processor thread"
$c.Threads.Values | ? { $_.Name -match $Match } | sort Runs -Desc | select -First 8 | % { '{0}: {1:0.0} % of one processor thread, woken {2:0} times a second, {3:0.00} ms a second on the chain' -f $_.Name,($_.Runs/$sec/10),($_.Switches/$sec),($_.OnChain/$sec) }
