$w = New-Object -ComObject WScript.Shell
for ($i = 1; $i -le 8; $i++) {
  $ok = $w.AppActivate(30904)
  Start-Sleep -Milliseconds 600
  $w.SendKeys('{ENTER}')
  Start-Sleep -Milliseconds 700
  $w.SendKeys(' ')
  Start-Sleep -Milliseconds 700
  $w.SendKeys('{DOWN}')
  Start-Sleep -Milliseconds 400
  $w.SendKeys('{ENTER}')
  "round $i activated=$ok"
  Start-Sleep -Seconds 12
}
"burst done"
