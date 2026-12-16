#Requires -Version 7.2
# Private portable deployment of an explicitly pinned development build.
# Never registers a package, changes trust, runs an executable or transfers data.
[CmdletBinding()]
param(
    [Parameter(Mandatory,Position=0)][ValidateSet('Install','Verify','Activate','Deactivate','Remove')][string]$Action,
    [Parameter(Mandatory,Position=1)][string]$Root,
    [Parameter(Mandatory,Position=2)][ValidatePattern('^[a-fA-F0-9]{64}$')][string]$Digest,
    [string]$Package
)
$ErrorActionPreference = 'Stop'
if (!$IsWindows) { throw 'WINDOWS_REQUIRED' }
$Digest = $Digest.ToUpperInvariant()
$Root = [IO.Path]::TrimEndingDirectorySeparator([IO.Path]::GetFullPath($Root))
if ($Root -notmatch '^[A-Za-z]:\\.+' -or $Root -match '[:. ]$') { throw 'LOCAL_DIRECTORY_REQUIRED' }
$version = Join-Path $Root $Digest
$active = Join-Path $Root 'current'
$required = @('aide-cli.exe','aide-desktop.exe','aide-mcp.exe','aide-ollama.exe','aide-recover.exe')
$names = $required + 'aide-daemon.exe'

function Assert-PlainPath([string]$Path) {
    while ($Path) {
        $item = Get-Item -LiteralPath $Path -Force -ErrorAction SilentlyContinue
        if ($item -and ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)) { throw 'LINK_REFUSED' }
        $Path = [IO.Path]::GetDirectoryName($Path)
    }
}

function Read-Package([string]$Folder, [switch]$Extract, [switch]$RestoreMissing) {
    $file = Join-Path $Folder 'candidate.msix'
    Assert-PlainPath $file
    $inputFile = [IO.File]::OpenRead($file)
    try {
        if ($inputFile.Length -gt 256MB -or (Get-FileHash -InputStream $inputFile).Hash -cne $Digest) {
            throw 'PACKAGE_HASH'
        }
        $inputFile.Position = 0
        $zip = [IO.Compression.ZipArchive]::new($inputFile, [IO.Compression.ZipArchiveMode]::Read, $true)
        try {
            if ($zip.Entries.Count -gt 32) { throw 'PACKAGE_LAYOUT' }
            $manifest = $zip.GetEntry('AppxManifest.xml')
            if (!$manifest -or $manifest.Length -gt 64KB) { throw 'PACKAGE_MANIFEST' }
            $xml = [xml]::new()
            $xml.XmlResolver = $null
            $stream = $manifest.Open()
            try { $xml.Load($stream) } finally { $stream.Dispose() }
            if ($xml.Package.Identity.Name -cne 'AI-DE.Workbench.Development') { throw 'DEVELOPMENT_ONLY' }
            $files = @('candidate.msix')
            foreach ($name in $names) {
                $members = @($zip.Entries | Where-Object FullName -eq $name)
                if (!$members.Count -and $name -notin $required) { continue }
                if ($members.Count -ne 1 -or $members[0].FullName -cne $name -or
                    $members[0].Length -gt 128MB -or !$members[0].Length) { throw 'PACKAGE_LAYOUT' }
                $path = Join-Path $Folder $name
                Assert-PlainPath $path
                $stream = $members[0].Open()
                try {
                    if ($Extract -or ($RestoreMissing -and !(Test-Path -LiteralPath $path))) {
                        $dst = [IO.File]::Open($path, [IO.FileMode]::CreateNew)
                        try { $stream.CopyTo($dst); $dst.Flush($true) } finally { $dst.Dispose() }
                    } elseif ((Get-FileHash -InputStream $stream).Hash -cne (Get-FileHash -LiteralPath $path).Hash) {
                        throw 'PAYLOAD_CHANGED'
                    }
                } finally { $stream.Dispose() }
                $files += $name
            }
            $actual = @(Get-ChildItem -LiteralPath $Folder -Force)
            if ($actual.Count -ne $files.Count -or ($actual | Where-Object { $_.PSIsContainer -or $_.Name -cnotin $files })) {
                throw 'UNOWNED_CONTENT'
            }
            return $files
        } finally { $zip.Dispose() }
    } finally { $inputFile.Dispose() }
}

Assert-PlainPath $Root
if ($Action -eq 'Install') {
    if (!$Package -or (Get-FileHash -LiteralPath $Package).Hash -cne $Digest) { throw 'PACKAGE_HASH' }
    if (!(Test-Path -LiteralPath $Root)) { [void][IO.Directory]::CreateDirectory($Root) }
}
$lockFile = Join-Path $Root 'aide-development.lock'
Assert-PlainPath $lockFile
$newRoot = !(Test-Path -LiteralPath $lockFile)
if ($newRoot -and ($Action -ne 'Install' -or @(Get-ChildItem -LiteralPath $Root -Force).Count -gt 0)) {
    throw 'ROOT_NOT_EMPTY'
}
$mode = if ($newRoot) { [IO.FileMode]::CreateNew } else { [IO.FileMode]::Open }
$lock = [IO.File]::Open($lockFile, $mode, [IO.FileAccess]::ReadWrite, [IO.FileShare]::None)
try {
    $marker = 'AI-DE-PORTABLE-DEVELOPMENT-1'
    if ($newRoot) {
        $lock.Write([Text.Encoding]::ASCII.GetBytes($marker))
        $lock.Flush($true)
    } else {
        $bytes = [byte[]]::new($marker.Length)
        if ($lock.Length -ne $bytes.Length -or $lock.Read($bytes,0,$bytes.Length) -ne $bytes.Length -or
            [Text.Encoding]::ASCII.GetString($bytes) -cne $marker) { throw 'ROOT_NOT_OWNED' }
    }
    Assert-PlainPath $active
    Assert-PlainPath $version
    $selected = if (Test-Path -LiteralPath $active) {
        if ((Get-Item -LiteralPath $active).Length -ne 64) { throw 'INVALID_POINTER' }
        $current = [IO.File]::ReadAllText($active)
        if ($current -cnotmatch '^[A-F0-9]{64}$') { throw 'INVALID_POINTER' }
        $current
    }
    if ($Action -eq 'Install' -and !(Test-Path -LiteralPath $version)) {
        $stage = New-Item -ItemType Directory -Path (Join-Path $Root ".stage-$([guid]::NewGuid())")
        Copy-Item -LiteralPath $Package -Destination (Join-Path $stage.FullName 'candidate.msix')
        $null = Read-Package $stage.FullName -Extract
        $null = Read-Package $stage.FullName
        if ($stage.Parent.FullName -ne $Root -or [IO.Path]::GetDirectoryName($version) -ne $Root) { throw 'OUTSIDE_ROOT' }
        [IO.Directory]::Move($stage.FullName, $version)
    }
    if ($Action -eq 'Remove' -and $selected -ceq $Digest) { throw 'ACTIVE_VERSION' }
    # An interrupted uninstall can be resumed using the original, still pinned
    # archive. Only restore missing package files. Never replace a changed file.
    $verified = @(Read-Package $version -RestoreMissing:($Action -eq 'Remove'))
    switch ($Action) {
        'Deactivate' {
            if ($selected -cne $Digest) { throw 'STALE_POINTER' }
            Remove-Item -LiteralPath $active
            return
        }
        'Remove' {
            if ((Resolve-Path -LiteralPath $version).Path -ne $version -or [IO.Path]::GetDirectoryName($version) -ne $Root) {
                throw 'OUTSIDE_ROOT'
            }
            # Acquire every file before removing the first one. Deny new reads
            # and writes, while allowing Windows to mark the file for deletion.
            $handles = [Collections.Generic.List[IO.FileStream]]::new()
            try {
                foreach ($owned in $verified) {
                    $handles.Add([IO.File]::Open((Join-Path $version $owned), [IO.FileMode]::Open,
                        [IO.FileAccess]::Read, [IO.FileShare]::Delete))
                }
                try {
                    foreach ($owned in $verified) {
                        if ($owned -cne 'candidate.msix') { [IO.File]::Delete((Join-Path $version $owned)) }
                    }
                    [IO.File]::Delete((Join-Path $version 'candidate.msix'))
                } catch {
                    foreach ($handle in $handles) { $handle.Dispose() }
                    $null = Read-Package $version -RestoreMissing
                    throw
                }
            } finally {
                foreach ($handle in $handles) { $handle.Dispose() }
            }
            [IO.Directory]::Delete($version, $false)
            return
        }
        'Verify' { }
        default {
            $pointer = Join-Path $Root ".pointer-$([guid]::NewGuid())"
            $output = [IO.File]::Open($pointer, [IO.FileMode]::CreateNew)
            try { $output.Write([Text.Encoding]::ASCII.GetBytes($Digest)); $output.Flush($true) } finally { $output.Dispose() }
            [IO.File]::Move($pointer, $active, $true)
            $selected = $Digest
        }
    }
    [pscustomobject]@{ Executable=Join-Path $version 'aide-desktop.exe'; SHA256=$Digest; Active=($selected -ceq $Digest); VerifiedPublisher=$false }
} finally { $lock.Dispose() }
