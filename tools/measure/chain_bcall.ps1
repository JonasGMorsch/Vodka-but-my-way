# guest13 then R332: BC bake-result dumps at every bake-copy size; GPU-free waits between.
$s = '@WORK@\victory-cache\scripts'
function Wait-Free { while (Get-Process victory, leonida, leonida_sm -ErrorAction SilentlyContinue) { Start-Sleep 5 } ; Start-Sleep 5 }
Wait-Free
& powershell -NoProfile -ExecutionPolicy Bypass -File "$s\launch_guest13.ps1"
Wait-Free
& powershell -NoProfile -ExecutionPolicy Bypass -File "$s\launch_r332.ps1"
