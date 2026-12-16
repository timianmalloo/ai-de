#Requires -Version 7.2
# The development ZIP and MSIX must consume the same Cargo invocation contract.
[CmdletBinding()]
param()
$ErrorActionPreference = 'Stop'
$rust = Split-Path $PSScriptRoot -Parent
$names = @('aide-desktop','aide-cli','aide-mcp','aide-recover','aide-ollama','aide-daemon')
$binArgs = foreach ($name in $names) { '--bin'; $name }
$platform = 'x86_64-pc-windows-msvc'
$target = Join-Path $rust 'target'
$manifest = Join-Path $rust 'crates/aide-desktop/Cargo.toml'
$log = & cargo build --manifest-path "$rust/Cargo.toml" --target-dir $target --target $platform --locked --offline --release --message-format=json-render-diagnostics @binArgs
if ($LASTEXITCODE) { throw 'The candidate must contain all workbench entry points' }
$events = @($log | ConvertFrom-Json)
if ($events[-1].reason -cne 'build-finished' -or $events[-1].success -isnot [bool] -or !$events[-1].success) {
    throw 'Missing successful Cargo completion record'
}
$artifacts = @($events | Where-Object {
    $_.reason -ceq 'compiler-artifact' -and 'bin' -cin $_.target.kind -and $_.executable -and
    [IO.Path]::GetFullPath($_.manifest_path) -eq $manifest
})
foreach ($name in $names) {
    $matchesForName = @($artifacts | Where-Object { $_.target.name -ceq $name })
    $path = Join-Path $target "$platform/release/$name.exe"
    if ($matchesForName.Count -ne 1 -or [IO.Path]::GetFullPath($matchesForName[0].executable) -ne $path) {
        throw "Missing or unexpected Cargo artifact for $name"
    }
    $file = Get-Item -LiteralPath $path
    if ($file.PSIsContainer -or $file.Length -eq 0 -or $file.Attributes.HasFlag([IO.FileAttributes]::ReparsePoint)) {
        throw "Invalid release executable $name"
    }
    $file
}
