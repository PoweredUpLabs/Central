# Shows the vault key that Central saved for you in Windows Credential Manager.
# It reads one entry, only on this PC. Nothing is sent, copied or written to a file.
& {
    $target = '{{TARGET}}'
    $name = New-Object Reflection.AssemblyName 'CentralKeyReader'
    $type = [AppDomain]::CurrentDomain.DefineDynamicAssembly($name, 'Run').DefineDynamicModule('m').DefineType('Cred', 'Public')
    $read = $type.DefinePInvokeMethod('CredReadW', 'advapi32.dll', 'Public,Static,PinvokeImpl', 'Standard', [bool], [Type[]]@([string], [int], [int], [IntPtr].MakeByRefType()), 'Winapi', 'Unicode')
    $read.SetImplementationFlags('PreserveSig')
    $free = $type.DefinePInvokeMethod('CredFree', 'advapi32.dll', 'Public,Static,PinvokeImpl', 'Standard', [void], [Type[]]@([IntPtr]), 'Winapi', 'Unicode')
    $free.SetImplementationFlags('PreserveSig')
    $api = $type.CreateType()
    $cred = [IntPtr]::Zero
    if (-not $api::CredReadW($target, 1, 0, [ref]$cred)) {
        'No saved vault key was found for this Windows user.'
        return
    }
    try {
        # CREDENTIALW: the size of the saved text, then a pointer to it (UTF-16LE).
        $sizeAt = 16 + 2 * [IntPtr]::Size
        $size = [Runtime.InteropServices.Marshal]::ReadInt32($cred, $sizeAt)
        $text = [Runtime.InteropServices.Marshal]::ReadIntPtr($cred, $sizeAt + [IntPtr]::Size)
        [Runtime.InteropServices.Marshal]::PtrToStringUni($text, $size / 2)
    } finally {
        $api::CredFree($cred)
    }
}
