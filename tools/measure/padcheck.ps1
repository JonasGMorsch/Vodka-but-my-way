Get-PnpDevice -Class 'HIDClass','XnaComposite' -ErrorAction SilentlyContinue | Where-Object { $_.FriendlyName -match 'pad|controller|joystick|Xbox|360|One|game|input' -or $_.InstanceId -match 'IG_|XINPUT|VID_045E|VID_054C|VID_057E' } | ForEach-Object { $_.FriendlyName + ' | ' + $_.Status }
'--- xinput dll check ---'
Get-Process victory -ErrorAction SilentlyContinue | ForEach-Object { 'game running' }
'--- done ---'
