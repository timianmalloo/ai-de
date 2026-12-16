#Requires -Version 7.2
# Local Windows development rehearsal. No installation, signing or publishing.
# Run with pwsh -File rust/packaging/validate-cli.ps1
[CmdletBinding()]
param()
$ErrorActionPreference = 'Stop'
$repo = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
$bins = @(& "$PSScriptRoot/Build-WorkbenchBinaries.ps1")
if ($bins.Count -ne 6) { throw 'Expected six workbench executables' }
$stage = New-Item -ItemType Directory -Path (Join-Path ([IO.Path]::GetTempPath()) "aide-validation-$([guid]::NewGuid())")
$bundle = New-Item -ItemType Directory -Path "$stage/workbench"
$expected = @{}
function Add-WorkbenchFile([string]$Source, [string]$Name) {
    if ($expected.ContainsKey($Name)) { throw "Duplicate archive member $Name" }
    $expected[$Name] = (Get-FileHash -LiteralPath $Source -Algorithm SHA256).Hash
    Copy-Item -LiteralPath $Source -Destination "$bundle/$Name"
}
foreach ($file in $bins) { Add-WorkbenchFile $file.FullName $file.Name }
Add-WorkbenchFile "$PSScriptRoot/Start-WorkbenchExercise.ps1" 'Start-WorkbenchExercise.ps1'
Add-WorkbenchFile "$repo/docs/proof/cli-delivery.md" 'Readme.md'
Add-WorkbenchFile "$repo/previews/workbench/cli-delivery.html" 'Readme.html'
$archive = Join-Path $stage 'AI-DE-Workbench-x64.zip'
Compress-Archive -LiteralPath $bundle.FullName -DestinationPath $archive

function Test-ExtractedPayload([string]$Directory) {
    $root = @(Get-ChildItem -LiteralPath $Directory -Force)
    if ($root.Count -ne 1 -or !$root[0].PSIsContainer -or $root[0].Name -cne 'workbench' -or
        $root[0].Attributes.HasFlag([IO.FileAttributes]::ReparsePoint)) { return $false }
    $files = @(Get-ChildItem -LiteralPath $root[0].FullName -Force)
    if ($files.Count -ne $expected.Count) { return $false }
    foreach ($file in $files) {
        if ($file.PSIsContainer -or $file.Attributes.HasFlag([IO.FileAttributes]::ReparsePoint) -or
            $file.Name -cnotin $expected.Keys -or
            (Get-FileHash -LiteralPath $file.FullName -Algorithm SHA256).Hash -cne $expected[$file.Name]) {
            return $false
        }
    }
    return $true
}

foreach ($pass in 'initial','recovered') {
    $copy = Join-Path $stage $pass
    Expand-Archive -LiteralPath $archive -DestinationPath $copy
    if (!(Test-ExtractedPayload $copy)) { throw "Payload mismatch on $pass" }
    $binary = Join-Path $copy 'workbench/aide-cli.exe'
    $help = & $binary --help
    if ($LASTEXITCODE -or !($help -match '--workbench')) { throw "Help failed on $pass" }
    if ($pass -eq 'initial') {
        # Never execute a modified copy. Check a sibling before the CLI itself.
        $sibling = Join-Path $copy 'workbench/aide-ollama.exe'
        [IO.File]::AppendAllText($sibling, 'changed')
        if (Test-ExtractedPayload $copy) { throw 'Accepted a changed adapter' }
        Copy-Item -LiteralPath "$bundle/aide-ollama.exe" -Destination $sibling -Force
        if (!(Test-ExtractedPayload $copy)) { throw 'Adapter restoration failed' }
        [IO.File]::AppendAllText($binary, 'changed')
        if (Test-ExtractedPayload $copy) { throw 'Accepted a changed CLI' }
    }
}
$exercisePath = "$copy/workbench/Start-WorkbenchExercise.ps1"
$interactive = @("work list","quit") | & "$PSHOME/pwsh.exe" -NoProfile -NoLogo -File $exercisePath 2> "$stage/default.log"
if ($LASTEXITCODE -or !($interactive -match "No saved work entries\.")) { throw "Default launch failed on clean extraction" }
$exercise = & $exercisePath -Validate
if ($exercise.Result -cne 'Passed') { throw 'Exercise did not complete' }
[pscustomobject]@{
    Archive = $archive
    ArchiveSHA256 = (Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash
    ExecutableSHA256 = $expected['aide-cli.exe']
    Payload = $expected
    Exercise = $exercise
    VerifiedPublisher = $false
    Result = 'Development ZIP round trip, corruption rejection and clean exercise passed'
}
