# Only process files recorded by successful validation. No recursive deletion.
# Keep the two latest checks and a week of history. Always keep named images.
[CmdletBinding()]
param(
    [string]$ValidatedRun,
    [string[]]$TestBuild = @(),
    [switch]$Apply
)
$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
$container = Split-Path -Parent $repo
$tools = Join-Path $container 'tooling'
$root = Join-Path $tools 'source-fork-build'
$index = Join-Path $root '.validated-runs'
$cutoff = [DateTime]::UtcNow.AddDays(-7)
$generic = '^shot(?:_s?\d+)?\.(?:bmp|png)$'
$reserved = 'native-test-game|stock-test-game|backup|rollback|comparison|reference|baseline|keep|release|install|package|saves?'
$component = '^[a-z0-9][a-z0-9_-]{0,99}$'

function Test-PlainItem([string]$Path, [bool]$Directory) {
    if (!(Test-Path -LiteralPath $Path)) { return $false }
    $item = Get-Item -LiteralPath $Path -Force
    return $item.PSIsContainer -eq $Directory -and
        !($item.Attributes -band [IO.FileAttributes]::ReparsePoint) -and
        $item.FullName -eq $Path
}

function Test-StagingBusy {
    return (Test-Path -LiteralPath "$root/native-test-game/.sidekick-smoke.lock") -or
        [bool](Get-Process -Name 'skate2-pc','skate2-sidekick-test' -ErrorAction SilentlyContinue)
}

function Get-EligibleFile([string]$Run, [string]$Relative) {
    # Only direct diagnostic builds and numbered/generic shots from a
    # registered run or its case subdirectories. Never follow links.
    if ($Run -notmatch $component -or $Run -match $reserved) { return }
    $parts = $Relative.Split('/')
    if ($parts.Count -eq 1) {
        if ($Relative -notmatch '^[a-z0-9][a-z0-9_-]+\.exe$' -or
            $Relative -match "$reserved|skate2-pc|skate2-sidekick-test") { return }
    } elseif ($parts.Count -eq 2 -or $parts.Count -eq 3) {
        if ($parts[0] -ne $Run -or $parts[-1] -notmatch $generic) { return }
    } else { return }
    $current = $root
    for ($i = 0; $i -lt $parts.Count - 1; $i++) {
        $name = $parts[$i]
        if ($name -notmatch $component -or $name -match $reserved) { return }
        $current = Join-Path $current $name
        if (!(Test-PlainItem $current $true)) { return }
    }
    $path = Join-Path $current $parts[-1]
    if (Test-PlainItem $path $false) { return Get-Item -LiteralPath $path }
}

function Get-EntryHash($Entry) {
    $sha = [Security.Cryptography.SHA256]::Create()
    $stream = $Entry.Open()
    try { return [BitConverter]::ToString($sha.ComputeHash($stream)).Replace('-', '') }
    finally { $stream.Dispose(); $sha.Dispose() }
}

function Save-VerifiedBuild($File, [string]$Hash) {
    $zip = Join-Path $index "$Hash.zip"
    if (!(Test-Path -LiteralPath $zip)) {
        $archive = [IO.Compression.ZipFile]::Open($zip, 'Create')
        try {
            [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($archive, $File.FullName, 'test.exe')
        } finally { $archive.Dispose() }
    }
    if (!(Test-PlainItem $zip $false)) { throw "Unsafe archive $zip" }
    $archive = [IO.Compression.ZipFile]::OpenRead($zip)
    try {
        if ((Get-EntryHash $archive.GetEntry('test.exe')) -ne $Hash) { throw "Cannot verify $zip" }
    } finally { $archive.Dispose() }
}

if (!(Test-PlainItem $tools $true) -or !(Test-PlainItem $root $true)) { return }
if (Test-StagingBusy) { Write-Verbose 'Test directory in use, skipping maintenance'; return }
if ($ValidatedRun) {
    if ($ValidatedRun -notmatch $component -or $ValidatedRun -match $reserved) { throw 'Invalid run name' }
    $dir = Join-Path $root $ValidatedRun
    if (!(Test-PlainItem $dir $true)) { throw 'Invalid validation directory' }
    if (!(Test-Path -LiteralPath $index)) { [void][IO.Directory]::CreateDirectory($index) }
    if (!(Test-PlainItem $index $true)) { throw 'Unsafe validation index' }
    $names = @($TestBuild)
    foreach ($child in Get-ChildItem -LiteralPath $dir) {
        if ($child.PSIsContainer) {
            if (!(Test-PlainItem $child.FullName $true) -or $child.Name -match $reserved) { continue }
            foreach ($shot in Get-ChildItem -LiteralPath $child.FullName -File -Filter 'shot*') {
                if ($shot.Name -match $generic) { $names += "$ValidatedRun/$($child.Name)/$($shot.Name)" }
            }
        } elseif ($child.Name -match $generic) { $names += "$ValidatedRun/$($child.Name)" }
    }
    $files = foreach ($name in $names) {
        $item = Get-EligibleFile $ValidatedRun $name
        if (!$item) { throw "Unexpected validation file $name" }
        @{ file = $name; hash = (Get-FileHash -LiteralPath $item.FullName).Hash; written = $item.LastWriteTimeUtc.Ticks }
    }
    $record = @{ run = $ValidatedRun; files = @($files) } | ConvertTo-Json -Depth 4
    $receipt = Join-Path $index "$ValidatedRun.json"
    if (Test-Path -LiteralPath $receipt) { throw "Already registered $ValidatedRun" }
    $record | Out-File -LiteralPath $receipt -Encoding utf8 -NoClobber
}

if (!(Test-PlainItem $index $true)) { return }
Add-Type -AssemblyName System.IO.Compression.FileSystem
$protected = @{}
$n = 0
foreach ($receipt in Get-ChildItem -LiteralPath $index -Filter '*.json' -File | Sort-Object LastWriteTimeUtc -Descending) {
    if (!(Test-PlainItem $receipt.FullName $false)) { continue }
    $record = Get-Content -LiteralPath $receipt.FullName -Raw | ConvertFrom-Json
    if ($record.run -ne $receipt.BaseName) { throw 'Invalid validation record' }
    $recent = $n -lt 2 -or $receipt.LastWriteTimeUtc -ge $cutoff
    $n++
    foreach ($entry in $record.files) {
        if ($recent) { $protected[$entry.file] = $true; continue }
        if ($protected.ContainsKey($entry.file)) { continue }
        $file = Get-EligibleFile $record.run $entry.file
        if (!$file -or $file.LastWriteTimeUtc -ge $cutoff -or
            $file.LastWriteTimeUtc.Ticks -ne $entry.written -or
            (Get-FileHash -LiteralPath $file.FullName).Hash -ne $entry.hash) { continue }
        if (!$Apply) { Write-Output "Would retire $($entry.file)"; continue }
        if ($file.Extension -eq '.exe') { Save-VerifiedBuild $file $entry.hash }
        $checked = Get-EligibleFile $record.run $entry.file
        if (!$checked -or (Test-StagingBusy) -or
            (Get-FileHash -LiteralPath $checked.FullName).Hash -ne $entry.hash) { continue }
        Remove-Item -LiteralPath $checked.FullName
        Write-Output "Retired $($entry.file)"
    }
}
