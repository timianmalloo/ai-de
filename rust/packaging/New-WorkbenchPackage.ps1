#Requires -Version 7.2
# Creates a private staging directory and never installs or publishes a package.
[CmdletBinding(DefaultParameterSetName='Development')]
param(
    [Parameter(Mandatory, ParameterSetName='Development')][switch]$Development,
    [Parameter(Mandatory, ParameterSetName='Signed')][ValidatePattern('^[0-9A-Fa-f]{40}$')][string]$SigningThumbprint,
    [Parameter(Mandatory, ParameterSetName='Signed')][version]$Version
)
$ErrorActionPreference = 'Stop'
if (!$IsWindows -or $env:PROCESSOR_ARCHITECTURE -ne 'AMD64') { throw 'An x64 Windows host is required' }
$kit = Get-ChildItem -Path "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\makeappx.exe" |
    Sort-Object { [version]$_.Directory.Parent.Name } -Descending | Select-Object -First 1
if (!$kit) { throw 'Install the Windows SDK with MakeAppx' }
$signed = $PSCmdlet.ParameterSetName -eq 'Signed'
if (!$signed -and !$Development) { throw 'Choose an explicit package mode' }
if ($signed) {
    if ($Version.Revision -lt 0) { throw 'Supply a four-part package version' }
    $certificate = Get-ChildItem Cert:\CurrentUser\My -CodeSigningCert |
        Where-Object { $_.Thumbprint -eq $SigningThumbprint -and $_.HasPrivateKey }
    if (!$certificate -or $certificate.NotAfter -le (Get-Date) -or $certificate.NotBefore -gt (Get-Date)) {
        throw 'No valid current-user code-signing certificate with that thumbprint'
    }
}
$rust = Split-Path $PSScriptRoot -Parent
$target = Join-Path $rust target
$binaries = @('aide-desktop','aide-cli','aide-mcp','aide-recover','aide-ollama','aide-daemon')
$binArgs = foreach ($binary in $binaries) { '--bin'; $binary }
cargo build --manifest-path "$rust/Cargo.toml" --target-dir $target --locked --offline --release @binArgs
if ($LASTEXITCODE) { throw 'The candidate must contain all workbench entry points' }
$root = New-Item -ItemType Directory -Path "$target/package-$([guid]::NewGuid())"
$payload = New-Item -ItemType Directory -Path "$root/payload"
$assets = New-Item -ItemType Directory -Path "$payload/Assets"
[xml]$manifest = Get-Content -LiteralPath "$PSScriptRoot/AppxManifest.xml" -Raw
if ($signed) {
    $manifest.Package.Identity.Name = 'AI-DE.Workbench'
    $manifest.Package.Identity.Publisher = $certificate.Subject
    $manifest.Package.Identity.Version = $Version.ToString()
}
$manifest.Save("$payload/AppxManifest.xml")
foreach ($name in $binaries) {
    Copy-Item -LiteralPath "$target/release/$name.exe" -Destination $payload
}
# Draw the terminal prompt mark at the three sizes required by the package.
Add-Type -AssemblyName System.Drawing
foreach ($item in @{ App=44; Store=50; Tile=150 }.GetEnumerator()) {
    $size = $item.Value
    $bitmap = [Drawing.Bitmap]::new($size,$size)
    $canvas = [Drawing.Graphics]::FromImage($bitmap)
    $pen = [Drawing.Pen]::new([Drawing.Color]::FromArgb(116,226,199),[single]($size * 0.08))
    try {
        $canvas.SmoothingMode = [Drawing.Drawing2D.SmoothingMode]::AntiAlias
        $canvas.Clear([Drawing.Color]::FromArgb(18,21,26))
        $canvas.DrawLine($pen,0.20*$size,0.29*$size,0.42*$size,0.50*$size)
        $canvas.DrawLine($pen,0.42*$size,0.50*$size,0.20*$size,0.71*$size)
        $canvas.DrawLine($pen,0.49*$size,0.71*$size,0.81*$size,0.71*$size)
        $bitmap.Save("$assets/$($item.Key).png",[Drawing.Imaging.ImageFormat]::Png)
    } finally { $pen.Dispose(); $canvas.Dispose(); $bitmap.Dispose() }
}
$inventory = @(foreach ($file in Get-ChildItem -LiteralPath $payload -File -Recurse) {
    [pscustomobject]@{
        Path = [IO.Path]::GetRelativePath($payload.FullName, $file.FullName)
        SHA256 = (Get-FileHash -LiteralPath $file.FullName).Hash
        Bytes = $file.Length
    }
})
$package = Join-Path $root "$($manifest.Package.Identity.Name).msix"
& $kit.FullName pack /d $payload.FullName /p $package /h SHA256 /no /l *> "$root/pack.log"
if ($LASTEXITCODE) { Get-Content "$root/pack.log" -Tail 16; throw 'MakeAppx refused the candidate' }
if ($signed) {
    $sign = Join-Path $kit.DirectoryName signtool.exe
    & $sign sign /fd SHA256 /sha1 $SigningThumbprint $package
    if ($LASTEXITCODE) { throw 'Signing failed' }
    & $sign verify /pa $package
    if ($LASTEXITCODE) { throw 'Publisher verification failed' }
    & $kit.FullName unpack /p $package /d "$root/checked" /no *> "$root/unpack.log"
    if ($LASTEXITCODE) { throw 'Package readback failed' }
    foreach ($file in $inventory) {
        if ((Get-FileHash -LiteralPath "$root/checked/$($file.Path)").Hash -cne $file.SHA256) {
            throw "Changed payload $($file.Path)"
        }
    }
}
$receipt = [pscustomobject]@{
    Mode = if ($signed) { 'SignedBuild' } else { 'DevelopmentReadback' }
    Package = $package
    SHA256 = (Get-FileHash -LiteralPath $package).Hash
    Bytes = (Get-Item -LiteralPath $package).Length
    Identity = $manifest.Package.Identity.Name
    Publisher = $manifest.Package.Identity.Publisher
    Version = $manifest.Package.Identity.Version
    Architecture = $manifest.Package.Identity.ProcessorArchitecture
    SigningCheckPassed = $signed
    VerifiedPublisher = $false
    Payload = $inventory
}
if (!$signed) {
    $pins = @{
        Package = $receipt.Package
        ExpectedSha256 = $receipt.SHA256
        ExpectedIdentity = $receipt.Identity
        ExpectedPublisher = $receipt.Publisher
        ExpectedVersion = $receipt.Version
        ExpectedPayload = $receipt.Payload
        DevelopmentReadback = $true
    }
    $readback = & (Join-Path $PSScriptRoot 'Verify-WorkbenchPackage.ps1') @pins
    $receipt | Add-Member -NotePropertyMembers @{
        NativePackageCheck = $readback.NativePackageCheck
        Executables = $readback.Executables
        Aliases = $readback.Aliases
    }
}
# Only the standalone verifier can return an independently pinned publisher result.
$receipt | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath "$root/receipt.json"
$receipt
