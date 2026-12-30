Get-ChildItem -Recurse '@WORK@\to-team\fixes-20261128' | ForEach-Object { $_.FullName + '  ' + $_.Length }
