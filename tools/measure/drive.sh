# One untraced drive, ending with the line DRIVE END. usage: drive.sh <setting> <tag> [track]
powershell -NoProfile -ExecutionPolicy Bypass -File '@WORK@\GTA6\PrivateBuildV6\bin\ab_interleave.ps1' -Order $1 -Tag $2 -Track ${3:-fast-drive-short}; echo "DRIVE END"
