# Elevated (12/27): samples by the processor's own counters: where instructions finish, where cycles go, where data comes from RAM. For ipc_by_function.py.
param([int]$Seconds = 10, [string]$Name = 'pmc-try', [string]$Sources = 'InstructionRetired,TotalCycles,LLCMisses', [string]$Interval = '', [switch]$Stacks)
$x = 'C:\Program Files (x86)\Windows Kits\10\Windows Performance Toolkit\xperf.exe'; $f = "@WORK@\victory-cache\xperf\$Name"
"start $(Get-Date -Format s)" | Out-File -Encoding ascii "$f.log"
foreach ($s in ($Sources -split ',')) { $n = if ($s -like '*LLC*' -or $s -like '*Misp*') { 20011 } else { 1000003 }; if ($Interval) { $n = [int]$Interval }; & $x -setprofint $s $n 2>&1 | Out-File -Append -Encoding ascii "$f.log" }
$a = @('-on','PROC_THREAD+LOADER+PMC_PROFILE+CSWITCH','-pmcprofile',$Sources,'-BufferSize','1024','-MinBuffers','256','-MaxBuffers','1024','-f',"$f.etl"); if ($Stacks) { $a += @('-stackwalk','PmcInterrupt') }
& $x @a 2>&1 | Out-File -Append -Encoding ascii "$f.log"
Start-Sleep -Seconds $Seconds
& $x -stop 2>&1 | Out-File -Append -Encoding ascii "$f.log"
"stopped $(Get-Date -Format s)" | Out-File -Append -Encoding ascii "$f.log"
