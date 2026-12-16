# Embedded session bootstrap. Paths come from the host's allowlisted environment.
Set-Variable -Scope Script -Name AideHostWorkspace -Value $env:AIDE_HOST_WORKSPACE -Option ReadOnly
Set-Variable -Scope Script -Name AideHostCli -Value $env:AIDE_HOST_TOOLS -Option ReadOnly
Set-Variable -Scope Script -Name AideHostData -Value (Join-Path $env:AIDE_HOST_SESSION 'workbench') -Option ReadOnly
$historyPath = Join-Path $env:AIDE_HOST_SESSION 'history.txt'
Remove-Item Env:AIDE_HOST_WORKSPACE, Env:AIDE_HOST_TOOLS, Env:AIDE_HOST_SESSION -ErrorAction SilentlyContinue

# Give Tools the same startup environment, even if the shell later adds credentials.
$aideEnvironment = @{}
foreach ($name in 'APPDATA', 'COMSPEC', 'LOCALAPPDATA', 'PATH', 'PATHEXT',
    'POWERSHELL_TELEMETRY_OPTOUT', 'POWERSHELL_UPDATECHECK', 'PSModulePath',
    'SystemRoot', 'TEMP', 'TMP', 'USERPROFILE', 'WINDIR') {
    $aideEnvironment[$name] = [Environment]::GetEnvironmentVariable($name)
}
Set-Variable -Scope Script -Name AideHostEnvironment -Value $aideEnvironment -Option ReadOnly
Remove-Variable aideEnvironment

# These host-validated paths are deliberately applied AFTER the Tools snapshot.
Set-Variable -Scope Script -Name AideDevBin -Value $env:AIDE_HOST_DEV_BIN -Option ReadOnly
Set-Variable -Scope Script -Name AideRustupHome -Value $env:AIDE_HOST_RUSTUP_HOME -Option ReadOnly
if ($env:AIDE_HOST_INTERACTIVE_PATH) {
    $env:PATH += [IO.Path]::PathSeparator + $env:AIDE_HOST_INTERACTIVE_PATH
}
Remove-Item Env:AIDE_HOST_INTERACTIVE_PATH, Env:AIDE_HOST_DEV_BIN, Env:AIDE_HOST_RUSTUP_HOME -ErrorAction SilentlyContinue

function global:aide-dev {
    if ($args.Count -ne 0) {
        [Console]::Error.WriteLine('aide-desktop: NATIVE_DEV_ARGUMENTS: Use aide-dev without arguments. It enables Rust for this shell session only.')
        return
    }
    if (-not $script:AideDevBin -or -not $script:AideRustupHome) {
        [Console]::Error.WriteLine('aide-desktop: NATIVE_DEV_UNAVAILABLE: Install Rust with rustup.exe in your OS profile .cargo/bin and a toolchain in .rustup, then reopen and run aide-dev. Tools remain isolated.')
        return
    }
    if (-not $env:RUSTUP_HOME) { $env:PATH += [IO.Path]::PathSeparator + $script:AideDevBin }
    $env:RUSTUP_HOME = $script:AideRustupHome
    $env:RUSTUP_AUTO_INSTALL = '0'
    $env:RUSTUP_NO_UPDATE_CHECK = '1'
    # Never reuse user Cargo configuration, registry credentials or history.
    $env:CARGO_HOME = Join-Path $env:USERPROFILE 'cargo'
    [Console]::WriteLine('aide-desktop: NATIVE_DEV_READY: Rust enabled for this shell session only; Cargo uses empty session configuration. Tools remain isolated.')
}

function global:aide-tools {
    if ($args.Count -eq 1 -and $args[0] -in '--help', '-Help', '-h') {
        Write-Host 'aide-tools [--data DIR] [--entries DIR] [--evidence DIR]'
        Write-Host 'Uses the starting workspace. Type quit in Tools to return to PowerShell.'
        Write-Host 'Tools reuse session data by default. Choose --data to keep state across desktop sessions.'
        return
    }
    if (-not $script:AideHostCli) {
        [Console]::Error.WriteLine('aide-desktop: NATIVE_TOOLS_UNAVAILABLE: Place aide-cli.exe next to aide-desktop.exe and reopen.')
        return
    }

    $options = @{ '--data' = $script:AideHostData }
    $seen = @{}
    for ($index = 0; $index -lt $args.Count; $index += 2) {
        $flag = [string]$args[$index]
        if ($flag -notin '--data', '--entries', '--evidence' -or
            $seen.ContainsKey($flag) -or
            $index + 1 -ge $args.Count -or
            [string]::IsNullOrWhiteSpace($args[$index + 1]) -or
            ([string]$args[$index + 1]).StartsWith('--')) {
            [Console]::Error.WriteLine('aide-desktop: NATIVE_TOOLS_ARGUMENTS: Use aide-tools --help for accepted directory options.')
            return
        }
        $seen[$flag] = $true
        $options[$flag] = [string]$args[$index + 1]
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
