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
                # The Campus script sets and deliberately misses five tricks.
                # Check which turn owns each event, not just the two totals.
                $pattern = '(?m)^Party match \d+: turn prompt .*? player Some\((\d+)\) change step 0\b|^career graph \S*skate\S*: enter (leader_success|follower_not_copy)\b'
                $sequence = ([regex]::Matches($match, $pattern) | ForEach-Object {
                    if ($_.Groups[1].Success) { $_.Groups[1].Value }
                    elseif ($_.Groups[2].Value -eq 'leader_success') { 'S' }
                    else { 'M' }
                }) -join ''
                if ($sequence -ne ('0S1M' * 5)) {
                    throw "expected five alternating sets and misses, got $sequence"
                }
            } elseif ($turns -ne '010101') {
                throw "expected three rounds, got turns $turns"
            }
            # Match the follow-up requested by test-party-matches.ps1, including
            # the second visit to results after cancelling Change Game.
            $action = @{ original = 'rematch'; studio = 'exit'; skate1 = 'rematch'; skate3 = 'change game' }[$style]
            $expected = switch ($action) {
                'rematch' { '0=0x1000 turn' }
                'exit' { '0=0x2000 menu' }
                'change game' { '0=0x4000 1=0x0008 2=0x0002 3=0x0008 4=0x2000 results 5=0x4000 6=0x0004 7=0x1000 turn' }
            }
            $events = '(?m)^Party Play change \d+: step (\d+) presses (0x\w+)|^Party match \d+: (results Some\(|returned to main menu|turn prompt .*? player Some\(0\) change step 8\b)'
            $observed = ([regex]::Matches($after, $events) | ForEach-Object {
                if ($_.Groups[1].Success) { "$($_.Groups[1].Value)=$($_.Groups[2].Value)" }
                elseif ($_.Groups[3].Value.StartsWith('results')) { 'results' }
                elseif ($_.Groups[3].Value.StartsWith('returned')) { 'menu' }
                else { 'turn' }
            }) -join ' '
            if ($observed -ne $expected -or ($action -eq 'exit' -and !$returned)) {
                throw "expected $action after results, got '$observed'"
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
