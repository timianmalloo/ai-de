# Local Windows development rehearsal. No installation, signing or publishing.
# Run with pwsh -File rust/packaging/validate-cli.ps1
#Requires -Version 7.2
[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'
$rust = Split-Path $PSScriptRoot -Parent
$manifest = Join-Path $rust Cargo.toml
$stage = New-Item -ItemType Directory -Path (Join-Path ([IO.Path]::GetTempPath()) "aide-validation-$([guid]::NewGuid())")
$target = Join-Path $rust target
cargo build --locked --release --manifest-path $manifest --target-dir $target --bin aide-cli
if ($LASTEXITCODE) { throw 'CLI build failed' }
$exe = Join-Path $target 'release/aide-cli.exe'
$expected = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash
$archive = Join-Path $stage aide-cli-windows-dev.zip
Compress-Archive -LiteralPath $exe -DestinationPath $archive

function Test-ExtractedPayload([string] $Directory) {
    $files = @(Get-ChildItem -LiteralPath $Directory -Force)
    return ($files.Count -eq 1 -and $files[0].Name -ceq 'aide-cli.exe' -and
        !$files[0].PSIsContainer -and
        (Get-FileHash -LiteralPath $files[0].FullName -Algorithm SHA256).Hash -ceq $expected)
}

foreach ($pass in 'initial','recovered') {
    $copy = Join-Path $stage $pass
    Expand-Archive -LiteralPath $archive -DestinationPath $copy
    if (!(Test-ExtractedPayload $copy)) { throw "Payload mismatch on $pass" }
    $binary = Join-Path $copy aide-cli.exe
    $help = & $binary --help
    if ($LASTEXITCODE -or !($help -match '--workbench')) { throw "Help failed on $pass" }
    if ($pass -eq 'initial') {
        # Corrupt only the private copy. Never execute it again.
        [IO.File]::AppendAllText($binary, 'changed')
        if (Test-ExtractedPayload $copy) { throw 'Accepted a changed executable' }
    }
}
[pscustomobject]@{
    Archive = $archive
    ArchiveSHA256 = (Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash
    ExecutableSHA256 = $expected
    Result = 'Development ZIP round trip, corruption rejection and clean extraction passed'
}
