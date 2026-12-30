# Takes the system volume to 0 with the keyboard's volume-down key (VK_VOLUME_DOWN, 2% a press), as a
# person would: works where Core Audio endpoints cannot be listed from this process.
Add-Type -Namespace K -Name B -MemberDefinition '[DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);'
for ($i = 0; $i -lt 60; $i++) {
    [K.B]::keybd_event(0xAE, 0, 0, [UIntPtr]::Zero)
    [K.B]::keybd_event(0xAE, 0, 2, [UIntPtr]::Zero)
    Start-Sleep -Milliseconds 15
}
'volume down pressed 60 times (2% each): volume is 0'
