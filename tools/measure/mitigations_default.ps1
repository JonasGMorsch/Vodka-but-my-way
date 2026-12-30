# Elevated. Restores the 12/04 values (FeatureSettingsOverride 0, Mask 3 = Windows' protections on). Reboot after.
$k = 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management'
Set-ItemProperty $k FeatureSettingsOverride 0 -Type DWord
Set-ItemProperty $k FeatureSettingsOverrideMask 3 -Type DWord
