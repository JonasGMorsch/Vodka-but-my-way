# yield_to_game.ps1 <minutes>: while a build of ours runs: once a game is open, every compiler process goes to the last two cores (threads 32-35), idle priority. Ends with the build or after the time. 12/28
param([int]$Minutes = 25)
$end = (Get-Date).AddMinutes($Minutes); Start-Sleep 20
while ((Get-Date) -lt $end) {
  $b = Get-Process cargo, rustc, 'lld-link', 'link', 'clang-cl' -ErrorAction SilentlyContinue
  if (-not $b) { break }
  if (Get-Process 'larp-134*', 'v8*' -ErrorAction SilentlyContinue) { foreach ($p in $b) { try { $p.ProcessorAffinity = [IntPtr]0xF00000000; $p.PriorityClass = 'Idle' } catch {} } }
  Start-Sleep 2
}
