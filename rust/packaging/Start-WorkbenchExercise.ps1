#requires -Version 7.2
<#
.SYNOPSIS
Create an isolated synthetic workbench exercise. No provider, network or production store.
.DESCRIPTION
Run from the extracted portable directory. Each run creates a private exercise under
the current Windows user's temp folder. The workspace, evidence and both stores
are siblings. They are retained for restart tests. All evidence is synthetic.
.PARAMETER PrepareOnly
Return a new exercise directory without starting the CLI.
.PARAMETER Validate
Run the printed keyboard journey and verify persisted state in a second CLI process.
#>
[CmdletBinding(DefaultParameterSetName='Prepare')]
param(
    [Parameter(ParameterSetName='Prepare')][switch]$PrepareOnly,
    [Parameter(ParameterSetName='Check')][switch]$Validate
)

$ErrorActionPreference = 'Stop'
$cli = Join-Path $PSScriptRoot 'aide-cli.exe'
if (-not (Test-Path -LiteralPath $cli -PathType Leaf)) {
    throw 'Run this script beside the trusted portable aide-cli.exe.'
}
$base = (New-Item -ItemType Directory -Path (Join-Path ([IO.Path]::GetTempPath()) "aide-exercise-$([guid]::NewGuid())")).FullName
$workspace = (New-Item -ItemType Directory -Path (Join-Path $base 'workspace')).FullName
$reports = (New-Item -ItemType Directory -Path (Join-Path $base 'evidence')).FullName
$notes = Join-Path $base 'notes'
$entries = Join-Path $base 'entries'
function Get-ExerciseDigest([string]$Path) {
    (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
}
function Write-ExerciseJson([string]$Name, $Data) {
    [IO.File]::WriteAllText((Join-Path $reports $Name), ($Data | ConvertTo-Json -Depth 12))
}
function New-ExerciseReport([string]$Name, [string]$Kind, [string]$Path) {
    @{id=$Name;kind=$Kind;path=$Path;sha256=Get-ExerciseDigest (Join-Path $reports $Path)
      baseline='demo';producer='synthetic';scope='component';cohort='local'}
}
$source = Join-Path $workspace 'lib.rs'
$test = Join-Path $workspace 'test.rs'
[IO.File]::WriteAllLines($source, @('fn increment(n: i32) -> i32 { n + 1 }','pub fn next() -> i32 { self::increment(2) }','#[cfg(test)] mod test;'))
[IO.File]::WriteAllLines($test, @('#[test]','fn example() { assert_eq!(super::increment(2), 3); }'))
[IO.File]::WriteAllText((Join-Path $reports 'example.trx'), '<TestRun id="synthetic"><Results><UnitTestResult testId="a" testName="example" executionId="first" outcome="Failed"><Output><Message>expected 3</Message></Output></UnitTestResult><UnitTestResult testId="a" testName="example" executionId="retry" outcome="Passed"/></Results></TestRun>')
Write-ExerciseJson 'mapping.json' @{
    trx_report='tests';environment='exercise';window='synthetic-1'
    considerations=@(
        @{id='increment';reason='ordinary input';assertions=@(
            @{id='example';test_id='a';source='test.rs';line=2;oracle='increment two gives three';executions=@('first','retry')}
        )},
        @{id='overflow';reason='No boundary test';assertions=@()}
    )
}
$diff = Join-Path $reports 'change.diff'
[IO.File]::WriteAllLines($diff, @('-fn increment(n: i32) -> i32 { n }','+fn increment(n: i32) -> i32 { n + 1 }'))
Write-ExerciseJson 'packet.json' @{
    version=1;pr='synthetic-17';base=('a'*40);head=('b'*40)
    groups=@(@{id='math';boundary='arithmetic';before='returns input';after='increments input';intent='increment'
               production=@('lib.rs');tests=@('test.rs');evidence=@('diff')})
    artifacts=@(@{id='diff';path='change.diff';sha256=Get-ExerciseDigest $diff;kind='diff'})
    questions=@(@{id='how';question='How does this change the value?';answer='It adds one.';evidence=@('diff')
                  inference='Author intent not recorded';absence='Overflow behavior not tested'})
    concerns=@(@{id='overflow';category='incomplete-analysis';reason='No maximum-value example'})
    judgments=@();omissions=@('Synthetic exercise only. No remote checks.')
}
Write-ExerciseJson 'demo.json' @{
    version=1;workspace="\\?\$workspace";baseline='demo'
    files=@(@{path='lib.rs';sha256=Get-ExerciseDigest $source},@{path='test.rs';sha256=Get-ExerciseDigest $test})
    reports=@(
        New-ExerciseReport 'tests' 'trx' 'example.trx'
        New-ExerciseReport 'worth' 'worthiness' 'mapping.json'
        New-ExerciseReport 'pr' 'packet' 'packet.json'
    )
}
if ($PrepareOnly) {return $base}
$commands = @(
    'understand inspect'
    'investigate new 7 How does increment work?'
    'investigate open 7'
    'notebook new 7'
    'notebook line # Findings'
    'notebook line Value increases by one.'
    'notebook save'
    'suggest find increment'
    'review evidence demo question pr how'
    'review evidence demo worthiness worth'
    'review evidence demo readiness pr'
    'review assign 8 demo pr'
    'work open 8'
    'review assignment'
    'back'
)
if ($Validate) {
    Push-Location -LiteralPath $workspace
    try {
        $arguments = @('--workbench','--data',$notes,'--entries',$entries,'--evidence',$reports)
        $first = ($commands + 'quit') | & $cli @arguments 2> "$base/first.log"
        if ($LASTEXITCODE) { throw 'Exercise process failed' }
        $view = $first -join "`n"
        foreach ($item in @('calls rust self::increment','Saved revision 2 for investigation 7',
            '1 symbol increment','answer=It adds one.','passed=1 denominator=2 failed=1',
            'missing consideration=overflow','mandatory human judgment=overflow',
            'Review assignment 8 source=7','Packet current','Active investigation 7')) {
            if (!$view.Contains($item)) { throw "Exercise missing $item" }
        }
        if ($view -match 'REFUSED|Unknown command' -or !(($first -match 'Active investigation 7').Count -eq 2)) {
            throw 'Exercise failed to return to the investigation'
        }
        $second = @('work open 8','review assignment','investigate open 7','notebook open 7 2','notebook show','quit') |
            & $cli @arguments 2> "$base/reopen.log"
        if ($LASTEXITCODE) { throw 'Reopen process failed' }
        $view = $second -join "`n"
        foreach ($item in @('Review assignment 8 source=7','Packet current','# Findings','Value increases by one.')) {
            if (!$view.Contains($item)) { throw "Reopen missing $item" }
        }
        [pscustomobject]@{ Result='Passed'; Commands=$commands.Count; Reopened=$true; Directory=$base }
    } finally {
        Pop-Location
    }
    return
}
Write-Host "Synthetic exercise retained at $base"
Write-Host 'Try these commands. Each is local. Use quit to leave.'
$commands | ForEach-Object { Write-Host "  $_" }
Write-Host 'To reopen the same exercise, use these two PowerShell commands.'
Write-Host ('Set-Location -LiteralPath ''{0}''' -f $workspace.Replace("'","''"))
Write-Host ("& '{0}' --workbench --data ..\notes --entries ..\entries --evidence ..\evidence" -f $cli.Replace("'","''"))
Push-Location -LiteralPath $workspace
try {
    & $cli --workbench --data $notes --entries $entries --evidence $reports
    if ($LASTEXITCODE) {throw "Workbench exited with $LASTEXITCODE"}
} finally {
    Pop-Location
}
