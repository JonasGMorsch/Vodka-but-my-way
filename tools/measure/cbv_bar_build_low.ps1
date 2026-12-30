# Builds revictory-community with VICTORY_SCRATCH_BAR into target-cbv (the running game holds target\release), at idle priority.
$ErrorActionPreference = 'Continue'
Set-Location '@WORK@\runners\revictory-community'
$env:CARGO_TARGET_DIR = '@WORK@\runners\revictory-community\target-cbv'
$err = '@WORK@\victory-cache\scripts\cbv_bar_build.err'
"start $(Get-Date -Format HH:mm:ss)"
$p = Start-Process cargo -ArgumentList 'build','--release','-p','victory','--locked' -NoNewWindow -PassThru -RedirectStandardError $err
Start-Sleep 2; try { $p.PriorityClass = 'Idle' } catch {}
while (-not $p.HasExited) { Get-Process rustc,cargo,link,lld-link -ErrorAction SilentlyContinue | ForEach-Object { try { if ($_.PriorityClass -ne 'Idle') { $_.PriorityClass = 'Idle' } } catch {} }; Start-Sleep 3 }
"exit $($p.ExitCode) at $(Get-Date -Format HH:mm:ss)"
Get-Content $err | Select-String -Pattern '^error|^warning|Finished' | Select-Object -Last 15
