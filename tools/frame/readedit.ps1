(Get-Process -Id $PID).PriorityClass='Idle'; Copy-Item @WORK@\GTA6\PrivateBuildV8\cache\loop-fly\config.local.json @WORK@\GTA6\PrivateBuildV8\cache\loop-fly\edit\config.local.json -Force
& @WORK@\GTA6\PrivateBuildV8\cache\loop-fly\edit\loop.ps1 trace -Read @WORK@\GTA6\PrivateBuildV8\cache\loop-fly\work\logs\trace9-0-A.trace
