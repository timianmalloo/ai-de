# Embedded session bootstrap. Paths come from the host's allowlisted environment.
Set-Variable -Scope Script -Name AideHostWorkspace -Value $env:AIDE_HOST_WORKSPACE -Option ReadOnly
Set-Variable -Scope Script -Name AideHostCli -Value $env:AIDE_HOST_TOOLS -Option ReadOnly
Set-Variable -Scope Script -Name AideHostData -Value (Join-Path $env:AIDE_HOST_SESSION 'workbench') -Option ReadOnly
Set-Variable -Scope Script -Name AideHostSession -Value $env:AIDE_HOST_SESSION -Option ReadOnly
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

# Machine tools are deliberately applied AFTER the Tools snapshot.
if ($env:AIDE_HOST_INTERACTIVE_PATH) {
    $env:PATH += [IO.Path]::PathSeparator + $env:AIDE_HOST_INTERACTIVE_PATH
}
Remove-Item Env:AIDE_HOST_INTERACTIVE_PATH -ErrorAction SilentlyContinue

function global:aide-dev {
    if ($args.Count -ne 0) {
        [Console]::Error.WriteLine('aide-desktop: NATIVE_DEV_ARGUMENTS: Use aide-dev without arguments. It enables Rust for this shell session only.')
        return
    }
    try {
        # Compile and invoke only after explicit opt-in. No inherited profile or PATH lookup.
        if (-not ('Aide.SessionRust' -as [type])) {
            Add-Type -ErrorAction Stop -TypeDefinition @'
using System;
using System.IO;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using Microsoft.Win32.SafeHandles;
namespace Aide {
    public static class SessionRust {
        [DllImport("shell32.dll", ExactSpelling=true)]
        static extern int SHGetKnownFolderPath(ref Guid id, uint flags, IntPtr token, out IntPtr path);
        [DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)]
        static extern SafeFileHandle CreateFileW(string path, uint access, uint share,
            IntPtr security, uint disposition, uint flags, IntPtr template);
        [DllImport("kernel32.dll", CharSet=CharSet.Unicode)]
        static extern uint GetDriveTypeW(string root);
        static readonly List<SafeFileHandle> held = new List<SafeFileHandle>();
        static string session;
        public static string Home { get; private set; }
        public static string Bin { get; private set; }
        static void Pin(string path, bool directory, List<SafeFileHandle> pins) {
            string root = Path.GetPathRoot(path);
            if (root == null || root.Length != 3 || root[1] != ':' || GetDriveTypeW(root) != 3)
                throw new IOException("Expected local fixed drive");
            string current = root;
            var parts = path.Substring(root.Length).Split('\\');
            for (int i = -1; i < parts.Length; i++) {
                if (i >= 0) {
                    string part = parts[i];
                    if (part.Length == 0 || part == "." || part == ".." || part.EndsWith(".") ||
                        part.EndsWith(" ") || part.IndexOf(':') >= 0 || part.IndexOfAny(Path.GetInvalidFileNameChars()) >= 0)
                        throw new IOException("Ambiguous path");
                    current = Path.Combine(current, part);
                }
                bool dir = i < parts.Length - 1 || directory;
                var handle = CreateFileW(current, dir ? 0x80u : 0x80000000u,
                    dir ? 3u : 1u, IntPtr.Zero, 3, 0x02200000, IntPtr.Zero);
                if (handle.IsInvalid) { handle.Dispose(); throw new IOException("Cannot pin path"); }
                pins.Add(handle);
                var attr = File.GetAttributes(current);
                if ((attr & FileAttributes.ReparsePoint) != 0 ||
                    ((attr & FileAttributes.Directory) != 0) != dir)
                    throw new IOException("Reparse point or wrong path type");
            }
        }
        public static void Enable(string scratch) {
            if (session != null) {
                if (!String.Equals(session, scratch, StringComparison.Ordinal)) throw new IOException("Session mismatch");
                return;
            }
            var pins = new List<SafeFileHandle>();
            try {
                // The host created this exact scratch directory and retains its parent pin.
                Pin(scratch, true, pins);
                Guid id = new Guid("5e6c858f-0e22-4760-9afe-ea3317b67173");
                IntPtr result;
                int status = SHGetKnownFolderPath(ref id, 0, IntPtr.Zero, out result);
                string profile;
                try {
                    if (status < 0 || result == IntPtr.Zero) throw new IOException("Known Folder unavailable");
                    profile = Marshal.PtrToStringUni(result);
                } finally { Marshal.FreeCoTaskMem(result); }
                string proxy = Path.Combine(profile, ".cargo", "bin", "rustup.exe");
                string home = Path.Combine(profile, ".rustup");
                Pin(proxy, false, pins);
                Pin(home, true, pins);
                string bin = Path.Combine(scratch, "rust-bin");
                // Never reuse an existing directory, executable, junction or symlink.
                if (Directory.Exists(bin) || File.Exists(bin)) throw new IOException("Proxy destination exists");
                Directory.CreateDirectory(bin);
                Pin(bin, true, pins);
                foreach (string name in new [] { "cargo.exe", "rustc.exe", "rustup.exe" }) {
                    string destination = Path.Combine(bin, name);
                    File.Copy(proxy, destination, false);
                    Pin(destination, false, pins);
                }
                held.AddRange(pins);
                pins.Clear();
                Home = home;
                Bin = bin;
                session = scratch;
            } finally { foreach (var pin in pins) pin.Dispose(); }
        }
    }
}
'@
        }
        [Aide.SessionRust]::Enable($script:AideHostSession)
    }
    catch {
        [Console]::Error.WriteLine('aide-desktop: NATIVE_DEV_UNAVAILABLE: Rust lookup or pinned session setup failed. Check rustup.exe in the OS profile .cargo/bin and .rustup. Tools remain isolated.')
        return
    }
    if ($env:PATH.Split([IO.Path]::PathSeparator) -notcontains [Aide.SessionRust]::Bin) {
        $env:PATH += [IO.Path]::PathSeparator + [Aide.SessionRust]::Bin
    }
    $env:RUSTUP_HOME = [Aide.SessionRust]::Home
    $env:RUSTUP_AUTO_INSTALL = '0'
    $env:RUSTUP_NO_UPDATE_CHECK = '1'
    # Never reuse user Cargo configuration, registry credentials or history.
    $env:CARGO_HOME = Join-Path $script:AideHostSession 'cargo'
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
