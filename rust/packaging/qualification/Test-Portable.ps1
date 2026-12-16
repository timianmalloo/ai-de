#Requires -Version 7.2
param([Parameter(Mandatory)][string]$First, [Parameter(Mandatory)][string]$Second)
$ErrorActionPreference = 'Stop'
$installer = Join-Path $PSScriptRoot '../Install-WorkbenchDevelopment.ps1'
$root = Join-Path ([IO.Path]::GetTempPath()) "aide-portable-$([guid]::NewGuid())"
$one = (Get-FileHash -LiteralPath $First).Hash
$two = (Get-FileHash -LiteralPath $Second).Hash
if ($one -eq $two) { throw 'Two distinct package identities are required' }
function Assert-InstallRefusal([scriptblock]$Command, [string]$Code) {
    try { & $Command } catch {
        if ($_.Exception.Message -like "*$Code*") { return }
        throw
    }
    throw "Expected refusal $Code"
}
$occupied = New-Item -ItemType Directory -Path "$root-unrelated"
Set-Content "$occupied/current" ('A' * 64) -NoNewline
Assert-InstallRefusal { & $installer Install $occupied.FullName $one -Package $First } 'ROOT_NOT_EMPTY'
if ((Get-Content "$occupied/current" -Raw) -cne ('A' * 64)) { throw 'Existing pointer changed' }
Assert-InstallRefusal { & $installer Install $root $one -Package $Second } 'PACKAGE_HASH'
if (Test-Path -LiteralPath "$root/current") { throw 'Rejected package activated' }
$installed = & $installer Install $root $one -Package $First
if (!(Test-Path -LiteralPath $installed.Executable)) { throw 'Missing launcher' }
$updated = & $installer Install $root $two -Package $Second
if ((Get-Content -LiteralPath "$root/current" -Raw) -cne $two) { throw 'Upgrade missing' }
Assert-InstallRefusal { & $installer Remove $root $two } 'ACTIVE_VERSION'
$prior = & $installer Activate $root $one
if ($prior.Executable -cne $installed.Executable) { throw 'Rollback failed' }
$stale = Join-Path (Split-Path $updated.Executable -Parent) 'aide-cli.exe'

$locked = [IO.File]::Open($stale,[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::Read)
try {
    $blocked = $false
    try { & $installer Remove $root $two } catch { $blocked = $true }
    if (!$blocked) { throw "Removed locked candidate" }
} finally { $locked.Dispose() }
$recheck = & $installer Verify $root $two
if ($recheck.Active -or $recheck.SHA256 -cne $two) { throw "Interrupted removal changed candidate" }

[IO.File]::AppendAllText($stale,'changed')
Assert-InstallRefusal { & $installer Activate $root $two } 'PAYLOAD_CHANGED'
if ((Get-Content -LiteralPath "$root/current" -Raw) -cne $one) { throw 'Corrupt version activated' }
if (!(Test-Path -LiteralPath $stale)) { throw 'Modified user bytes removed' }
Assert-InstallRefusal { & $installer Remove $root $two } 'PAYLOAD_CHANGED'
& $installer Deactivate $root $one
& $installer Remove $root $one
if ((Test-Path -LiteralPath $installed.Executable) -or (Test-Path -LiteralPath "$root/current")) {
    throw 'Uninstall did not remove the selected version'
}
"PASS: pinned install, upgrade, rollback, tamper refusal and removal. Modified fixture retained at $root"
