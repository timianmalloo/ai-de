#Requires -Version 7.2
# Verify real x64 build selection even if Cargo's default target has stale binaries.
[CmdletBinding()]
param()
$ErrorActionPreference = 'Stop'
$packaging = Split-Path $PSScriptRoot -Parent
$rust = Split-Path $packaging -Parent
$old = $env:CARGO_BUILD_TARGET
try {
    $env:CARGO_BUILD_TARGET = 'i686-pc-windows-msvc'
    $portable = & "$packaging/validate-cli.ps1"
    $package = & "$packaging/New-WorkbenchPackage.ps1" -Development
} finally {
    $env:CARGO_BUILD_TARGET = $old
}
if ($portable.Payload.Count -ne 9 -or $package.Executables.Count -ne 6 -or
    $package.VerifiedPublisher -or $portable.VerifiedPublisher) {
    throw 'Expected the complete unsigned development build'
}
foreach ($name in 'aide-cli','aide-desktop','aide-mcp','aide-daemon','aide-recover','aide-ollama') {
    $file = "$name.exe"
    $image = Join-Path $rust "target/x86_64-pc-windows-msvc/release/$file"
    $sha = (Get-FileHash -LiteralPath $image -Algorithm SHA256).Hash
    $payload = @($package.Payload | Where-Object Path -ceq $file)
    if ($payload.Count -ne 1 -or $payload[0].SHA256 -cne $sha -or $portable.Payload[$file] -cne $sha) {
        throw "Wrong build selected for $file"
    }
}
[pscustomobject]@{
    Platform = 'x86_64-pc-windows-msvc'
    Archive = $portable.Archive
    ArchiveSHA256 = $portable.ArchiveSHA256
    Package = $package.Package
    PackageSHA256 = $package.SHA256
    VerifiedExecutables = $package.Executables
    Exercise = $portable.Exercise
    VerifiedPublisher = $false
}
