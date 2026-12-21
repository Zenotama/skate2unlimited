# Verify a two-controller-slot Party Play sweep. A diagnostic timeout also
# produces "controlled run complete", so check the graph and the next screen.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Directory,
    [ValidateSet('original','studio','skate1','skate3')]
    [ValidateNotNullOrEmpty()]
    [string[]]$Styles = @('original','studio','skate1','skate3'),
    [switch]$Register,
    [string[]]$TestBuild = @()
)

$ErrorActionPreference = 'Stop'
$failed = @()
foreach ($mode in 'spot', 'hom', 'skate') {
    foreach ($style in $Styles) {
        $case = "$mode-$style"
        $dir = Join-Path $Directory $case
        try {
            $configured = Get-Content -LiteralPath "$dir/saves/skate2-menu-menus.txt" -Raw
            if ($configured.Trim() -ne $style) { throw 'wrong menu selection' }
            if (Test-Path -LiteralPath "$dir/teardown.log") { throw 'process did not close cleanly' }
            $log = Get-Content -LiteralPath "$dir/run.log" -Raw
            # Returning to the front end closes the gameplay timer. Menu
            # ticks have their own terminal record, outside the skating loop.
            $returned = $log -match '(?m)^Party match \d+: returned to main menu\r?$' -and
                (Test-Path -LiteralPath "$dir/shot.png" -PathType Leaf)
            if ($log -match 'panicked at|fatal runtime error' -or
                (!$returned -and $log -notmatch '(?m)^controlled run complete:')) {
                throw 'incomplete diagnostic'
            }
            $parts = $log -split '(?m)^Party match \d+: results Some\(', 2
            if ($parts.Count -ne 2) { throw 'no results screen' }
            $match = $parts[0]
            $after = $parts[1]
            $players = [regex]::Matches($match, 'turn prompt .*? player Some\((\d+)\) change step 0')
            $turns = ($players | ForEach-Object { $_.Groups[1].Value }) -join ''
            $mission = @{ spot = 'ots'; hom = 'hom'; skate = 'skate' }[$mode]
            if ($match -notmatch "career graph \S*$mission\S*: enter ") { throw 'wrong challenge' }
            if ($mode -eq 'skate') {
                $successes = [regex]::Matches($match, ': enter leader_success\b').Count
                $misses = [regex]::Matches($match, ': enter follower_not_copy\b').Count
                if ($successes -lt 5 -or $misses -lt 5 -or $turns -notmatch '(01){4}') {
                    throw "insufficient tricks or letters ($successes set, $misses missed, turns $turns)"
                }
            } elseif ($turns -ne '010101') {
                throw "expected three rounds, got turns $turns"
            }
            $actions = [regex]::Matches($after, 'Party Play change \d+: step (\d+) presses (0x\w+)')
            $steps = ($actions | ForEach-Object { $_.Groups[1].Value }) -join ''
            $prompt = $after -match 'turn prompt .* change step 8'
            if ($steps -eq '01234567' -and $prompt) {
                $action = 'change game'
            } elseif ($steps -eq '0' -and $actions[0].Groups[2].Value -eq '0x1000' -and $prompt) {
                $action = 'rematch'
            } elseif ($steps -eq '0' -and $returned -and $actions[0].Groups[2].Value -eq '0x2000') {
                $action = 'exit'
            } else {
                throw "no follow-up screen after steps $steps"
            }
            Write-Output "$case passed ($($turns.Length) turns, results, $action)"
        } catch {
            $failed += "$case - $_"
        }
    }
}
if ($failed.Count) { throw ($failed -join [Environment]::NewLine) }
if ($Register) {
    $run = Get-Item -LiteralPath $Directory
    $repo = Split-Path -Parent $PSScriptRoot
    $root = Join-Path (Split-Path -Parent $repo) 'tooling/source-fork-build'
    if ($run.Parent.FullName -ne [IO.Path]::GetFullPath($root)) { throw 'Not a development run' }
    & "$PSScriptRoot/development-cleanup.ps1" -ValidatedRun $run.Name -TestBuild $TestBuild -Apply
}
