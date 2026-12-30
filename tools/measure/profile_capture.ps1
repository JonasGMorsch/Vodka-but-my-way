# Kernel sampling + context-switch + ready-thread profile of the running game (needs admin).
# Usage: powershell -File profile_capture.ps1 -Name run155 -Seconds 20 [-Io]
# -Io adds file and disk I/O events (what the title's streaming waits on).
param([string]$Name = 'prof', [int]$Seconds = 20, [switch]$Io)
$X = 'C:\Program Files (x86)\Windows Kits\10\Windows Performance Toolkit\xperf.exe'
$Out = "@WORK@\victory-cache\logs\$Name.etl"
$Flags = 'PROC_THREAD+LOADER+PROFILE+CSWITCH+DISPATCHER'
if ($Io) { $Flags += '+FILE_IO+FILE_IO_INIT+DISK_IO+DISK_IO_INIT+HARD_FAULTS' }
& $X -on $Flags -stackwalk Profile+CSwitch+ReadyThread -BufferSize 1024 -MinBuffers 256 -MaxBuffers 1024 -SetProfInt 10000
Start-Sleep -Seconds $Seconds
& $X -d $Out
Get-Item $Out | Select-Object FullName, Length
