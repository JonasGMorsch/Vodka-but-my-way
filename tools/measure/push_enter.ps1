$w = New-Object -ComObject WScript.Shell
$ok = $w.AppActivate(30904)
Start-Sleep -Milliseconds 800
$w.SendKeys('{ENTER}')
Start-Sleep -Milliseconds 800
$w.SendKeys('{ENTER}')
Start-Sleep -Milliseconds 800
$w.SendKeys('{ENTER}')
"activated=$ok sent-3-enters"
