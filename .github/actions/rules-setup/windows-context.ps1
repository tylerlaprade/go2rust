Add-Type -Name WindowsContext -Namespace GoRuntime -MemberDefinition @'
[DllImport("kernel32.dll", SetLastError = true)]
static extern bool InitializeContext(IntPtr buffer, uint flags, out IntPtr context, ref uint length);

public static uint Size() {
    const uint ContextAll = 0x10001f, ContextXState = 0x100040;
    uint length = 0;
    if (InitializeContext(IntPtr.Zero, ContextAll | ContextXState, out _, ref length)
        || Marshal.GetLastWin32Error() != 122 || length == 0)
        throw new InvalidOperationException("Could not measure the Windows exception context");
    return length;
}
'@
$context = [GoRuntime.WindowsContext]::Size()
Write-Host "Windows x64 exception context is $context bytes"
$stackSystem = 4096
$dispatch = 2048
if ($context + $dispatch -gt $stackSystem) {
  "GO2RUST_NATIVE_GO=unreliable" >> $env:GITHUB_ENV
  Write-Host "::warning::Go can corrupt its own memory on this runner (https://go.dev/issue/81238), so fixtures are compared with expected_output.txt"
}
