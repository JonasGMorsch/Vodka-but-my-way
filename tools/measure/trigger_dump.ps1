param([string]$Cap, [int]$Frames = 5)
# Asks a capture dump of $Frames frames now (both trees read a `dump` file in their capture folder).
$dir = if ([IO.Path]::IsPathRooted($Cap)) { $Cap } else { Join-Path '@WORK@\victory-cache\logs' $Cap }
Set-Content -Path (Join-Path $dir 'dump') -Value "$Frames" -Encoding ascii
Add-Content '@WORK@\victory-cache\setup-log.txt' ("[{0}] trigger_dump {1} {2}" -f (Get-Date -Format 'HH:mm:ss'), $dir, $Frames)
"dump $Frames asked in $dir"