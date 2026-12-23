#requires -Version 7.4
# Run on Windows with mounted games. No install or profile is modified.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Executable,
    [Parameter(Mandatory)][string]$SourceSave,
    [Parameter(Mandatory)][string]$Config,
    [string[]]$Companions = @(),
    [ValidateRange(2,4)][int]$PlayerCount = 2,
    [switch]$CrossCity,
    [ValidateSet('spot','hom','skate','oneup')]
    [ValidateNotNullOrEmpty()]
    [string[]]$Modes = @('spot','hom','skate'),
    [ValidateSet('original','studio','skate1','skate3')]
    [ValidateNotNullOrEmpty()]
    [string[]]$Styles = @('original','studio','skate1','skate3'),
    [string]$GameRoot = $env:SKATE2_GAME_ROOT,
    [string]$Skate1 = $env:SKATE1_GAME_ROOT,
    [string]$Skate3 = $env:SKATE3_DATA,
    [int]$TimeoutSeconds = 900
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
$tools = Join-Path (Split-Path -Parent $repo) 'tooling'
$root = Join-Path $tools 'source-fork-build'
$stage = Join-Path $root 'native-test-game'
$lock = Join-Path $stage '.sidekick-smoke.lock'
$exe = Join-Path $stage 'skate2-sidekick-test.exe'

function Assert-Directory([string]$Path) {
    $d = Get-Item -LiteralPath $Path -Force
    if (!$d.PSIsContainer -or $d.FullName -ne $Path -or ($d.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        throw "Unexpected test directory $Path"
    }
}

foreach ($path in $GameRoot, $Skate1, $Skate3, $Executable, $SourceSave, $Config) {
    if (!$path -or !(Test-Path -LiteralPath $path)) { throw "Missing input $path" }
}
foreach ($dir in $tools, $root, $stage, "$stage\custom") { Assert-Directory $dir }
if (Get-Process -Name skate2-sidekick-test -ErrorAction SilentlyContinue) { throw 'Test already running' }
$run = New-Item -ItemType Directory -Path (Join-Path $root ('matches-' + (Get-Date -Format yyyyMMdd-HHmmss)))
$log = Join-Path $run.FullName 'staged.txt'
$owned = @{}
$files = @{$exe = (Get-Item -LiteralPath $Executable).FullName}
foreach ($path in $Companions) {
    $asset = Get-Item -LiteralPath $path
    if ($asset.Extension -ne '.big') { throw 'Only .big companions are supported' }
    $files.Add("$stage\custom\$($asset.Name)", $asset.FullName)
}
$cfg = Get-Content -LiteralPath $Config -Raw | ConvertFrom-Json -AsHashtable
$cfg.fullscreen = $false
$cfg.game_root = (Get-Item -LiteralPath $GameRoot).FullName
$cfg.changelog_seen = (Select-String -LiteralPath "$repo/Cargo.toml" -Pattern '^version\s*=\s*"([^"]+)"').Matches.Groups[1].Value
$environment = @{
    SKATE2_GAME_ROOT = $cfg.game_root
    SKATE1_GAME_ROOT = (Get-Item -LiteralPath $Skate1).FullName
    SKATE3_DATA = (Get-Item -LiteralPath $Skate3).FullName
    SKATE2_AUDIO_DUMP = 'NUL'
    SKATE2_DIAGNOSTIC_WINDOW_SIZE = '576x324'
    SKATE2_DIAGNOSTIC_BACKGROUND_WINDOW = 'primary'
    SKATE2_DIAGNOSTIC_FRAME_RATE_CAP = '240'
    SKATE2_DIAGNOSTIC_VSYNC = '0'
    SKATE2_NO_VSYNC = '1'
    SKATE2_TRACE_CAREER = '1'
    SKATE2_DIAGNOSTIC_PARTY_PLAY_TWO = if ($PlayerCount -eq 2) { '1' } else { $null }
    SKATE2_DIAGNOSTIC_PARTY_PLAY_FOUR = if ($PlayerCount -eq 4) { '1' } else { $null }
    SKATE2_DIAGNOSTIC_PARTY_PLAY_LIST = '1'
    SKATE2_DIAGNOSTIC_PARTY_BATCH = '1'
    SKATE2_DIAGNOSTIC_PARTY_FLAT = '366'
    SKATE2_DIAGNOSTIC_SPOT_FLICK = $null
    SKATE2_DIAGNOSTIC_CAPTURE_COUNT = '1'
    SKATE2_DIAGNOSTIC_CAPTURE_FROM = '48'
    SKATE2_DIAGNOSTIC_CAPTURE_EVERY = '30'
}
$locations = @{ spot = 'MEGAPARK'; hom = 'MEGACOMPOUND'; skate = 'Campus' }
$games = @{ spot = 2; hom = 2; skate = 3 }
if ($CrossCity) {
    $locations = @{ spot = 'Library Exit'; hom = 'Mega Compound'; skate = 'Art Gallery' }
    $games = @{ spot = 3; hom = 1; skate = 1 }
    $environment.SKATE2_DIAGNOSTIC_PARTY_FLAT = '230'
}
$locations.oneup = 'Library 1-Up'
$games.oneup = 3
$actions = @{ original = 'rematch'; studio = 'exit'; skate1 = 'rematch'; skate3 = 'full' }
[void](New-Item -ItemType File -Path $lock)
try {
    foreach ($target in $files.Keys) {
        $source = $files[$target]
        $hash = (Get-FileHash -LiteralPath $source).Hash
        # Copy with overwrite disabled. A pre-existing file is never ours.
        [IO.File]::Copy($source, $target, $false)
        $owned[$target] = $hash
        Add-Content -LiteralPath $log -Value "$hash $source -> $target"
        if ((Get-FileHash -LiteralPath $target).Hash -ne $hash) { throw 'Staging mismatch' }
    }
    foreach ($mode in $Modes) {
        foreach ($style in $Styles) {
            $case = Join-Path $run.FullName "$mode-$style"
            Write-Output "Testing $case"
            $save = New-Item -ItemType Directory -Path "$case\saves" -Force
            Copy-Item -LiteralPath $SourceSave -Destination "$save\SKATER.P"
            $cfg | ConvertTo-Json -Depth 16 | Set-Content -LiteralPath "$save\config.json"
            $prefs = @{
                'skate2-menu-menus' = $style
                'skate2-windows-music' = 'off'
                'skate2-hdr' = 'off'
                'skate2-graphics' = '1 0 1 1 3 1 1 0 0 1 1 0 0 0 0 0 1 1 0 0 0 0 0 2 1 0 0 2'
                'graphics-improvements' = 'off'
            }
            foreach ($key in $prefs.Keys) {
                Set-Content -LiteralPath "$save\$key.txt" -Value $prefs[$key] -Encoding ascii
            }
            $environment.SKATE2_SAVE_ROOT = $save.FullName
            # 1-Up starts with a shuffled order and can take extra turns to
            # eliminate a player. Do not inherit Library Exit's flick schedule.
            $environment.SKATE2_DIAGNOSTIC_PARTY_PLAY = if ($mode -eq 'oneup') {
                [string](28000 + ($PlayerCount - 2) * 21000)
            } else { [string](23000 + ($PlayerCount - 2) * 10000) }
            $environment.SKATE2_DIAGNOSTIC_SPOT_FLICK = if ($mode -eq 'spot' -and $CrossCity) { '430,465,515' } else { $null }
            $environment.SKATE2_DIAGNOSTIC_PARTY_PLAY_GAME = $mode
            $environment.SKATE2_DIAGNOSTIC_PARTY_PLAY_MAP_GAME = "#Skate $($games[$mode])"
            $environment.SKATE2_DIAGNOSTIC_PARTY_PLAY_CHANGE = $actions[$style]
            $environment.SKATE2_DIAGNOSTIC_PARTY_PLAY_LOCATION = $locations[$mode]
            $arguments = @('--live-skating', '--live-controls-demo', 'main-menu-freeskate',
                '--live-frames', '500000', '--live-capture', ('"' + "$case\shot.png" + '"'))
            $p = Start-Process -FilePath $exe -WorkingDirectory $stage -ArgumentList $arguments -Environment $environment -WindowStyle Hidden -RedirectStandardError "$case\run.log" -RedirectStandardOutput "$case\out.log" -PassThru
            if (!$p.WaitForExit($TimeoutSeconds * 1000)) {
                if (!$p.HasExited -and $p.Path -eq $exe) { Stop-Process -InputObject $p -Force; $p.WaitForExit() }
                throw "Timeout in $case"
            }
            $p.WaitForExit()
            if ($p.ExitCode) { throw "$case exited with $($p.ExitCode)" }
        }
    }
} finally {
    if (!(Get-Process -Name skate2-sidekick-test -ErrorAction SilentlyContinue)) {
        foreach ($dir in $tools, $root, $stage, "$stage\custom") { Assert-Directory $dir }
        foreach ($path in $owned.Keys) {
            $file = Get-Item -LiteralPath $path -Force
            if ($file.FullName -eq $path -and !($file.Attributes -band [IO.FileAttributes]::ReparsePoint) -and
                (Get-FileHash -LiteralPath $path).Hash -eq $owned[$path]) {
                Remove-Item -LiteralPath $path
            } else { Write-Warning "Changed during test, retaining $path" }
        }
        Remove-Item -LiteralPath $lock
    }
}
& "$PSScriptRoot/check-party-matches.ps1" -Directory $run.FullName -Styles $Styles -PlayerCount $PlayerCount -Modes $Modes -CrossCity:$CrossCity -Register
