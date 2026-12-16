
# Run from the repository root after building aide-desktop with locked offline Cargo.
param(
    [string] $Daemon = 'rust/target/debug/aide-daemon.exe',
    [string] $Recover = 'rust/target/debug/aide-recover.exe'
)
$ErrorActionPreference = 'Stop'
$pin = 'beae78d18daa6632374106b8905bb4ec1575963e'
$nonce = [Guid]::NewGuid().ToString('N')
$temp = [IO.Path]::GetFullPath([IO.Path]::GetTempPath()).TrimEnd('\')
$build = Join-Path $temp "aide-legacy-write-peer-$nonce"
$root = Join-Path $temp "aide-recovery-$nonce"
$workspace = "C:\Synthetic Labs\Legacy Write QA\$nonce"
$daemon = (Resolve-Path -LiteralPath $Daemon).Path
$recover = (Resolve-Path -LiteralPath $Recover).Path
$servers = [Collections.Generic.List[Diagnostics.Process]]::new()

function Invoke-Json([string] $Exe, [string[]] $Argv) {
    $result = & $Exe @Argv
    if ($LASTEXITCODE -ne 0) { throw "Child failed with exit code $LASTEXITCODE" }
    ConvertFrom-Json -InputObject ($result -join [Environment]::NewLine) -AsHashtable -DateKind String
}

function Stop-Server($Server) {
    if (!$Server.HasExited) {
        $Server.Kill()
        $Server.WaitForExit()
    }
}

function Start-Server([switch] $ReadOnly) {
    $mode = if ($ReadOnly) { 'legacy-serve' } else { 'legacy-write-serve' }
    $pipePrefix = if ($ReadOnly) { 'aide-legacy-qa-' } else { 'aide-legacy-write-qa-' }
    $versions = if ($ReadOnly) { '2,3' } else { '3' }
    $info = [Diagnostics.ProcessStartInfo]::new($daemon)
    $info.UseShellExecute = $false
    $info.CreateNoWindow = $true
    $info.RedirectStandardOutput = $true
    $info.RedirectStandardError = $true
    foreach ($argument in @($mode, $root, $workspace, $nonce)) {
        $info.ArgumentList.Add($argument)
    }
    $process = [Diagnostics.Process]::Start($info)
    $servers.Add($process)
    $errors = $process.StandardError.ReadToEndAsync()
    $line = $process.StandardOutput.ReadLineAsync().WaitAsync([TimeSpan]::FromSeconds(8)).GetAwaiter().GetResult()
    if (!$line) { throw "No readiness: $($errors.GetAwaiter().GetResult())" }
    $ready = ConvertFrom-Json $line -AsHashtable
    if ($ready.pid -ne $process.Id -or $ready.pipeName -ne "$pipePrefix$nonce" -or
        ($ready.versions -join ',') -ne $versions) { throw 'Invalid readiness' }
    @{ Process = $process; Pipe = $ready.pipeName }
}

if (!$IsWindows -or (dotnet --version) -ne '10.0.303') {
    throw 'Expected Windows and the pinned .NET SDK 10.0.303'
}
try {
    New-Item -ItemType Directory -Path $build, $root | Out-Null
    $archive = Join-Path $build 'peer.tar'
    & git archive --format=tar --output=$archive $pin src/AiDe.Core Directory.Build.props Directory.Packages.props global.json
    if ($LASTEXITCODE -ne 0) { throw 'Pinned C# source export failed' }
    & tar.exe -xf $archive -C $build
    if ($LASTEXITCODE -ne 0) { throw 'Pinned C# source extraction failed' }
    $probe = Join-Path $build 'fixture'
    New-Item -ItemType Directory -Path $probe | Out-Null
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'Program.cs') -Destination $probe
    $project = Join-Path $probe 'Fixture.csproj'
    @'
<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <OutputType>Exe</OutputType>
    <TargetFramework>net10.0</TargetFramework>
    <ImplicitUsings>enable</ImplicitUsings>
    <Nullable>enable</Nullable>
    <TreatWarningsAsErrors>true</TreatWarningsAsErrors>
  </PropertyGroup>
  <ItemGroup>
    <ProjectReference Include="../src/AiDe.Core/AiDe.Core.csproj" />
  </ItemGroup>
</Project>
'@ | Set-Content -LiteralPath $project -Encoding utf8NoBOM
    $config = Join-Path $build 'NuGet.Config'
    Set-Content -LiteralPath $config '<configuration><packageSources><clear /></packageSources><auditSources><clear /></auditSources></configuration>'
    & dotnet restore $project --configfile $config -p:NuGetAudit=false --verbosity quiet /nodeReuse:false
    if ($LASTEXITCODE -ne 0) { throw 'Offline C# restore failed' }
    & dotnet build $project --no-restore -c Release --verbosity quiet /nodeReuse:false "-p:PathMap=$build=/_/legacy-writes"
    if ($LASTEXITCODE -ne 0) { throw 'Pinned C# build failed' }
    $bin = Join-Path $probe 'bin/Release/net10.0'
    $fixture = Join-Path $bin 'Fixture.dll'
    $peerHash = (Get-FileHash -LiteralPath (Join-Path $bin 'AiDe.Core.dll')).Hash
    if ((Get-FileHash -LiteralPath (Join-Path $build 'src/AiDe.Core/bin/Release/net10.0/AiDe.Core.dll')).Hash -ne $peerHash) {
        throw 'Loaded C# assembly differs from the pinned peer build'
    }

    $legacy = Join-Path $root 'legacy.db'
    $candidate = Join-Path $root 'recovery.db'
    $seed = Invoke-Json 'dotnet' @($fixture, 'seed', $workspace, $legacy)
    $sourceHash = (Get-FileHash -LiteralPath $legacy).Hash
    $imported = Invoke-Json $recover @('import', $root, $workspace)
    $upgraded = Invoke-Json $recover @('upgrade', $root, $workspace, $imported.token)
    if ($upgraded.phase -ne 'candidate' -or $upgraded.epoch -ne 2 -or $upgraded.workspace -ne $seed.identity) {
        throw 'Unexpected upgrade receipt'
    }
    $beforeVersions = (Get-FileHash -LiteralPath $candidate).Hash
    $readServer = Start-Server -ReadOnly
    $readVersions = Invoke-Json 'dotnet' @($fixture, 'versions', $workspace, $readServer.Pipe)
    Stop-Server $readServer.Process
    $firstServer = Start-Server
    $writeVersions = Invoke-Json 'dotnet' @($fixture, 'versions', $workspace, $firstServer.Pipe)
    if ((Get-FileHash -LiteralPath $candidate).Hash -ne $beforeVersions) {
        throw 'Version exchanges changed the candidate'
    }
    $write = Invoke-Json 'dotnet' @($fixture, 'write', $workspace, $firstServer.Pipe)
    Stop-Server $firstServer.Process
    $beforeReplay = (Get-FileHash -LiteralPath $candidate).Hash

    $secondServer = Start-Server
    $replay = Invoke-Json 'dotnet' @($fixture, 'replay', $workspace, $secondServer.Pipe)
    Stop-Server $secondServer.Process
    $afterReplay = (Get-FileHash -LiteralPath $candidate).Hash
    if ($beforeReplay -ne $afterReplay -or $write.updated.savedAt -ne $replay.replay.savedAt) {
        throw 'Replay changed the database or receipt'
    }

    $oracle = Join-Path $build 'candidate-oracle.db'
    Copy-Item -LiteralPath $candidate -Destination $oracle
    $readback = Invoke-Json 'dotnet' @($fixture, 'read', $workspace, $oracle)
    if ($readback.newRevision.savedAt -ne $write.updated.savedAt -or
        $readback.newRevision.bodySha -ne $write.updated.bodySha -or
        $readback.oldRevision.bodySha -ne $seed.bodySha -or
        (Get-FileHash -LiteralPath $legacy).Hash -ne $sourceHash) {
        throw 'Wire and store readback mismatch, or closed source changed'
    }

    [ordered]@{
        csharpPin = $pin
        assemblySha256 = $peerHash
        serverSha256 = (Get-FileHash -LiteralPath $daemon).Hash
        sourceSha256 = $sourceHash
        candidateSha256 = $afterReplay
        upgradedEpoch = $upgraded.epoch
        readVersions = $readVersions
        writeVersions = $writeVersions
        wire = $write
        replay = $replay
        readback = $readback
    } | ConvertTo-Json -Depth 12 -Compress
} finally {
    foreach ($server in $servers) {
        Stop-Server $server
        $server.Dispose()
    }
    foreach ($path in @($build, $root)) {
        if ((Test-Path -LiteralPath $path) -and
            ([IO.Path]::GetDirectoryName([IO.Path]::GetFullPath($path)) -eq $temp) -and
            ([IO.Path]::GetFileName($path) -in @("aide-legacy-write-peer-$nonce", "aide-recovery-$nonce"))) {
            Remove-Item -LiteralPath $path -Recurse -Force
        }
    }
}
