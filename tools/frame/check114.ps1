# 12/30, the owner: "we need to be sure 1.1.4 is actually good, graphic fixes, less crashes and so on". Nobody at the PC. -Show starts nothing. Each loop in a process of its own (the lock).
#  1. fork against fork + 1.1.4, 4 starts, by turns   2. the same lap of each with pictures every 4 s   3. 1.1.4: long drive (7 laps in one start) with pictures   4. nine places with hard changes, both
param([switch]$Show, [int[]]$Only = @(1, 2, 3, 4))
$ErrorActionPreference = 'Stop'
$v = '@WORK@\GTA6\PrivateBuildV8'; $w = "$v\cache\loop-fly"; $l = "$v\prs\ports\scripts\improve"; $sets = & "$w\v114-fly.ps1" -Show; $a = $sets[0]; $b = $sets[1]
if ($Show) { $sets; return }
function Fly($out, $words) { Start-Sleep 5; $q = ($words | ForEach-Object { '"' + $_ + '"' }) -join ' '; $p = Start-Process powershell -WindowStyle Hidden -PassThru -Wait -RedirectStandardOutput "$w\$out" -ArgumentList "-NoProfile -ExecutionPolicy Bypass -File `"$l\loop.ps1`" $q"; "$(Get-Date -Format HH:mm:ss) $out exit $($p.ExitCode)" }
function Shots($to, $every, $skip, $most) { Start-Process powershell -WindowStyle Hidden -PassThru -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File',"$w\shots-window.ps1",'-Out',"$w\$to",'-Every',$every,'-Skip',$skip,'-Max',$most,'-Process','larp-134-v6' }
"$(Get-Date -Format HH:mm:ss) begins"
if ($Only -contains 1) { Fly 'c114-1.out' @('ab', $a, $b, '-Starts', '4', '-Track', 'lap-day') }
if ($Only -contains 2) { foreach ($t in @(@('vmain2', $b, $a), @('v114b', $a, $b))) { $p = Shots "c114-pics-$($t[0])" 4 40 25; Fly "c114-2-$($t[0]).out" @('ab', $t[1], $t[2], '-Starts', '0', '-Track', 'lap-day'); if (-not $p.HasExited) { Stop-Process -Id $p.Id } } }   # (-Starts 0 flies the last one named)
if ($Only -contains 3) { $p = Shots 'c114-pics-long' 15 66 40; Fly 'c114-3.out' @('ab', $a, $b, '-Starts', '0', '-Track', 'laps'); if (-not $p.HasExited) { Stop-Process -Id $p.Id } }
if ($Only -contains 4) { Fly 'c114-4.out' @('ab', $a, $b, '-Starts', '4', '-Track', 'scenes') }
"$(Get-Date -Format HH:mm:ss) done"
