# Renames Windows' Intel microcode loader so the BIOS PEI turbo unlock is not overridden at boot/resume.
# Revert: run mcupdate_on.ps1 (renames it back), then reboot.
$ErrorActionPreference = 'Stop'
$log = '@WORK@\victory-cache\scripts\mcupdate_off.log'
$f = 'C:\Windows\System32\mcupdate_GenuineIntel.dll'
$bak = 'C:\Windows\System32\mcupdate_GenuineIntel.dll.bak-20261202'
try {
  "[$(Get-Date -Format s)] start" | Set-Content $log
  if (-not (Test-Path $f)) { "already renamed: $(Test-Path $bak)" | Add-Content $log; exit 0 }
  (Get-FileHash $f).Hash | ForEach-Object { "sha256 $_" } | Add-Content $log
  takeown /f $f /a 2>&1 | Add-Content $log
  icacls $f /grant '*S-1-5-32-544:F' 2>&1 | Add-Content $log
  Rename-Item $f $bak
  "renamed -> $bak ; original present: $(Test-Path $f) ; backup present: $(Test-Path $bak)" | Add-Content $log
} catch { "ERROR $_" | Add-Content $log; exit 1 }
