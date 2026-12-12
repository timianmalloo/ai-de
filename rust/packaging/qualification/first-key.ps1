param(
    [Parameter(Mandatory = $true)][string]$ExePath,
    [Parameter(Mandatory = $true)][string]$EvidencePath
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Text;

public static class FirstKeyNative
{
    [StructLayout(LayoutKind.Sequential)]
    public struct Rect { public int Left, Top, Right, Bottom; }

    [StructLayout(LayoutKind.Sequential)]
    public struct GuiThreadInfo
    {
        public uint Size, Flags;
        public IntPtr Active, Focus, Capture, MenuOwner, MoveSize, Caret;
        public Rect CaretRect;
    }

    [StructLayout(LayoutKind.Sequential)]
    public struct KeybdInput
    {
        public ushort VirtualKey, Scan;
        public uint Flags, Time;
        public UIntPtr ExtraInfo;
    }

    [StructLayout(LayoutKind.Explicit, Size = 40)]
    public struct Input
    {
        [FieldOffset(0)]
        public uint Type;
        [FieldOffset(8)]
        public KeybdInput Keyboard;
    }

    [DllImport("user32.dll", SetLastError = true)]
    public static extern IntPtr OpenInputDesktop(uint flags, bool inherit, uint access);

    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool CloseDesktop(IntPtr desktop);

    [DllImport("user32.dll", SetLastError = true)]
    public static extern IntPtr GetThreadDesktop(uint thread);

    [DllImport("kernel32.dll")]
    public static extern uint GetCurrentThreadId();

    [DllImport("user32.dll", EntryPoint = "GetUserObjectInformationW", CharSet = CharSet.Unicode, SetLastError = true)]
    public static extern bool GetUserObjectInformation(IntPtr handle, int index, StringBuilder name, uint bytes, out uint required);

    [DllImport("user32.dll")]
    public static extern IntPtr GetForegroundWindow();

    [DllImport("user32.dll", SetLastError = true)]
    public static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);

    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool GetGUIThreadInfo(uint thread, ref GuiThreadInfo info);

    [DllImport("user32.dll", SetLastError = true)]
    public static extern IntPtr GetDlgItem(IntPtr window, int id);

    [DllImport("user32.dll", SetLastError = true)]
    public static extern int GetDlgCtrlID(IntPtr window);

    [DllImport("user32.dll", EntryPoint = "GetClassNameW", CharSet = CharSet.Unicode, SetLastError = true)]
    public static extern int GetClassName(IntPtr window, StringBuilder name, int capacity);

    [DllImport("user32.dll", EntryPoint = "SendMessageTimeoutW", CharSet = CharSet.Unicode, SetLastError = true)]
    public static extern IntPtr SendText(IntPtr window, uint message, UIntPtr limit, StringBuilder text, uint flags, uint milliseconds, out UIntPtr result);

    [DllImport("user32.dll", EntryPoint = "SendMessageTimeoutW", SetLastError = true)]
    public static extern IntPtr SendClose(IntPtr window, uint message, UIntPtr unused, IntPtr zero, uint flags, uint milliseconds, out UIntPtr result);

    [DllImport("user32.dll", SetLastError = true)]
    public static extern uint SendInput(uint count, Input[] inputs, int inputSize);
}
'@

function Assert-InputDesktop {
    if ([Diagnostics.Process]::GetCurrentProcess().SessionId -le 0) {
        throw 'HOST_SESSION_NOT_INTERACTIVE'
    }
    $inputDesktop = [FirstKeyNative]::OpenInputDesktop(0, $false, 0x0001)
    if ($inputDesktop -eq [IntPtr]::Zero) {
        throw 'HOST_INPUT_DESKTOP_UNAVAILABLE'
    }
    try {
        $threadDesktop = [FirstKeyNative]::GetThreadDesktop([FirstKeyNative]::GetCurrentThreadId())
        $activeName = [Text.StringBuilder]::new(256)
        $threadName = [Text.StringBuilder]::new(256)
        [uint32]$needed = 0
        if ($threadDesktop -eq [IntPtr]::Zero -or
            -not [FirstKeyNative]::GetUserObjectInformation($inputDesktop, 2, $activeName, 512, [ref]$needed) -or
            -not [FirstKeyNative]::GetUserObjectInformation($threadDesktop, 2, $threadName, 512, [ref]$needed) -or
            $activeName.Length -eq 0 -or $activeName.ToString() -cne $threadName.ToString() -or
            [FirstKeyNative]::GetForegroundWindow() -eq [IntPtr]::Zero) {
            throw 'HOST_DESKTOP_NOT_ACTIVE'
        }
    }
    finally {
        [void][FirstKeyNative]::CloseDesktop($inputDesktop)
    }
}

function Resolve-RunnerPath([string]$path, [string]$root) {
    if (-not [IO.Path]::IsPathFullyQualified($path)) { throw 'PATH_NOT_ABSOLUTE' }
    $full = [IO.Path]::GetFullPath($path)
    if (-not $full.StartsWith(($root.TrimEnd('\') + '\'), [StringComparison]::OrdinalIgnoreCase)) {
        throw 'PATH_OUTSIDE_RUNNER_TEMP'
    }
    $cursor = [IO.Path]::GetDirectoryName($full)
    while ($cursor -and $cursor.Length -ge $root.Length) {
        if ([IO.Directory]::Exists($cursor) -and
            (([IO.File]::GetAttributes($cursor) -band [IO.FileAttributes]::ReparsePoint) -ne 0)) {
            throw 'PATH_REPARSE_POINT'
        }
        if ($cursor -ieq $root) { break }
        $cursor = [IO.Path]::GetDirectoryName($cursor)
    }
    return $full
}

function Read-JsonWhenReady([string]$path, [int]$seconds, [Diagnostics.Process]$owner) {
    $deadline = [Diagnostics.Stopwatch]::StartNew()
    while ($deadline.Elapsed.TotalSeconds -lt $seconds) {
        if ([IO.File]::Exists($path)) {
            try {
                $data = [IO.File]::ReadAllText($path) | ConvertFrom-Json -AsHashtable
                if ($data -is [System.Collections.IDictionary]) { return $data }
            }
            catch [System.Management.Automation.RuntimeException] {
                # The producer may still be writing its bounded JSON receipt.
            }
            catch [System.IO.IOException] {
                # The producer may still hold the file open.
            }
        }
        if ($null -ne $owner -and $owner.HasExited) { throw 'SMOKE_EXITED_BEFORE_READY' }
        Start-Sleep -Milliseconds 50
    }
    throw 'SMOKE_JSON_TIMEOUT'
}

function Assert-Child([object]$id, [Diagnostics.Process]$parent, [string]$role) {
    if ($id -isnot [int] -and $id -isnot [long]) { throw "INVALID_${role}_PID" }
    if ($id -le 0 -or $id -eq $parent.Id) { throw "INVALID_${role}_IDENTITY" }
    $child = [Diagnostics.Process]::GetProcessById([int]$id)
    $null = $child.Handle
    $record = Get-CimInstance Win32_Process -Filter "ProcessId = $id"
    if ($null -eq $record -or $record.ParentProcessId -ne $parent.Id -or
        $child.SessionId -ne $parent.SessionId -or
        $child.StartTime -lt $parent.StartTime -or $child.HasExited) {
        throw "UNOWNED_${role}_PROCESS"
    }
    return $child
}

function Get-WindowPid([IntPtr]$window) {
    [uint32]$id = 0
    $thread = [FirstKeyNative]::GetWindowThreadProcessId($window, [ref]$id)
    if ($thread -eq 0 -or $id -eq 0) { throw 'WINDOW_IDENTITY_UNAVAILABLE' }
    return @{ Pid = [int]$id; Thread = $thread }
}

function Read-WindowText([IntPtr]$window) {
    $text = [Text.StringBuilder]::new(256)
    [UIntPtr]$written = [UIntPtr]::Zero
    if ([FirstKeyNative]::SendText($window, 0x000D, [UIntPtr]::new(256), $text, 3, 1000, [ref]$written) -eq [IntPtr]::Zero -or
        $written.ToUInt64() -ge 255) {
        throw 'WINDOW_TEXT_UNAVAILABLE_OR_TRUNCATED'
    }
    return $text.ToString()
}

function Assert-Control([IntPtr]$window, [int]$id, [string]$class, [int]$expectedProcessId) {
    $control = [FirstKeyNative]::GetDlgItem($window, $id)
    if ($control -eq [IntPtr]::Zero -or [FirstKeyNative]::GetDlgCtrlID($control) -ne $id -or
        (Get-WindowPid $control).Pid -ne $expectedProcessId) {
        throw 'CONTROL_IDENTITY_MISMATCH'
    }
    $name = [Text.StringBuilder]::new(80)
    if ([FirstKeyNative]::GetClassName($control, $name, $name.Capacity) -eq 0 -or
        $name.ToString() -ine $class) {
        throw 'CONTROL_CLASS_MISMATCH'
    }
    return $control
}

function Assert-Foreground([int]$expectedProcessId, [bool]$requireFocus) {
    Assert-InputDesktop
    $window = [FirstKeyNative]::GetForegroundWindow()
    $identity = Get-WindowPid $window
    $class = [Text.StringBuilder]::new(80)
    if ($identity.Pid -ne $expectedProcessId -or
        [FirstKeyNative]::GetClassName($window, $class, $class.Capacity) -eq 0 -or
        $class.ToString() -ine 'AiDeOfflineFilesDraftExample' -or
        (Read-WindowText $window) -cne 'AI-DE First Key Echo (offline smoke)') {
        throw 'FOREGROUND_WINDOW_MISMATCH'
    }
    $status = Assert-Control $window 202 'Static' $expectedProcessId
    $draft = Assert-Control $window 203 'Edit' $expectedProcessId
    if ($requireFocus) {
        $input = Assert-Control $window 201 'Edit' $expectedProcessId
        $gui = [FirstKeyNative+GuiThreadInfo]::new()
        $gui.Size = [Runtime.InteropServices.Marshal]::SizeOf([type][FirstKeyNative+GuiThreadInfo])
        if (-not [FirstKeyNative]::GetGUIThreadInfo($identity.Thread, [ref]$gui) -or
            $gui.Active -ne $window -or $gui.Focus -ne $input) {
            throw 'FOCUSED_INPUT_MISMATCH'
        }
    }
    return @{ Window = $window; Status = $status; Draft = $draft }
}

function Wait-Status([int]$expectedProcessId, [string]$expected, [bool]$focus) {
    $watch = [Diagnostics.Stopwatch]::StartNew()
    while ($watch.Elapsed.TotalSeconds -lt 10) {
        try {
            $surface = Assert-Foreground $expectedProcessId $focus
            if ($expected.Length -eq 0 -or (Read-WindowText $surface.Status) -ceq $expected) {
                return $surface
            }
        }
        catch {
            if ($_.Exception.Message -notin @('FOREGROUND_WINDOW_MISMATCH', 'FOCUSED_INPUT_MISMATCH')) { throw }
        }
        Start-Sleep -Milliseconds 50
    }
    throw 'VISIBLE_STATUS_TIMEOUT'
}

function Wait-ExactExit([Diagnostics.Process]$process, [string]$role) {
    if ($null -eq $process) { return }
    if (-not $process.WaitForExit(4000) -or $process.ExitCode -ne 0) {
        throw "UNFINISHED_${role}_PROCESS"
    }
}

function Assert-Receipt([System.Collections.IDictionary]$receipt, [string]$mode) {
    $expectedOutcome = if ($mode -eq 'refuse') { 'refused' } else { 'echoed' }
    $expectedCount = if ($mode -eq 'refuse') { 0 } else { 1 }
    $expectedEcho = if ($mode -eq 'refuse') { $null } else { 90 }
    if ($receipt.mode -cne $mode -or $receipt.outcome -cne $expectedOutcome -or
        $receipt.first_byte -cne 90 -or $receipt.selected_bytes -cne $expectedCount -or
        $receipt.echo_byte -cne $expectedEcho -or $receipt.decoy_bytes -cne 0 -or
        $receipt.draft_unchanged -cne $true -or $receipt.readiness_pending -cne $true -or
        $receipt.cleanup_complete -cne $true -or
        $receipt.selected_launch_failed -cne ($mode -eq 'refuse')) {
        throw 'RECEIPT_CONTRACT_MISMATCH'
    }
}

function Invoke-Case([string]$mode, [string]$exe, [string]$runnerTemp) {
    $directory = Join-Path $runnerTemp ('first-key-' + [Guid]::NewGuid().ToString('N'))
    if ([IO.Directory]::Exists($directory)) { throw 'SCRATCH_ALREADY_EXISTS' }
    [void][IO.Directory]::CreateDirectory($directory)
    $readyPath = Join-Path $directory 'ready.json'
    $resultPath = Join-Path $directory 'result.json'
    $parent = $null
    $selected = $null
    $decoy = $null
    $surface = $null
    $failure = $null
    $observation = $null
    try {
        $start = [Diagnostics.ProcessStartInfo]::new($exe)
        $start.UseShellExecute = $false
        $start.WorkingDirectory = $directory
        [void]$start.ArgumentList.Add('--smoke')
        [void]$start.ArgumentList.Add($mode)
        [void]$start.ArgumentList.Add('--receipt-dir')
        [void]$start.ArgumentList.Add($directory)
        $start.Environment.Clear()
        $start.Environment['SystemRoot'] = $env:SystemRoot
        $start.Environment['WINDIR'] = $env:SystemRoot
        $start.Environment['TEMP'] = $directory
        $start.Environment['TMP'] = $directory
        $start.Environment['PATH'] = Join-Path $env:SystemRoot 'System32'
        $parent = [Diagnostics.Process]::Start($start)
        if ($null -eq $parent) { throw 'SMOKE_LAUNCH_FAILED' }
        $null = $parent.Handle
        $ready = Read-JsonWhenReady $readyPath 15 $parent
        if ($ready.mode -cne $mode -or $ready.readiness_pending -cne $true -or
            $ready.window_title -cne 'AI-DE First Key Echo (offline smoke)' -or
            $ready.input_ready -cne $true) {
            throw 'READY_CONTRACT_MISMATCH'
        }
        $decoy = Assert-Child $ready.decoy_pid $parent 'DECOY'
        if ($mode -eq 'refuse') {
            if ($null -ne $ready.selected_pid) { throw 'REFUSE_SELECTED_MUST_BE_ABSENT' }
            $expected = 'First key refused: selected child unavailable'
        }
        else {
            $selected = Assert-Child $ready.selected_pid $parent 'SELECTED'
            if ($selected.Id -eq $decoy.Id) { throw 'SELECTED_IS_DECOY' }
            $expected = 'First key echoed: Z.'
        }
        $surface = Wait-Status $parent.Id '' $true
        $draftBefore = Read-WindowText $surface.Draft
        # Recheck the desktop, parent PID and exact focused EDIT immediately before the only injection.
        if (($null -ne $selected -and $selected.HasExited) -or $decoy.HasExited -or $parent.HasExited) {
            throw 'CHILD_EXITED_BEFORE_INPUT'
        }
        $press = [FirstKeyNative+Input]::new()
        $press.Type = 1
        $pressKey = [FirstKeyNative+KeybdInput]::new()
        $pressKey.Scan = 90
        $pressKey.Flags = 4
        $press.Keyboard = $pressKey
        $release = [FirstKeyNative+Input]::new()
        $release.Type = 1
        $releaseKey = [FirstKeyNative+KeybdInput]::new()
        $releaseKey.Scan = 90
        $releaseKey.Flags = 6
        $release.Keyboard = $releaseKey
        $keys = [FirstKeyNative+Input[]]@($press, $release)
        $surface = Assert-Foreground $parent.Id $true
        if ([FirstKeyNative]::SendInput(2, $keys, [Runtime.InteropServices.Marshal]::SizeOf([type][FirstKeyNative+Input])) -ne 2) {
            throw 'UNICODE_INPUT_PARTIAL_OR_BLOCKED'
        }
        $surface = Wait-Status $parent.Id $expected $false
        $draftAfter = Read-WindowText $surface.Draft
        if ($draftBefore -cne $draftAfter) { throw 'DRAFT_MUTATED' }
        # WM_CLOSE is limited to the owned, previously verified top-level window.
        if ((Get-WindowPid $surface.Window).Pid -ne $parent.Id) { throw 'CLOSE_TARGET_CHANGED' }
        [UIntPtr]$closeResult = [UIntPtr]::Zero
        if ([FirstKeyNative]::SendClose($surface.Window, 0x0010, [UIntPtr]::Zero, [IntPtr]::Zero, 3, 1000, [ref]$closeResult) -eq [IntPtr]::Zero) {
            throw 'OWNED_WINDOW_CLOSE_TIMEOUT'
        }
        Wait-ExactExit $selected 'SELECTED'
        Wait-ExactExit $decoy 'DECOY'
        Wait-ExactExit $parent 'PARENT'
        $result = Read-JsonWhenReady $resultPath 5 $null
        Assert-Receipt $result $mode
        $observation = [ordered]@{
            mode = $mode
            outcome = $result.outcome
            first_byte = $result.first_byte
            selected_bytes = $result.selected_bytes
            echo_byte = $result.echo_byte
            decoy_bytes = $result.decoy_bytes
            draft_unchanged = $true
            readiness_pending = $true
            cleanup_complete = $true
            selected_launch_failed = $result.selected_launch_failed
        }
    }
    catch {
        $failure = $_
    }
    finally {
        # On failure, try only the exact owned window; never kill a PID or send input to recover.
        if ($null -ne $failure -and $null -ne $surface -and $null -ne $parent) {
            try {
                if ((Get-WindowPid $surface.Window).Pid -eq $parent.Id) {
                    [UIntPtr]$ignored = [UIntPtr]::Zero
                    [void][FirstKeyNative]::SendClose($surface.Window, 0x0010, [UIntPtr]::Zero, [IntPtr]::Zero, 3, 1000, [ref]$ignored)
                }
            }
            catch { }
        }
        if ($null -ne $parent) {
            foreach ($child in @($selected, $decoy, $parent)) {
                if ($null -ne $child) {
                    try { Wait-ExactExit $child 'CLEANUP' }
                    catch {
                        if ($null -eq $failure) { $failure = $_ }
                        else {
                            $failure = [InvalidOperationException]::new(
                                "CASE_FAILED_AND_CLEANUP_INCOMPLETE: $($failure.Exception.Message)")
                        }
                    }
                    $child.Dispose()
                }
            }
        }
        if ($null -eq $failure) {
            foreach ($file in @($readyPath, $resultPath)) {
                if ([IO.File]::Exists($file)) { [IO.File]::Delete($file) }
            }
            [IO.Directory]::Delete($directory, $false)
        }
    }
    if ($null -ne $failure) { throw $failure }
    return $observation
}

if ($env:GITHUB_ACTIONS -cne 'true' -or $env:RUNNER_ENVIRONMENT -cne 'github-hosted' -or
    $env:RUNNER_OS -cne 'Windows' -or $env:RUNNER_ARCH -cne 'X64' -or
    -not [Environment]::Is64BitProcess -or
    [Runtime.InteropServices.RuntimeInformation]::OSArchitecture -ne [Runtime.InteropServices.Architecture]::X64) {
    throw 'GITHUB_HOSTED_WINDOWS_X64_REQUIRED'
}
Assert-InputDesktop
if (-not [IO.Path]::IsPathFullyQualified($env:RUNNER_TEMP) -or
    -not [IO.Directory]::Exists($env:RUNNER_TEMP)) { throw 'RUNNER_TEMP_UNAVAILABLE' }
$runnerTemp = [IO.Path]::GetFullPath($env:RUNNER_TEMP).TrimEnd('\')
$exe = Resolve-RunnerPath $ExePath $runnerTemp
$evidence = Resolve-RunnerPath $EvidencePath $runnerTemp
if ($exe -ieq $evidence -or [IO.Path]::GetExtension($exe) -ine '.exe' -or
    -not [IO.File]::Exists($exe) -or [IO.File]::Exists($evidence) -or
    (([IO.File]::GetAttributes($exe) -band [IO.FileAttributes]::ReparsePoint) -ne 0)) {
    throw 'INVALID_INPUT_OR_EXISTING_EVIDENCE'
}
if ($env:GITHUB_SHA -cnotmatch '^[0-9a-f]{40}$' -or
    $env:GITHUB_RUN_ID -notmatch '^[0-9]+$' -or
    $env:GITHUB_RUN_ATTEMPT -notmatch '^[0-9]+$') {
    throw 'RUN_IDENTITY_UNAVAILABLE'
}
$started = [DateTimeOffset]::UtcNow
$exeHash = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant()
$refused = Invoke-Case 'refuse' $exe $runnerTemp
$echoed = Invoke-Case 'echo' $exe $runnerTemp
$record = [ordered]@{
    source_sha = $env:GITHUB_SHA.ToLowerInvariant()
    exe_sha256 = $exeHash
    started_utc = $started.ToString('o')
    finished_utc = [DateTimeOffset]::UtcNow.ToString('o')
    runner_os = 'Windows'
    runner_arch = 'X64'
    runner_environment = 'github-hosted'
    run_id = $env:GITHUB_RUN_ID
    run_attempt = $env:GITHUB_RUN_ATTEMPT
    cases = @($refused, $echoed)
}
$staged = Join-Path $runnerTemp ('first-key-evidence-' + [Guid]::NewGuid().ToString('N') + '.json')
try {
    [IO.File]::WriteAllText($staged, ($record | ConvertTo-Json -Depth 6), [Text.UTF8Encoding]::new($false))
    [IO.File]::Move($staged, $evidence)
}
finally {
    if ([IO.File]::Exists($staged)) { [IO.File]::Delete($staged) }
}
