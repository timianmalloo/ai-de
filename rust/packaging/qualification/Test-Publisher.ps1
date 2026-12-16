#Requires -Version 7.2
[CmdletBinding()]
param([Parameter(Mandatory)][string]$DevelopmentReceipt)

$ErrorActionPreference = 'Stop'
$verify = Join-Path $PSScriptRoot '../Verify-WorkbenchPackage.ps1'
$receipt = Get-Content -LiteralPath $DevelopmentReceipt -Raw | ConvertFrom-Json
$development = @{
    Package = $receipt.Package
    ExpectedSha256 = $receipt.SHA256
    ExpectedPayload = $receipt.Payload
    ExpectedIdentity = 'AI-DE.Workbench.Development'
    ExpectedPublisher = 'CN=AI-DE Development'
    ExpectedVersion = '0.1.0.0'
    DevelopmentReadback = $true
}
$production = $development.Clone()
$production.Remove('DevelopmentReadback')
$production.ExpectedIdentity = 'AI-DE.Workbench'
$production.ExpectedPublisher = 'CN=Offline Qualification Fixture'
$production.ExpectedSignerThumbprint = 'A' * 40

function Assert-Refusal([string]$Case, [string]$Code, [hashtable]$Inputs) {
    $result = [Collections.Generic.List[object]]::new()
    try {
        & $verify @Inputs | ForEach-Object { $result.Add($_) }
    } catch {
        if ($result.Count -or $_.Exception.Message -cnotmatch "^$Code(?:\b|:)") { throw }
        Write-Host "PASS $Case [$($_.Exception.Message)]"
        return
    }
    throw "Expected refusal for $Case ($Code), received $($result.Count) result(s)"
}

function New-ZipCase([string]$CaseName, [scriptblock]$Change) {
    $copy = Join-Path $scratch.FullName "$CaseName.msix"
    Copy-Item -LiteralPath $receipt.Package -Destination $copy
    $archive = [IO.Compression.ZipFile]::Open($copy, [IO.Compression.ZipArchiveMode]::Update)
    try { & $Change $archive } finally { $archive.Dispose() }
    $inputs = $development.Clone()
    $inputs.Package = $copy
    $inputs.ExpectedSha256 = (Get-FileHash -LiteralPath $copy).Hash
    return $inputs
}

function Set-ZipText($Archive, [string]$Path, [scriptblock]$Change) {
    $entry = $Archive.GetEntry($Path)
    $reader = [IO.StreamReader]::new($entry.Open())
    try { $content = $reader.ReadToEnd() } finally { $reader.Dispose() }
    $entry.Delete()
    $writer = [IO.StreamWriter]::new($Archive.CreateEntry($Path).Open())
    try { $writer.Write((& $Change $content)) } finally { $writer.Dispose() }
}

$missing = $production.Clone()
foreach ($field in 'Package','ExpectedSha256','ExpectedSignerThumbprint','ExpectedPublisher','ExpectedIdentity','ExpectedVersion','ExpectedPayload') {
    $missing.Remove($field)
    Assert-Refusal "missing $field" 'TRUST_INPUT_REQUIRED' $missing
    $missing[$field] = $production[$field]
}
$mismatch = $development.Clone()
$mismatch.ExpectedSha256 = '0' * 64
Assert-Refusal 'digest mismatch' 'PACKAGE_HASH' $mismatch
Assert-Refusal 'unsigned development candidate with production trust inputs' 'NATIVE_SIGNATURE_CHECK' $production

$incomplete = $development.Clone()
$incomplete.ExpectedPayload = @($receipt.Payload | Where-Object Path -ne 'aide-daemon.exe')
Assert-Refusal 'incomplete declared inventory' 'PAYLOAD_DECLARATION' $incomplete
$badPayloadPin = $development.Clone()
$badPayloadPin.ExpectedPayload = @(foreach ($row in $receipt.Payload) {
    if ($row.Path -ceq 'aide-cli.exe') {
        [pscustomobject]@{ Path = $row.Path; SHA256 = '0' * 64; Bytes = $row.Bytes }
    } else { $row }
})
Assert-Refusal 'wrong declared executable hash' 'PAYLOAD_HASH' $badPayloadPin
$wrongVersion = $development.Clone()
$wrongVersion.ExpectedVersion = '0.1.0.1'
Assert-Refusal 'version mismatch' 'PACKAGE_IDENTITY' $wrongVersion

$scratch = (New-Item -ItemType Directory -Path (Join-Path ([IO.Path]::GetTempPath()) "aide-publisher-tests-$([guid]::NewGuid())"))
try {
    foreach ($name in '../aide-cli.exe','Assets\..\aide-cli.exe','C:/foreign.exe','aide-cli.exe:stream') {
        $unsafe = New-ZipCase "unsafe-$([guid]::NewGuid())" { param($zip) $null = $zip.CreateEntry($name) }
        Assert-Refusal "unsafe archive member $name" 'UNSAFE_MEMBER' $unsafe
    }
    foreach ($name in 'aide-cli.exe','AIDE-CLI.EXE','Assets\App.png') {
        $duplicate = New-ZipCase "duplicate-$([guid]::NewGuid())" { param($zip) $null = $zip.CreateEntry($name) }
        Assert-Refusal "duplicate archive member $name" 'REPEATED_MEMBER' $duplicate
    }

    $lookalike = New-ZipCase 'noncanonical-name' {
        param($zip)
        $null = $zip.CreateEntry("AppxSignature.p7$([char]0x00AD)x")
    }
    Assert-Refusal 'noncanonical archive name' 'UNSAFE_MEMBER' $lookalike
    $extra = New-ZipCase 'extra-binary' { param($zip) $null = $zip.CreateEntry('extra.exe') }
    Assert-Refusal 'undeclared executable' 'PACKAGE_LAYOUT' $extra
    $missingBinary = New-ZipCase 'missing-binary' { param($zip) $zip.GetEntry('aide-daemon.exe').Delete() }
    Assert-Refusal 'missing daemon payload' 'PACKAGE_LAYOUT' $missingBinary
    $fakeSignature = New-ZipCase 'fake-signature' {
        param($zip)
        $stream = $zip.CreateEntry('AppxSignature.p7x').Open()
        try { $stream.Write([byte[]](1,2,3,4)) } finally { $stream.Dispose() }
    }
    $fakeSignature.Remove('DevelopmentReadback')
    $fakeSignature.ExpectedIdentity = $production.ExpectedIdentity
    $fakeSignature.ExpectedPublisher = $production.ExpectedPublisher
    $fakeSignature.ExpectedSignerThumbprint = $production.ExpectedSignerThumbprint
    Assert-Refusal 'unverified signature member' 'NATIVE_SIGNATURE_CHECK' $fakeSignature

    $badMap = New-ZipCase 'invalid-block-map' {
        param($zip)
        Set-ZipText $zip 'AppxBlockMap.xml' { '<broken />' }
    }
    Assert-Refusal 'invalid native package metadata' 'NATIVE_PACKAGE_CHECK' $badMap

    $badAlias = New-ZipCase 'wrong-alias' {
        param($zip)
        Set-ZipText $zip 'AppxManifest.xml' {
            param($xml)
            $xml.Replace('Alias="aide-cli.exe"', 'Alias="aide-mcp.exe"')
        }
    }
    $changed = Get-Item -LiteralPath $badAlias.Package
    $zip = [IO.Compression.ZipFile]::OpenRead($changed.FullName)
    try {
        $manifest = $zip.GetEntry('AppxManifest.xml')
        $stream = $manifest.Open()
        try { $manifestDigest = (Get-FileHash -InputStream $stream).Hash } finally { $stream.Dispose() }
        $badAlias.ExpectedPayload = @(foreach ($row in $receipt.Payload) {
            if ($row.Path -ceq 'AppxManifest.xml') {
                [pscustomobject]@{ Path = $row.Path; SHA256 = $manifestDigest; Bytes = $manifest.Length }
            } else { $row }
        })
    } finally { $zip.Dispose() }
    Assert-Refusal 'alias mapped outside its approved application' 'PACKAGE_ALIASES' $badAlias
} finally {
    # Only the newly created fixture directory and its own files are removed.
    foreach ($file in $scratch.EnumerateFiles()) { $file.Delete() }
    $scratch.Delete()
}

$result = & $verify @development
$expectedExecutables = 'aide-cli.exe','aide-daemon.exe','aide-desktop.exe','aide-mcp.exe','aide-ollama.exe','aide-recover.exe'
if ($result.VerifiedPublisher -ne $false -or $result.Mode -cne 'DevelopmentReadback' -or
    $result.SHA256 -cne $receipt.SHA256 -or $result.Payload.Count -ne 10 -or
    ($result.Executables -join ',') -cne ($expectedExecutables -join ',') -or
    $result.NativePackageCheck -cne 'MakeAppx unpack' -or $result.Identity -cne $development.ExpectedIdentity -or
    $result.Publisher -cne $development.ExpectedPublisher -or $result.Version -cne $development.ExpectedVersion -or
    $result.Bytes -ne $receipt.Bytes -or ($result.Aliases -join ',') -cne 'aide-cli.exe,aide-desktop.exe') {
    throw 'Structural receipt did not report the expected unsigned candidate'
}
Write-Host 'PASS actual unsigned release build structural readback'
$result
