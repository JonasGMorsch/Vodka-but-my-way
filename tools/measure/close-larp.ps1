# Closes a running larp cleanly: posts WM_SYSCOMMAND/SC_CLOSE to its window, the same command Alt+F4
# makes. larp's window procedure ends the title on it (suspend routines, then exit). Used because the
# title swallows Alt+F4 on 1.2.4 builds. Falls back to nothing: never kills the process.
param([string[]]$Names = @('larp-ports', 'larp'))
Add-Type -Namespace W -Name U -MemberDefinition @'
[DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr h, uint m, IntPtr w, IntPtr l);
'@
$sent = 0
foreach ($p in Get-Process -Name $Names -ErrorAction SilentlyContinue) {
    if ($p.MainWindowHandle -ne [IntPtr]::Zero) {
        [void][W.U]::PostMessageW($p.MainWindowHandle, 0x0112, [IntPtr]0xF060, [IntPtr]::Zero)
        Write-Host "close sent to $($p.ProcessName) pid $($p.Id)"
        $sent++
    }
}
if ($sent -eq 0) { Write-Host 'no larp window found' }
