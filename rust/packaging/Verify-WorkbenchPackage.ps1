#Requires -Version 7.2
<#
.SYNOPSIS
Verifies a pinned Workbench MSIX without installing it.
.DESCRIPTION
For production supply independently approved package, identity, version, publisher,
leaf thumbprint and payload pins. A build receipt can describe the payload but does
not grant trust. DevelopmentReadback checks an unsigned development package's
structure and returns VerifiedPublisher=false.
#>
[CmdletBinding()]
param(
    [string]$Package,
    [string]$ExpectedSha256,
    [string]$ExpectedIdentity,
    [string]$ExpectedPublisher,
    [string]$ExpectedSignerThumbprint,
    [string]$ExpectedVersion,
    [object[]]$ExpectedPayload,
    [switch]$DevelopmentReadback
)

$ErrorActionPreference = 'Stop'
$ordinal = [StringComparison]::Ordinal
$elapsed = [Diagnostics.Stopwatch]::StartNew()
if (!$IsWindows) { throw 'WINDOWS_REQUIRED' }
if ([string]::IsNullOrWhiteSpace($Package) -or $ExpectedSha256 -notmatch '\A[0-9a-f]{64}\z' -or
    [string]::IsNullOrWhiteSpace($ExpectedIdentity) -or [string]::IsNullOrWhiteSpace($ExpectedPublisher) -or
    $ExpectedVersion -notmatch '\A(?:0|[1-9][0-9]{0,4})(?:\.(?:0|[1-9][0-9]{0,4})){3}\z' -or
    !$ExpectedPayload.Count -or (!$DevelopmentReadback -and $ExpectedSignerThumbprint -notmatch '\A[0-9a-f]{40}\z')) {
    throw 'TRUST_INPUT_REQUIRED: specify the package, SHA256, identity, publisher, version, payload and production signer'
}
if (($ExpectedVersion.Split('.') | Where-Object { [int]$_ -gt 65535 })) {
    throw 'TRUST_INPUT_REQUIRED: the four MSIX version fields must be within 0–65535'
}
if ($DevelopmentReadback) {
    if ($ExpectedSignerThumbprint -or ![string]::Equals($ExpectedIdentity, 'AI-DE.Workbench.Development', $ordinal) -or
        ![string]::Equals($ExpectedPublisher, 'CN=AI-DE Development', $ordinal)) { throw 'DEVELOPMENT_IDENTITY' }
} elseif (![string]::Equals($ExpectedIdentity, 'AI-DE.Workbench', $ordinal)) {
    throw 'PRODUCTION_IDENTITY'
}

$executables = @('aide-cli.exe','aide-daemon.exe','aide-desktop.exe','aide-mcp.exe','aide-ollama.exe','aide-recover.exe')
$payloadPaths = $executables + @('AppxManifest.xml','Assets/App.png','Assets/Store.png','Assets/Tile.png')
$requiredMetadata = @('AppxBlockMap.xml','[Content_Types].xml')
$optionalMetadata = @('AppxSignature.p7x','AppxMetadata/CodeIntegrity.cat')
$payloadNames = [Collections.Generic.HashSet[string]]::new([string[]]$payloadPaths, [StringComparer]::Ordinal)
$allowedMembers = [Collections.Generic.HashSet[string]]::new(
    [string[]]($payloadPaths + $requiredMetadata + $optionalMetadata), [StringComparer]::Ordinal)

function Read-EntryPointManifest($Entry) {
    $settings = [Xml.XmlReaderSettings]::new()
    $settings.DtdProcessing = [Xml.DtdProcessing]::Prohibit
    $settings.XmlResolver = $null
    $settings.MaxCharactersInDocument = 64KB
    $stream = $Entry.Open()
    try {
        $document = [xml]::new()
        $document.XmlResolver = $null
        $reader = [Xml.XmlReader]::Create($stream, $settings)
        try { $document.Load($reader) } finally { $reader.Dispose() }
        return $document
    } finally { $stream.Dispose() }
}

function Assert-EntryPoints([xml]$Manifest) {
    $ns = [Xml.XmlNamespaceManager]::new($Manifest.NameTable)
    $ns.AddNamespace('appx', 'http://schemas.microsoft.com/appx/manifest/foundation/windows10')
    $ns.AddNamespace('uap5', 'http://schemas.microsoft.com/appx/manifest/uap/windows10/5')
    $applications = $Manifest.SelectNodes('/appx:Package/appx:Applications/appx:Application', $ns)
    $declaredAliases = $Manifest.SelectNodes("//*[local-name()='ExecutionAlias']")
    $aliasExtensions = $Manifest.SelectNodes("//*[@Category='windows.appExecutionAlias']")
    if ($applications.Count -ne 2 -or $declaredAliases.Count -ne 2 -or $aliasExtensions.Count -ne 2 -or
        $Manifest.SelectNodes("//*[local-name()='AppExecutionAlias']").Count -ne 2) { throw 'PACKAGE_ALIASES' }
    $expected = [ordered]@{ Console='aide-cli.exe'; Workbench='aide-desktop.exe' }
    foreach ($id in $expected.Keys) {
        $app = $Manifest.SelectSingleNode("/appx:Package/appx:Applications/appx:Application[@Id='$id']", $ns)
        $extension = ${app}?.SelectSingleNode("appx:Extensions/uap5:Extension[@Category='windows.appExecutionAlias']", $ns)
        $alias = ${extension}?.SelectSingleNode('uap5:AppExecutionAlias/uap5:ExecutionAlias', $ns)
        if (!$alias -or ![string]::Equals($app.Executable, $expected[$id], $ordinal) -or
            ![string]::Equals($extension.Executable, $app.Executable, $ordinal) -or
            ![string]::Equals($app.EntryPoint, 'Windows.FullTrustApplication', $ordinal) -or
            ![string]::Equals($extension.EntryPoint, $app.EntryPoint, $ordinal) -or
            ![string]::Equals($alias.Alias, $expected[$id], $ordinal)) { throw 'PACKAGE_ALIASES' }
        $alias.Alias
    }
}

function Get-PackageSigner([IO.FileStream]$Stream) {
    if (!('Aide.Packaging.OfflineTrust' -as [type])) {
        # Request file trust with cache-only URL retrieval. Bind the publisher pin
        # to the leaf from this verification's state, while that state is alive.
        Add-Type -TypeDefinition @'
using System;
using System.IO;
using System.Runtime.InteropServices;
using System.Security.Cryptography.X509Certificates;

namespace Aide.Packaging
{
    public static class OfflineTrust
    {
        private const uint UiNone = 2;
        private const uint RevokeWholeChain = 1;
        private const uint ChoiceFile = 1;
        private const uint StateVerify = 1;
        private const uint StateClose = 2;
        private const uint RevocationCheckChainExcludeRoot = 0x80;
        private const uint CacheOnlyUrlRetrieval = 0x1000;

        [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
        private struct FileInfo
        {
            public uint Size;
            [MarshalAs(UnmanagedType.LPWStr)] public string Path;
            public IntPtr Handle;
            public IntPtr KnownSubject;
        }

        [StructLayout(LayoutKind.Sequential)]
        private struct TrustData
        {
            public uint Size;
            public IntPtr PolicyCallbackData;
            public IntPtr SipClientData;
            public uint UiChoice;
            public uint RevocationChecks;
            public uint UnionChoice;
            public IntPtr File;
            public uint StateAction;
            public IntPtr StateData;
            public IntPtr UrlReference;
            public uint ProviderFlags;
            public uint UiContext;
            public IntPtr SignatureSettings;
        }

        // The first two fields of CRYPT_PROVIDER_CERT are sufficient to read pCert.
        [StructLayout(LayoutKind.Sequential)]
        private struct ProviderCertificate
        {
            public uint Size;
            public IntPtr Certificate;
        }

        [DllImport("wintrust.dll", ExactSpelling = true)]
        private static extern int WinVerifyTrust(IntPtr window, ref Guid action, ref TrustData data);

        [DllImport("wintrust.dll", ExactSpelling = true)]
        private static extern IntPtr WTHelperProvDataFromStateData(IntPtr state);

        [DllImport("wintrust.dll", ExactSpelling = true)]
        private static extern IntPtr WTHelperGetProvSignerFromChain(
            IntPtr provider, uint signerIndex, [MarshalAs(UnmanagedType.Bool)] bool counterSigner, uint counterSignerIndex);

        [DllImport("wintrust.dll", ExactSpelling = true)]
        private static extern IntPtr WTHelperGetProvCertFromChain(IntPtr signer, uint certificateIndex);

        public static X509Certificate2 Verify(FileStream stream)
        {
            // WINTRUST_ACTION_GENERIC_VERIFY_V2, the Authenticode file policy.
            var action = new Guid("00AAC56B-CD44-11D0-8CC2-00C04FC295EE");
            var file = new FileInfo {
                Size = (uint)Marshal.SizeOf<FileInfo>(),
                Path = stream.Name,
                Handle = stream.SafeFileHandle.DangerousGetHandle()
            };
            var data = new TrustData {
                Size = (uint)Marshal.SizeOf<TrustData>(),
                UiChoice = UiNone,
                RevocationChecks = RevokeWholeChain,
                UnionChoice = ChoiceFile,
                StateAction = StateVerify,
                ProviderFlags = RevocationCheckChainExcludeRoot | CacheOnlyUrlRetrieval
            };
            data.File = Marshal.AllocHGlobal(Marshal.SizeOf<FileInfo>());
            try
            {
                Marshal.StructureToPtr(file, data.File, false);
                try
                {
                    int status = WinVerifyTrust(new IntPtr(-1), ref action, ref data);
                    if (status != 0)
                        throw new InvalidOperationException($"NATIVE_SIGNATURE_CHECK: 0x{status:X8}");
                    var provider = WTHelperProvDataFromStateData(data.StateData);
                    var signer = provider == IntPtr.Zero ? IntPtr.Zero :
                        WTHelperGetProvSignerFromChain(provider, 0, false, 0);
                    var cert = signer == IntPtr.Zero ? IntPtr.Zero : WTHelperGetProvCertFromChain(signer, 0);
                    if (cert == IntPtr.Zero)
                        throw new InvalidOperationException("NATIVE_SIGNATURE_CHECK: no verified leaf");
                    var leaf = Marshal.PtrToStructure<ProviderCertificate>(cert).Certificate;
                    if (leaf == IntPtr.Zero)
                        throw new InvalidOperationException("NATIVE_SIGNATURE_CHECK: empty verified leaf");
                    return new X509Certificate2(leaf);
                }
                finally
                {
                    data.StateAction = StateClose;
                    WinVerifyTrust(new IntPtr(-1), ref action, ref data);
                    Marshal.DestroyStructure<FileInfo>(data.File);
                }
            }
            finally { Marshal.FreeHGlobal(data.File); }
        }
    }
}
'@
    }
    try { [Aide.Packaging.OfflineTrust]::Verify($Stream) } catch {
        if ($_.Exception.InnerException -is [InvalidOperationException]) { throw $_.Exception.InnerException }
        throw
    }
}

$declared = @{}
foreach ($row in $ExpectedPayload) {
    # Accept path separators from the existing Windows build receipt.
    $name = ([string]$row.Path).Replace('\','/')
    $length = 0L
    if (!$payloadNames.Contains($name) -or $declared.ContainsKey($name) -or
        $row.SHA256 -notmatch '\A[0-9a-f]{64}\z' -or
        ![long]::TryParse([string]$row.Bytes, [ref]$length) -or $length -le 0) {
        throw "PAYLOAD_DECLARATION: $name"
    }
    $declared[$name] = [pscustomobject]@{ Path=$name; SHA256=$row.SHA256.ToUpperInvariant(); Bytes=$length }
}
if ($declared.Count -ne $payloadPaths.Count) { throw 'PAYLOAD_DECLARATION: incomplete inventory' }
$item = Get-Item -LiteralPath $Package -Force
if ($item -isnot [IO.FileInfo] -or $item.Extension -ine '.msix') { throw 'MSIX_REQUIRED' }

$scratch = (New-Item -ItemType Directory -Path (Join-Path ([IO.Path]::GetTempPath()) "aide-package-verify-$([guid]::NewGuid())"))
try {
    $copy = Join-Path $scratch.FullName 'candidate.msix'
    $source = [IO.File]::OpenRead($item.FullName)
    try {
        if ((Get-FileHash -InputStream $source).Hash -ine $ExpectedSha256) { throw 'PACKAGE_HASH' }
        $source.Position = 0
        $destination = [IO.File]::Open($copy, [IO.FileMode]::CreateNew)
        try { $source.CopyTo($destination) } finally { $destination.Dispose() }
    } finally { $source.Dispose() }

    # Deny writes/deletes while both the ZIP reader and native checks use this snapshot.
    $candidate = [IO.File]::OpenRead($copy)
    try {
        $digest = (Get-FileHash -InputStream $candidate).Hash
        if ($digest -ine $ExpectedSha256) { throw 'PACKAGE_HASH: snapshot' }
        $candidate.Position = 0
        $zip = [IO.Compression.ZipArchive]::new($candidate, [IO.Compression.ZipArchiveMode]::Read, $true)
        try {
            $members = [Collections.Generic.Dictionary[string,IO.Compression.ZipArchiveEntry]]::new([StringComparer]::OrdinalIgnoreCase)
            foreach ($entry in $zip.Entries) {
                $name = $entry.FullName.Replace('\','/')
                $segments = $name.Split('/')
                if ($segments -contains '..' -or $segments -contains '.' -or $segments -contains '' -or
                    $name -match '[:]|[^\x20-\x7e]|[ .](?:/|$)' -or
                    ($entry.ExternalAttributes -band 0x0400) -or
                    (($entry.ExternalAttributes -shr 16) -band 0xF000) -eq 0xA000) {
                    throw 'UNSAFE_MEMBER'
                }
                if ($members.ContainsKey($name)) { throw "REPEATED_MEMBER: $name" }
                $members[$name] = $entry
            }
            foreach ($name in $members.Keys) {
                if (!$allowedMembers.Contains($name) -or
                    ![string]::Equals($name, $members[$name].FullName, $ordinal)) { throw "PACKAGE_LAYOUT: $name" }
            }
            foreach ($name in ($payloadPaths + $requiredMetadata)) {
                if (!$members.ContainsKey($name)) { throw "PACKAGE_LAYOUT: missing $name" }
            }
            $inventory = @(foreach ($name in $payloadPaths) {
                $pin = $declared[$name]
                if ($members[$name].Length -ne $pin.Bytes) { throw "PAYLOAD_BYTES: $name" }
                $stream = $members[$name].Open()
                try {
                    if ((Get-FileHash -InputStream $stream).Hash -cne $pin.SHA256) { throw "PAYLOAD_HASH: $name" }
                } finally { $stream.Dispose() }
                $pin
            })
            $manifest = Read-EntryPointManifest $members['AppxManifest.xml']
            $aliases = @(Assert-EntryPoints $manifest)
        } finally { $zip.Dispose() }

        $signerThumbprint = $null
        if ($DevelopmentReadback) {
            if ($members.ContainsKey('AppxSignature.p7x')) { throw 'DEVELOPMENT_UNSIGNED_REQUIRED' }
        } else {
            $candidate.Position = 0
            $signer = Get-PackageSigner $candidate
            try {
                if (!$members.ContainsKey('AppxSignature.p7x') -or
                    $signer.Thumbprint -ine $ExpectedSignerThumbprint -or
                    ![string]::Equals($signer.Subject, $ExpectedPublisher, $ordinal)) { throw 'SIGNER_PIN: embedded signature, thumbprint or publisher' }
                $signerThumbprint = $signer.Thumbprint
            } finally { $signer.Dispose() }
        }

        $identity = $manifest.Package.Identity
        if (@($identity).Count -ne 1 -or ![string]::Equals($identity.Name, $ExpectedIdentity, $ordinal) -or
            ![string]::Equals($identity.Publisher, $ExpectedPublisher, $ordinal) -or
            ![string]::Equals($identity.Version, $ExpectedVersion, $ordinal) -or
            ![string]::Equals($identity.ProcessorArchitecture, 'x64', $ordinal) -or $identity.GetAttribute('ResourceId')) { throw 'PACKAGE_IDENTITY' }

        $kit = Get-ChildItem -Path "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\makeappx.exe" |
            Sort-Object { [version]$_.Directory.Parent.Name } -Descending | Select-Object -First 1
        if (!$kit) { throw 'NATIVE_PACKAGE_CHECK: Windows SDK MakeAppx is required' }
        $unpacked = Join-Path $scratch.FullName 'checked'
        $log = Join-Path $scratch.FullName 'unpack.log'
        & $kit.FullName unpack /p $copy /d $unpacked /no *> $log
        if ($LASTEXITCODE -ne 0) { throw "NATIVE_PACKAGE_CHECK: MakeAppx exited $LASTEXITCODE" }
        foreach ($file in Get-ChildItem -LiteralPath $unpacked -File -Recurse -Force) {
            $name = [IO.Path]::GetRelativePath($unpacked, $file.FullName).Replace('\','/')
            if (!$allowedMembers.Contains($name) -or
                !$members.ContainsKey($name) -or ($file.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
                throw 'NATIVE_PACKAGE_CHECK: unexpected readback member'
            }
        }
        foreach ($pin in $inventory) {
            $file = Get-Item -LiteralPath (Join-Path $unpacked $pin.Path)
            if ($file.Length -ne $pin.Bytes -or (Get-FileHash -LiteralPath $file.FullName).Hash -cne $pin.SHA256) {
                throw "NATIVE_PACKAGE_CHECK: different readback for $($pin.Path)"
            }
        }

        [pscustomobject]@{
            Mode = if ($DevelopmentReadback) { 'DevelopmentReadback' } else { 'ProductionVerification' }
            Package = $item.FullName
            SHA256 = $digest
            Bytes = $candidate.Length
            Identity = $identity.Name
            Publisher = $identity.Publisher
            Version = $identity.Version
            Architecture = $identity.ProcessorArchitecture
            VerifiedPublisher = !$DevelopmentReadback
            SignerThumbprint = $signerThumbprint
            NativePackageCheck = 'MakeAppx unpack'
            NativeSignatureCheck = if (!$DevelopmentReadback) { 'WinVerifyTrust (cache only)' }
            VerificationMilliseconds = $elapsed.ElapsedMilliseconds
            Executables = $executables
            Aliases = $aliases
            Payload = $inventory
        }
    } finally { $candidate.Dispose() }
} finally {
    # The generated directory is the only recursive cleanup target.
    $tempRoot = [IO.Path]::TrimEndingDirectorySeparator([IO.Path]::GetFullPath([IO.Path]::GetTempPath()))
    if ($scratch.Parent.FullName -ieq $tempRoot -and $scratch.Name.StartsWith('aide-package-verify-') -and
        !($scratch.Attributes -band [IO.FileAttributes]::ReparsePoint)) { $scratch.Delete($true) }
}
