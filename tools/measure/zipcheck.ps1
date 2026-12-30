Add-Type -AssemblyName System.IO.Compression.FileSystem
$z = [System.IO.Compression.ZipFile]::OpenRead('@HOME@/Downloads\fixes-20261129-rev4.zip')
$z.Entries | ForEach-Object { $_.FullName + '  ' + $_.Length }
$z.Dispose()
