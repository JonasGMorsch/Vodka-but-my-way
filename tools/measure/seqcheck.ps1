Select-String -Path '@WORK@\victory-cache\setup-log.txt' -Pattern 'RUN #(13[0-9]|12[89]) start|RUN#(13[0-9]) end' | ForEach-Object { $_.Line }
