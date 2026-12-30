$e=$null;$k=$null; $a=[Management.Automation.Language.Parser]::ParseFile('@WORK@\GTA6\PrivateBuildV8\bin\manual.ps1',[ref]$k,[ref]$e); "parse errors: $($e.Count)"
# the new lines alone, on a marker of their own in another folder, twice
$bin='@WORK@\GTA6\PrivateBuildV8\cache\loop-fly\once'; New-Item -ItemType Directory -Force $bin | Out-Null; Set-Content "$bin\next-start-fsr41.txt" 'x'
$l=@($a.Extent.Text -split "`r?`n"); $i=[array]::FindIndex($l,[Predicate[string]]{ $args[0] -like '$once = *' }); $part=[scriptblock]::Create(($l[$i..($i+2)] -join "`n"))
1..2 | % { . $part; "start ${_}: LARP_FSR_VERSION='$env:LARP_FSR_VERSION', marker there: $(Test-Path "$bin\next-start-fsr41.txt")" }
"the real marker: $(Test-Path '@WORK@\GTA6\PrivateBuildV8\bin\next-start-fsr41.txt')"
