<#
.SYNOPSIS
    Build the two original .NET peers from git exports and qualify the Rust adapter offline.
.DESCRIPTION
    Run from the repository root with -Daemon and -Recover pointing to binaries built with
    cargo build --manifest-path rust/Cargo.toml --locked --offline -p aide-desktop
    and the installed .NET SDK 10.0.303 with populated NuGet caches. All builds and databases
    are disposable and outside the checkout. Output records pins, assembly hashes and sanitized
    logical command arguments. -SeedOnly transfers the closed synthetic schema-2 fixture and
    prints its ROOT, workspace identity, notebook, revision, and expected read observations.
    The caller owns cleanup of that transferred root. No daemon or workspace is registered.
#>
[CmdletBinding()]
param(
    [string] $Daemon,
    [string] $Recover,
    [switch] $SeedOnly
)
$ErrorActionPreference = 'Stop'
$utf8 = [Text.UTF8Encoding]::new($false)
$run = [Guid]::NewGuid().ToString('N')
$temp = [IO.Path]::GetFullPath([IO.Path]::GetTempPath())
$build = Join-Path $temp "aide-wire-qualification-$run"
$root = Join-Path $temp "aide-recovery-$run"
$workspace = "C:\Synthetic Labs\Aide Wire Qualification\qa-$run"
$pipe = "aide-legacy-qa-$run"
$pins = @{
    2 = 'f137c20e8b0840ead702005b0ebbf6f258f7f779'
    3 = 'beae78d18daa6632374106b8905bb4ec1575963e'
}
$peer = @{}
$servers = [Collections.Generic.List[Diagnostics.Process]]::new()
$transferred = $false

function Assert-Equal($Actual, $Expected, [string] $Label) {
    if (![Text.Json.Nodes.JsonNode]::DeepEquals(
            [Text.Json.Nodes.JsonNode]::Parse((ConvertTo-Json -InputObject $Actual -Depth 40 -Compress)),
            [Text.Json.Nodes.JsonNode]::Parse((ConvertTo-Json -InputObject $Expected -Depth 40 -Compress)))) {
        throw "Mismatch: $Label - observed $(ConvertTo-Json -InputObject $Actual -Depth 40 -Compress) expected $(ConvertTo-Json -InputObject $Expected -Depth 40 -Compress)"
    }
}

function Start-Tool([string] $Exe, [string[]] $Argv) {
    $info = [Diagnostics.ProcessStartInfo]::new($Exe)
    $info.UseShellExecute = $false
    $info.RedirectStandardInput = $true
    $info.RedirectStandardOutput = $true
    $info.RedirectStandardError = $true
    $info.StandardInputEncoding = $utf8
    $info.StandardOutputEncoding = $utf8
    $info.StandardErrorEncoding = $utf8
    foreach ($argument in $Argv) { $info.ArgumentList.Add($argument) }
    [Diagnostics.Process]::Start($info)
}

function Invoke-Json([string] $Exe, [string[]] $Argv, [string] $Label, [string] $Body = '') {
    $process = Start-Tool $Exe $Argv
    try {
        $stdout = $process.StandardOutput.ReadToEndAsync()
        $stderr = $process.StandardError.ReadToEndAsync()
        $process.StandardInput.Write($Body)
        $process.StandardInput.Close()
        if (!$process.WaitForExit(20000)) { throw "Process timeout: $Label" }
        if ($process.ExitCode -ne 0) {
            throw "$Label exited $($process.ExitCode) with $($stderr.GetAwaiter().GetResult())"
        }
        ConvertFrom-Json -InputObject ($stdout.GetAwaiter().GetResult()) -AsHashtable -DateKind String
    } finally {
        if (!$process.HasExited) { $process.Kill(); $process.WaitForExit() }
        $process.Dispose()
    }
}

function Start-Server([string] $Exe, [string[]] $Argv) {
    $process = Start-Tool $Exe $Argv
    $servers.Add($process)
    $process.StandardInput.Close()
    $errors = $process.StandardError.ReadToEndAsync()
    $line = $process.StandardOutput.ReadLineAsync().WaitAsync([TimeSpan]::FromSeconds(8)).GetAwaiter().GetResult()
    if (!$line) { throw "Server readiness missing: $($errors.GetAwaiter().GetResult())" }
    $ready = ConvertFrom-Json -InputObject $line -AsHashtable
    Assert-Equal $ready.pid $process.Id 'server PID'
    @{ Process = $process; Ready = $ready }
}

function Stop-Server($Server) {
    if (!$Server.Process.HasExited) { $Server.Process.Kill(); $Server.Process.WaitForExit() }
}

function Build-Peer([int] $Major) {
    $pin = $pins[$Major]
    $export = Join-Path $build "wire-$Major"
    New-Item -ItemType Directory -Path $export | Out-Null
    $archive = Join-Path $export 'source.tar'
    $paths = @('src/AiDe.Core', 'Directory.Build.props', 'global.json')
    if ($Major -eq 3) { $paths += 'Directory.Packages.props' }
    & git archive --format=tar --output=$archive $pin @paths
    if ($LASTEXITCODE) { throw "git archive failed for wire $Major" }
    & tar.exe -xf $archive -C $export
    if ($LASTEXITCODE) { throw "extract failed for wire $Major" }

    $probe = Join-Path $export 'fixture'
    New-Item -ItemType Directory -Path $probe | Out-Null
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'legacy-fixture.cs') -Destination (Join-Path $probe 'Program.cs')
    $project = Join-Path $probe 'Fixture.csproj'
    $define = if ($Major -eq 3) { 'WIRE3' } else { 'WIRE2' }
    @"
<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <OutputType>Exe</OutputType>
    <TargetFramework>net10.0</TargetFramework>
    <ImplicitUsings>enable</ImplicitUsings>
    <Nullable>enable</Nullable>
    <DefineConstants>$define</DefineConstants>
  </PropertyGroup>
  <ItemGroup>
    <ProjectReference Include="../src/AiDe.Core/AiDe.Core.csproj" />
  </ItemGroup>
</Project>
"@ | Set-Content -LiteralPath $project -Encoding utf8NoBOM

    & dotnet restore $project --configfile (Join-Path $build 'NuGet.Config') -p:NuGetAudit=false --verbosity quiet /nodeReuse:false
    if ($LASTEXITCODE) { throw "offline restore failed for wire $Major" }
    & dotnet build $project --no-restore -c Release --verbosity quiet /nodeReuse:false "-p:PathMap=$export=/_/wire-$Major" | Out-Host
    if ($LASTEXITCODE) { throw "build failed for wire $Major" }
    $original = Join-Path $export 'src/AiDe.Core/bin/Release/net10.0/AiDe.Core.dll'
    $bin = Join-Path $probe 'bin/Release/net10.0'
    Assert-Equal (Get-FileHash -LiteralPath (Join-Path $bin 'AiDe.Core.dll')).Hash (Get-FileHash -LiteralPath $original).Hash 'loaded peer hash'
    Write-Host 'Export and build argv: git archive --format=tar --output=ARCHIVE PIN SOURCE_PATHS; tar.exe -xf ARCHIVE -C EXPORT; dotnet restore PROJECT --configfile OFFLINE_CONFIG -p:NuGetAudit=false --verbosity quiet /nodeReuse:false; dotnet build PROJECT --no-restore -c Release --verbosity quiet /nodeReuse:false -p:PathMap=EXPORT=SANITIZED_PATH'
    Write-Host "wire=$Major source=$pin SHA256=$((Get-FileHash -LiteralPath $original).Hash)"
    $peer[$Major] = Join-Path $bin 'Fixture.dll'
}

function Invoke-Recovery([string] $Verb, [string[]] $Tail, [string] $Body = '') {
    Invoke-Json $Recover (@($Verb, $root, $workspace) + $Tail) "aide-recover $Verb ROOT WORKSPACE_PATH" $Body
}

function Invoke-Client([int] $Major, $Server, [string] $Operation, [string] $Payload = '') {
    $argv = @('legacy-client', "$Major", $Server.Ready.pipeName, "$($Server.Process.Id)", $workspace, $Operation)
    if ($Payload) { $argv += $Payload }
    $reply = Invoke-Json $Daemon $argv "aide-daemon legacy-client $Major PIPE_NAME SERVER_PID WORKSPACE_PATH $Operation"
    if (!$reply.ok -or $reply.errorCode -or $reply.reason) { throw "Unexpected response to $Operation" }
    $reply.payload
}

if (!$IsWindows -or (dotnet --version) -ne '10.0.303') {
    throw 'Expected Windows and .NET SDK 10.0.303 from the repository root'
}
if (!$SeedOnly) {
    $Daemon = (Resolve-Path -LiteralPath $Daemon).Path
    $Recover = (Resolve-Path -LiteralPath $Recover).Path
}
try {
    New-Item -ItemType Directory -Path $build | Out-Null
    New-Item -ItemType Directory -Path $root | Out-Null
    Set-Content -LiteralPath (Join-Path $build 'NuGet.Config') -Value '<configuration><packageSources><clear /></packageSources><auditSources><clear /></auditSources></configuration>'
    if (!$SeedOnly) { Build-Peer 2 }
    Build-Peer 3

    $legacy = Join-Path $root 'legacy.db'
    $seed = Invoke-Json 'dotnet' @($peer[3], 'seed', $workspace, $legacy) 'Fixture.dll seed WORKSPACE_PATH LEGACY_DB'
    if ((Test-Path -LiteralPath "$legacy-wal") -or (Test-Path -LiteralPath "$legacy-shm")) {
        throw 'The fixture source was not closed'
    }
    $closedHash = (Get-FileHash -LiteralPath $legacy).Hash
    $oraclePath = Join-Path $build 'original-3.db'
    Copy-Item -LiteralPath $legacy -Destination $oraclePath
    $expected = Invoke-Json 'dotnet' @($peer[3], 'read', $workspace, $oraclePath) 'Fixture.dll read WORKSPACE_PATH ORIGINAL_COPY'
    Assert-Equal $expected.original.notebookId $seed.notebookId 'original notebook'
    Assert-Equal $expected.original.revisionNo $seed.revision 'original revision'
    Assert-Equal $expected.original.body $seed.body 'original body'
    Assert-Equal @($expected.attempt.outcomes.state) @('Dispatched', 'DeliveryUnknown') 'original outcome order'

    if ($SeedOnly) {
        $transferred = $true
        [ordered]@{ root = $root; fixture = $seed; expected = $expected; sha256 = $closedHash } |
            ConvertTo-Json -Depth 30 -Compress
        return
    }

    $import = Invoke-Recovery 'import' @()
    $upgrade = Invoke-Recovery 'upgrade' @($import.token)
    $rust = Start-Server $Daemon @('legacy-serve', $root, $workspace, $run)
    Assert-Equal $rust.Ready.pipeName $pipe 'private pipe name'
    $payload = '{"nodeId":"qa:subject","maxNeighbors":1}'
    $latest = '{"notebookId":"qa-notebook"}'
    $attempt = '{"dispatchKey":"qa-attempt"}'
    foreach ($major in 2,3) {
        $oldPath = Join-Path $build "old-$major.db"
        if ($major -eq 2) {
            $null = Invoke-Json 'dotnet' @($peer[2], 'seed', $workspace, $oldPath) 'Fixture.dll seed WORKSPACE_PATH SCHEMA1_DB'
        } else {
            Copy-Item -LiteralPath $legacy -Destination $oldPath
        }
        # Wire 2 verifies the actual workspace-derived spelling, using a unique synthetic workspace.
        $name = if ($major -eq 2) { $import.workspace } else { "$pipe-original" }
        $old = Start-Server 'dotnet' @($peer[$major], 'serve', $workspace, $oldPath, $name)
        $original = Invoke-Json 'dotnet' @($peer[$major], 'probe', $workspace, $name) 'Fixture.dll probe WORKSPACE_PATH ORIGINAL_PIPE'
        $mixed = Invoke-Json 'dotnet' @($peer[$major], 'probe', $workspace, $pipe, 'rust') 'Fixture.dll probe WORKSPACE_PATH RUST_PIPE'
        Assert-Equal $mixed.ping 'pong' "C# wire $major to Rust ping"
        $epoch = if ($major -eq 2) { [string]$upgrade.epoch } else { $upgrade.epoch }
        Assert-Equal $mixed.epoch $epoch "C# wire $major to Rust epoch"
        if ($major -eq 2) {
            foreach ($field in 'describe','unknown') {
                Assert-Equal (ConvertFrom-Json $mixed[$field] -AsHashtable -DateKind String) (ConvertFrom-Json $original[$field] -AsHashtable -DateKind String) "C# wire 2 to Rust $field"
            }
        } else {
            Assert-Equal $mixed.describe $original.describe 'C# wire 3 to Rust describe'
            Assert-Equal $mixed.unknown $original.unknown 'C# wire 3 to Rust unknown node'
        }
        Assert-Equal (Invoke-Client $major $old 'ping') $original.ping "Rust to C# wire $major ping"
        Assert-Equal (Invoke-Client $major $old 'epoch') $original.epoch "Rust to C# wire $major epoch"

        $observed = Invoke-Client $major $old 'describe' $payload
        Assert-Equal $observed $original.describe "Rust to C# wire $major describe"
        if ($major -eq 3) {
            Assert-Equal $mixed.latest.revision $expected.latest 'C# to Rust notebook DTO'
            Assert-Equal $mixed.attempt.receipt $expected.attempt 'C# to Rust attempt DTO'
            Assert-Equal $mixed.missingNotebook.revision $null 'C# to Rust missing revision'
            Assert-Equal $mixed.missingAttempt.receipt $null 'C# to Rust missing attempt'
            Assert-Equal (Invoke-Client 3 $old 'notebook.revision.latest' $latest) $original.latest 'Rust to C# notebook DTO'
            Assert-Equal (Invoke-Client 3 $old 'attempt.read' $attempt) $original.attempt 'Rust to C# attempt DTO'
        }
        Stop-Server $old
        Write-Host "wire=$major read argv: legacy-client $major PIPE_NAME SERVER_PID WORKSPACE_PATH ping|epoch|describe; describe payload $payload"
        if ($major -eq 3) {
            Write-Host "wire=3 read argv: legacy-client 3 PIPE_NAME SERVER_PID WORKSPACE_PATH notebook.revision.latest $latest"
            Write-Host "wire=3 read argv: legacy-client 3 PIPE_NAME SERVER_PID WORKSPACE_PATH attempt.read $attempt"
        }
        Write-Host "wire=$major verified original-to-original, original-to-Rust, and Rust-to-original read matrix"
    }

    Stop-Server $rust
    $body = "candidate revision`r`n雪"
    $append = Invoke-Recovery 'append' @($upgrade.token, $seed.notebookId, '2') $body
    $rolledBack = Invoke-Recovery 'rollback' @($upgrade.token)
    Assert-Equal $rolledBack.phase 'recovered' 'rollback phase'
    $closed = Join-Path $build 'rolled-back.db'
    $recovered = Join-Path $root 'recovery.db'
    $recoveredHash = (Get-FileHash -LiteralPath $recovered).Hash
    Copy-Item -LiteralPath $recovered -Destination $closed
    $originalReader = Invoke-Json 'dotnet' @($peer[3], 'read', $workspace, $closed) 'Fixture.dll read WORKSPACE_PATH CLOSED_ROLLBACK_COPY'
    Assert-Equal $originalReader.original $expected.original 'rolled-back original revision'
    Assert-Equal $originalReader.attempt $expected.attempt 'rolled-back terminal uncertainty and ordering'
    Assert-Equal $originalReader.latest.revisionNo 2 'rolled-back candidate revision'
    Assert-Equal $originalReader.latest.parentRevisionNo 1 'rolled-back parent'
    Assert-Equal $originalReader.latest.ingressSeq $append.sequence 'rolled-back sequence'
    Assert-Equal $originalReader.latest.body $body 'rolled-back candidate bytes'
    $rust = Start-Server $Daemon @('legacy-serve', $root, $workspace, $run)
    $reopened = Invoke-Json 'dotnet' @($peer[3], 'probe', $workspace, $pipe, 'rust') 'Fixture.dll probe WORKSPACE_PATH ROLLED_BACK_RUST_PIPE'
    Assert-Equal $reopened.epoch $rolledBack.epoch 'rolled-back wire epoch'
    Assert-Equal $reopened.latest.revision $originalReader.latest 'rolled-back wire revision'
    Assert-Equal $reopened.attempt.receipt $originalReader.attempt 'rolled-back wire attempt'
    Stop-Server $rust
    Assert-Equal (Get-FileHash -LiteralPath $recovered).Hash $recoveredHash 'read-only recovery bytes'
    Assert-Equal (Get-FileHash -LiteralPath $legacy).Hash $closedHash 'original source bytes'

    Write-Host 'Verified recovery commands: import ROOT WORKSPACE_PATH; upgrade ROOT WORKSPACE_PATH TOKEN; append ROOT WORKSPACE_PATH TOKEN NOTEBOOK 2; rollback ROOT WORKSPACE_PATH TOKEN'
    Write-Host 'Verified daemon commands: legacy-serve ROOT WORKSPACE_PATH ENDPOINT; legacy-client MAJOR PIPE_NAME SERVER_PID WORKSPACE_PATH OPERATION [JSON_PAYLOAD]'
    Write-Host "Cross-store readback: original revision 1, retained revision 2 with parent 1, sequence $($append.sequence), outcomes Dispatched then DeliveryUnknown"
} finally {
    foreach ($process in $servers) {
        if (!$process.HasExited) { $process.Kill(); $process.WaitForExit() }
        $process.Dispose()
    }
    foreach ($path in @($build, $root)) {
        if ($path -eq $root -and $transferred) { continue }
        if (Test-Path -LiteralPath $path) {
            $absolute = [IO.Path]::GetFullPath((Resolve-Path -LiteralPath $path).Path)
            $parent = [IO.Path]::GetDirectoryName($absolute)
            if ($absolute -ne $path -or $parent -ne $temp.TrimEnd('\')) { throw 'Unsafe fixture cleanup path' }
            Remove-Item -LiteralPath $absolute -Recurse -Force
        }
    }
}
