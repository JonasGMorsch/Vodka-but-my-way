Get-PnpDevice -Class 'HIDClass','XnaComposite' -ErrorAction SilentlyContinue | Where-Object { $_.FriendlyName -match 'Bluetooth LE XINPUT' } | ForEach-Object { $_.FriendlyName + ' | ' + $_.Status }
'--- pad check done ---'
Select-String -Path '@WORK@\victory-cache\scripts\launch_r112.ps1' -Pattern 'stable -ge'
