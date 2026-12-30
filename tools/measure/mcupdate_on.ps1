# Revert of mcupdate_off.ps1: puts Windows' Intel microcode loader back. Run elevated, then reboot.
$f = 'C:\Windows\System32\mcupdate_GenuineIntel.dll'
$bak = 'C:\Windows\System32\mcupdate_GenuineIntel.dll.bak-20261202'
if ((Test-Path $bak) -and -not (Test-Path $f)) { Rename-Item $bak $f; 'restored' } else { "nothing to do (dll present: $(Test-Path $f), backup present: $(Test-Path $bak))" }
