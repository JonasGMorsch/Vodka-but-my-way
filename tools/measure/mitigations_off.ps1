# Elevated. Turns off Windows' CPU speculation protections (Spectre v2 / Meltdown / MDS) while keeping the microcode.
# Undo: mitigations_default.ps1 (sets both values back to 0 / 3 as before 12/04), then reboot.
$k = 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management'
Set-ItemProperty $k FeatureSettingsOverride 3 -Type DWord
Set-ItemProperty $k FeatureSettingsOverrideMask 3 -Type DWord
Get-ItemProperty $k | Select FeatureSettingsOverride,FeatureSettingsOverrideMask | Out-String | Set-Content @WORK@\victory-cache\scripts\mitigations_off.log
