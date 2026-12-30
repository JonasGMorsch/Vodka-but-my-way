cargo check -p victory-gpu --locked 2>&1 | Out-File -FilePath '@WORK@\victory-cache\logs\check1.txt' -Encoding utf8
"cargo exit: $LASTEXITCODE"
Select-String -Path '@WORK@\victory-cache\logs\check1.txt' -Pattern '^error' | Select-Object -First 10
"done"
