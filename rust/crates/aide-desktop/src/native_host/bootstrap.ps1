# Embedded session bootstrap. Paths come from the host's allowlisted environment.
Set-Variable -Scope Script -Name AideHostDesktop -Value $env:AIDE_HOST_DESKTOP -Option ReadOnly
Set-Variable -Scope Script -Name AideHostWorkspace -Value $env:AIDE_HOST_WORKSPACE -Option ReadOnly
Set-Variable -Scope Script -Name AideHostCli -Value $env:AIDE_HOST_TOOLS -Option ReadOnly
Set-Variable -Scope Script -Name AideHostData -Value (Join-Path $env:AIDE_HOST_SESSION 'workbench') -Option ReadOnly
Set-Variable -Scope Script -Name AideHostSession -Value $env:AIDE_HOST_SESSION -Option ReadOnly
$historyPath = Join-Path $env:AIDE_HOST_SESSION 'history.txt'
Remove-Item Env:AIDE_HOST_DESKTOP, Env:AIDE_HOST_WORKSPACE, Env:AIDE_HOST_TOOLS, Env:AIDE_HOST_SESSION -ErrorAction SilentlyContinue

# Give Tools the same startup environment, even if the shell later adds credentials.
$aideEnvironment = @{}
foreach ($name in 'APPDATA', 'COMSPEC', 'LOCALAPPDATA', 'PATH', 'PATHEXT',
    'POWERSHELL_TELEMETRY_OPTOUT', 'POWERSHELL_UPDATECHECK', 'PSModulePath',
    'SystemRoot', 'TEMP', 'TMP', 'USERPROFILE', 'WINDIR') {
    $aideEnvironment[$name] = [Environment]::GetEnvironmentVariable($name)
}
Set-Variable -Scope Script -Name AideHostEnvironment -Value $aideEnvironment -Option ReadOnly
Remove-Variable aideEnvironment

# Machine tools are deliberately applied AFTER the Tools snapshot.
if ($env:AIDE_HOST_INTERACTIVE_PATH) {
    $env:PATH += [IO.Path]::PathSeparator + $env:AIDE_HOST_INTERACTIVE_PATH
}
Remove-Item Env:AIDE_HOST_INTERACTIVE_PATH -ErrorAction SilentlyContinue

function Stop-AideHostHelper($child) {
    try {
        $child.StandardInput.Close()
        if (-not $child.WaitForExit(3000)) {
            $child.Kill()
            if (-not $child.WaitForExit(3000)) { [Environment]::Exit(70) }
        }
    }
    catch {
        if (-not $child.HasExited) { [Environment]::Exit(70) }
    }
    finally {
        $child.Dispose()
    }
}

function Start-AideHostHelper([hashtable]$request) {
    $info = [System.Diagnostics.ProcessStartInfo]::new($script:AideHostDesktop)
    $info.UseShellExecute = $false
    $info.CreateNoWindow = $true
    $info.RedirectStandardInput = $true
    $info.RedirectStandardOutput = $true
    $info.StandardInputEncoding = [Text.UTF8Encoding]::new($false)
    $info.StandardOutputEncoding = [Text.UTF8Encoding]::new($false)
    $info.WorkingDirectory = $script:AideHostWorkspace
    $info.ArgumentList.Add('--native-host-helper')
    $info.Environment.Clear()
    foreach ($entry in $script:AideHostEnvironment.GetEnumerator()) {
        $info.Environment[$entry.Key] = $entry.Value
    }
    $info.Environment['AIDE_HOST_HELPER'] = '1'

    $child = [System.Diagnostics.Process]::Start($info)
    $ready = $false
    try {
        $child.StandardInput.WriteLine(($request | ConvertTo-Json -Compress -ErrorAction Stop))
        $line = $child.StandardOutput.ReadLineAsync().WaitAsync([TimeSpan]::FromSeconds(8)).GetAwaiter().GetResult()
        if (-not $line) { throw 'No helper response' }
        $reply = ConvertFrom-Json -InputObject $line -ErrorAction Stop
        if ($reply.ok -ne $true) { throw "Helper failed ($($reply.error)) after $($reply.elapsedMs) ms" }
        $ready = $true
        return @{ Process = $child; Reply = $reply }
    }
    finally {
        if (-not $ready) { Stop-AideHostHelper $child }
    }
}

$script:AideHostRust = $null
function global:aide-dev {
    if ($args.Count -ne 0) {
        [Console]::Error.WriteLine('aide-desktop: NATIVE_DEV_ARGUMENTS: Use aide-dev without arguments. It enables Rust for this shell session only.')
        return
    }
    try {
        if ($null -ne $script:AideHostRust -and $script:AideHostRust.Process.HasExited) {
            throw 'The Rust helper lease ended. Reopen the desktop before enabling Rust again.'
        }
        if ($null -eq $script:AideHostRust) {
            $session = $null
            try {
                $session = Start-AideHostHelper @{ mode = 'rust' }
                # Exit closes the pipe before the desktop drains its Job and removes scratch.
                Register-EngineEvent -SourceIdentifier PowerShell.Exiting -MessageData $session.Process -Action {
                    $child = $event.MessageData
                    try {
                        $child.StandardInput.Close()
                        $null = $child.WaitForExit(3000)
                    }
                    finally {
                        $child.Dispose()
                    }
                } -ErrorAction Stop | Out-Null
                $script:AideHostRust = $session
            }
            finally {
                if ($null -eq $script:AideHostRust -and $null -ne $session) {
                    Stop-AideHostHelper $session.Process
                }
            }
        }
    }
    catch {
        [Console]::Error.WriteLine("aide-desktop: NATIVE_DEV_UNAVAILABLE: Rust lookup or pinned session setup failed. Check rustup.exe in the OS profile .cargo/bin and .rustup. Tools remain isolated. $($_.Exception.Message)")
        return
    }
    $bin = $script:AideHostRust.Reply.bin
    if ($env:PATH.Split([IO.Path]::PathSeparator) -notcontains $bin) {
        $env:PATH += [IO.Path]::PathSeparator + $bin
    }
    $env:RUSTUP_HOME = $script:AideHostRust.Reply.home
    $env:RUSTUP_AUTO_INSTALL = '0'
    $env:RUSTUP_NO_UPDATE_CHECK = '1'
    # Never reuse user Cargo configuration, registry credentials or history.
    $env:CARGO_HOME = Join-Path $script:AideHostSession 'cargo'
    [Console]::WriteLine("aide-desktop: NATIVE_DEV_READY: Rust enabled for this shell session only; Cargo uses empty session configuration. Tools remain isolated. Helper setup: $($script:AideHostRust.Reply.elapsedMs) ms.")
}

function global:aide-tools {
    if ($args.Count -eq 1 -and $args[0] -in '--help', '-Help', '-h') {
        Write-Host 'aide-tools [--side] [--data DIR] [--entries DIR] [--evidence DIR]'
        Write-Host 'Use --side to open a separate console while continuing in PowerShell.'
        Write-Host 'Uses the starting workspace. Type quit in Tools to return to PowerShell.'
        Write-Host 'Inline and side Tools use separate session data by default. Use --data DIR for persistent notes and --entries DIR for persistent notebooks.'
        return
    }
    if (-not $script:AideHostCli) {
        [Console]::Error.WriteLine('aide-desktop: NATIVE_TOOLS_UNAVAILABLE: Place aide-cli.exe next to aide-desktop.exe and reopen.')
        return
    }

    $options = @{ '--data' = $script:AideHostData }
    $seen = @{}
    $side = $false
    for ($index = 0; $index -lt $args.Count; $index++) {
        $flag = [string]$args[$index]
        if ($flag -eq '--side' -and -not $side) {
            $side = $true
            continue
        }
        if ($flag -notin '--data', '--entries', '--evidence' -or
            $seen.ContainsKey($flag) -or
            $index + 1 -ge $args.Count -or
            [string]::IsNullOrWhiteSpace($args[$index + 1]) -or
            ([string]$args[$index + 1]).StartsWith('--')) {
            [Console]::Error.WriteLine('aide-desktop: NATIVE_TOOLS_ARGUMENTS: Use aide-tools --help for accepted directory options.')
            return
        }
        $seen[$flag] = $true
        $index++
        $options[$flag] = [string]$args[$index]
    }

    if (-not $seen.ContainsKey('--entries') -and -not $seen.ContainsKey('--data')) {
        $entryName = if ($side) { 'entries-side' } else { 'entries-inline' }
        $options['--entries'] = Join-Path $script:AideHostSession $entryName
        Write-Host 'Session notebooks are temporary. Closing this desktop removes them. Use --entries DIR for persistent work.'
    }
    if ($side) {
        if (-not $seen.ContainsKey('--data')) {
            $options['--data'] = Join-Path $script:AideHostSession 'workbench-side'
        }
        $session = $null
        try {
            $session = Start-AideHostHelper @{
                mode = 'side'
                data = $options['--data']
                entries = $options['--entries']
                evidence = $options['--evidence']
            }
            Write-Host "aide-desktop: NATIVE_SIDE_READY: Tools process $($session.Reply.pid) opened in a separate console after $($session.Reply.elapsedMs) ms."
        }
        catch {
            [Console]::Error.WriteLine('aide-desktop: NATIVE_TOOLS_FAILED: Could not open the sibling workbench console.')
        }
        finally {
            if ($null -ne $session) { Stop-AideHostHelper $session.Process }
        }
        return
    }

    $info = [System.Diagnostics.ProcessStartInfo]::new($script:AideHostCli)
    $info.UseShellExecute = $false
    $info.WorkingDirectory = $script:AideHostWorkspace
    $info.Environment.Clear()
    foreach ($entry in $script:AideHostEnvironment.GetEnumerator()) {
        $info.Environment[$entry.Key] = $entry.Value
    }
    $info.ArgumentList.Add('--workbench')
    foreach ($flag in '--data', '--entries', '--evidence') {
        if ($options.ContainsKey($flag)) {
            $info.ArgumentList.Add($flag)
            $info.ArgumentList.Add($options[$flag])
        }
    }

    $child = $null
    try {
        $child = [System.Diagnostics.Process]::Start($info)
        $child.WaitForExit()
        if ($child.ExitCode -ne 0) {
            [Console]::Error.WriteLine("aide-desktop: NATIVE_TOOLS_EXIT: Workbench exited with code $($child.ExitCode).")
        }
    }
    catch {
        [Console]::Error.WriteLine('aide-desktop: NATIVE_TOOLS_FAILED: Could not run the sibling workbench. Check the executable and directory options.')
    }
    finally {
        if ($null -ne $child) {
            try {
                if (-not $child.HasExited) {
                    $child.Kill()
                    if (-not $child.WaitForExit(3000)) { [Environment]::Exit(70) }
                }
            }
            catch {
                # Keep the shell from competing for input with a child we could not stop.
                [Environment]::Exit(70)
            }
            finally {
                $child.Dispose()
            }
        }
    }
}
Set-Alias -Name aide -Value aide-tools -Scope Global

$shortcut = ''
try {
    Import-Module -Name (Join-Path $PSHOME 'Modules/PSReadLine/PSReadLine.psd1') -ErrorAction Stop
    Set-PSReadLineOption -HistorySaveStyle SaveNothing -HistorySavePath $historyPath -PredictionSource None -ErrorAction Stop
    $existingBinding = Get-PSReadLineKeyHandler -Bound -ErrorAction Stop |
        Where-Object Key -Match '^Alt\+F12(?:,|$)'
    if ($script:AideHostCli -and -not $existingBinding) {
        Set-PSReadLineKeyHandler -Chord Alt+F12 -BriefDescription AideTools -Description 'Open AI-DE Tools' -ErrorAction Stop -ScriptBlock {
            param($key, $arg)
            [Console]::WriteLine()
            try { aide-tools }
            finally { [Microsoft.PowerShell.PSConsoleReadLine]::InvokePrompt($null, [Console]::CursorTop) }
        }
        $shortcut = ' or press Alt+F12'
    }
}
catch {
    Write-Host 'aide-desktop: PSReadLine session setup was unavailable. Use the aide-tools command.'
}
Write-Host "AI-DE | PowerShell. Type aide$shortcut for Tools, aide-tools --help for options, or exit to close."
Write-Host 'Git, dotnet and node use validated Program Files installs when present. Type aide-dev to enable installed Rust for this session.'
