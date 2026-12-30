"""R231: R224 repeat on the release binary (split port inside, off) + xperf sampling (prof231) once in prison."""
S = r'@WORK@\victory-cache\scripts'
s = open(S + r'\launch_r224.ps1', encoding='utf-8').read()
assert s.count('# R224:') == 1
s = s.replace('# R224:', '# R231: R224 repeat (release binary 21:47 with SUBMIT_SPLIT port, off) + prof231 xperf capture in prison (prof_when_prison.ps1). Was R224:')
s = s.replace('RUN #224 start (R194 + CATCHUP=0 + STAGE_MS=16)', 'RUN #231 start (R224 repeat + xperf prof231)')
s = s.replace('run224', 'run231').replace('RUN#224', 'RUN#231')
assert 'run224' not in s and 'RUN#224' not in s and 'RUN #231 start' in s
open(S + r'\launch_r231.ps1', 'w', encoding='utf-8').write(s)

w = r'''# Waits for "RUN#<N> SCENE prison" in setup-log, lets it settle, then runs profile_capture.ps1 elevated (UAC prompt).
param([string]$Run = '231', [int]$Settle = 45, [int]$Seconds = 20)
$Log = '@WORK@\victory-cache\setup-log.txt'
$deadline = (Get-Date).AddMinutes(12)
while ((Get-Date) -lt $deadline) {
  if (Select-String -Path $Log -Pattern ("RUN#{0} SCENE prison" -f $Run) -Quiet) { break }
  if (Select-String -Path $Log -Pattern ("RUN#{0} end why=" -f $Run) -Quiet) { Add-Content $Log ("[{0}] prof{1}: run ended before prison" -f (Get-Date -Format 'HH:mm:ss'), $Run); exit 1 }
  Start-Sleep -Seconds 5
}
Start-Sleep -Seconds $Settle
Add-Content $Log ("[{0}] prof{1}: xperf capture {2}s (elevated)" -f (Get-Date -Format 'HH:mm:ss'), $Run, $Seconds)
$p = Start-Process powershell -Verb RunAs -Wait -PassThru -ArgumentList ('-NoProfile -ExecutionPolicy Bypass -File "@WORK@\victory-cache\scripts\profile_capture.ps1" -Name prof' + $Run + ' -Seconds ' + $Seconds)
Add-Content $Log ("[{0}] prof{1}: capture done exit={2}" -f (Get-Date -Format 'HH:mm:ss'), $Run, $p.ExitCode)
'''
open(S + r'\prof_when_prison.ps1', 'w', encoding='utf-8').write(w)
print('ok')
