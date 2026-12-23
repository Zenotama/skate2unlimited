# Verify a two-, three- or four-player Party Play sweep. A diagnostic timeout also
# produces "controlled run complete", so check the graph and the next screen.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Directory,
    [ValidateRange(2,4)][int]$PlayerCount = 2,
    [switch]$CrossCity,
    [ValidateSet('spot','hom','skate','oneup')]
    [ValidateNotNullOrEmpty()]
    [string[]]$Modes = @('spot','hom','skate'),
    [ValidateSet('original','studio','skate1','skate3')]
    [ValidateNotNullOrEmpty()]
    [string[]]$Styles = @('original','studio','skate1','skate3'),
    [switch]$Register,
    [string[]]$TestBuild = @()
)

$ErrorActionPreference = 'Stop'
$failed = @()
foreach ($mode in $Modes) {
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
            $mission = @{ spot = 'ots'; hom = 'hom'; skate = 'skate'; oneup = '1up' }[$mode]
            if ($CrossCity -or $mode -eq 'oneup') {
                $key = @{
                    oneup = '1up_univ_02'
                    spot = 'ots_univ_04_ol'
                    hom = 'skate1_party_hom_ol_spotbattle_megapark_challengelocator'
                    skate = 'skate1_party_mp_skate_urbanres_artgallery'
                }[$mode]
                if ($match -notmatch "(?m)^career graph ${key}: enter initial\b") { throw "missing $key" }
                # The rank rows are in seat order. A clean exit on its own
                # can hide three empty rounds or a missing letter award.
                $board = [regex]::Match($match, '(?m)^Party results \(rank, points, value\) (.+)$')
                $scores = [regex]::Matches($board.Groups[1].Value, '\((\d+), (\d+), [^)]+\)')
                if ($scores.Count -ne $PlayerCount) { throw 'incomplete scoreboard' }
                $points = @($scores | ForEach-Object { [int]$_.Groups[2].Value })
                if ($mode -eq 'skate') {
                    if ($points[0] -ne 0 -or ($points[1..($PlayerCount - 1)] -ne 5).Count) {
                        throw "unexpected letter counts $points"
                    }
                } elseif ($mode -eq 'oneup') {
                    if (@($points -lt 3).Count -ne 1 -or @($points -eq 3).Count -ne ($PlayerCount - 1)) {
                        throw "unexpected 1-Up eliminations $points"
                    }
                } elseif (!($points -gt 0)) {
                    throw 'no points awarded'
                }
                foreach ($row in $scores) {
                    $rank = [int]$row.Groups[1].Value
                    $value = [int]$row.Groups[2].Value
                    $better = if ($mode -in 'skate', 'oneup') { @($points -lt $value).Count } else { @($points -gt $value).Count }
                    if ($rank -le $better -or $rank -gt $better + @($points -eq $value).Count) {
                        throw "rank $rank inconsistent with $value in $points"
                    }
                }
            }
            if ($match -notmatch "career graph \S*$mission\S*: enter ") { throw 'wrong challenge' }
            if ($mode -eq 'skate') {
                # The first player sets and deliberately misses five tricks.
                # Check which turn owns each event, not just the two totals.
                $pattern = '(?m)^Party match \d+: turn prompt .*? player Some\((\d+)\) change step 0\b|^career graph \S*skate\S*: enter (leader_success|follower_not_copy)\b'
                $sequence = ([regex]::Matches($match, $pattern) | ForEach-Object {
                    if ($_.Groups[1].Success) { $_.Groups[1].Value }
                    elseif ($_.Groups[2].Value -eq 'leader_success') { 'S' }
                    else { 'M' }
                }) -join ''
                $round = '0S' + ((1..($PlayerCount - 1) | ForEach-Object { "${_}M" }) -join '')
                if ($sequence -ne ($round * 5)) {
                    throw "expected five alternating sets and misses, got $sequence"
                }
            } elseif ($mode -eq 'oneup') {
                $runs = [regex]::Matches($match, '(?m)^career graph 1up_univ_02: enter end_run\b').Count
                $seats = ($turns.ToCharArray() | Sort-Object -Unique) -join ''
                if ($runs -ne $turns.Length -or $seats -ne (0..($PlayerCount - 1) -join '')) {
                    throw "incomplete 1-Up turns $turns with $runs runs"
                }
            } elseif ($turns -ne ((0..($PlayerCount - 1) -join '') * 3)) {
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
            # 1-Up shuffles the first seat for each rematch.
            if ($mode -eq 'oneup') {
                $events = $events.Replace('player Some\(0\)', "player Some\([0-$($PlayerCount - 1)]\)")
            }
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
