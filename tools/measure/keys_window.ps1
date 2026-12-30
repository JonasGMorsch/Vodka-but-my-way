param([string]$Proc = "leonida", [int]$Every = 12, [int]$Count = 40)
# Focuses $Proc's window and sends a real Enter every $Every s ($Count times).
Add-Type -AssemblyName System.Windows.Forms
$ws = New-Object -ComObject WScript.Shell
for ($i = 0; $i -lt $Count; $i++) {
  $p = Get-Process $Proc -ErrorAction SilentlyContinue | Select-Object -First 1
  if (-not $p) { break }
  [void]$ws.AppActivate($p.Id); Start-Sleep -Milliseconds 300
  [System.Windows.Forms.SendKeys]::SendWait('{ENTER}')
  Start-Sleep -Seconds $Every
}
