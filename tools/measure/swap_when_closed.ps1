# 12/29: puts a finished full build into V8's manual.ps1 as soon as no game runs. usage: swap_when_closed.ps1 -New v8j -Old v8i -Text "<what is new>"
param([string]$New,[string]$Old,[string]$Text)
$b='@WORK@\GTA6\PrivateBuildV8\bin'; if(-not (Test-Path "$b\$New.exe")){ "no $New.exe: nothing swapped"; exit 1 }
while(Get-Process -Name 'larp-134-v6' -EA 0){ Start-Sleep 2 }
$f="$b\manual.ps1"; Copy-Item $f "@WORK@\GTA6\PrivateBuildV8\cache\manual-before-$New.ps1" -Force; $t=[IO.File]::ReadAllText($f); $nl= if($t.Contains("`r`n")){"`r`n"}else{"`n"}
$a="if (-not `$Exe) { `$Exe = '$Old.exe' }"; $c="`$env:LARP_SAVE_PAGE_STILL = '0'"
foreach($x in $a,$c){ if(($t.Split([string[]]@($x),'None').Count-1) -ne 1){ "not found once: $x; nothing swapped"; exit 1 } }
$t=$t.Replace($a,"# 12/29, $New ($((Get-FileHash "$b\$New.exe").Hash.Substring(0,8)), fat LTO): $Text The one before: .\manual.ps1 -Exe $Old.exe$nl"+"if (-not `$Exe) { `$Exe = '$New.exe' }")
$t=$t.Replace($c,"`$env:LARP_SAVE_PAGE_STILL = `$(if (`$Exe -match '^v8[a-i]\.exe`$') { '0' } else { '1' })   # (the builds up to v8i take the game's own saves for the page)")
$e=$null; [void][Management.Automation.Language.Parser]::ParseInput($t,[ref]$null,[ref]$e); if($e.Count){ "the new script does not parse; nothing swapped"; exit 1 }
[IO.File]::WriteAllText($f,$t,(New-Object Text.UTF8Encoding $true)); "$(Get-Date -Format HH:mm:ss) manual.ps1 starts $New now"; Select-String $f -Pattern "'$New.exe'",'SAVE_PAGE_STILL =' | % { "$($_.LineNumber): $($_.Line)" }
