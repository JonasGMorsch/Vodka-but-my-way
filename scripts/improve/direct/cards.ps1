# Which of the trial programs each family of cards gets from the start (cards.json), and whether there is proof for it.
#   .\cards.ps1 check                      is every entry complete? (exit code 1: no)
#   .\cards.ps1 state rdna3                in use, trial or off. 'in use' without whole proof counts as a trial
#   .\cards.ps1 form rdna3 form.json       writes the empty form: who fills in what
#   .\cards.ps1 accept rdna3 form.json     checks the filled form and writes it into cards.json. Never write 'in use' there by hand
# PEOPLE TEST, AGENTS WRITE. The numbers come from the loop's table. The answers under `person` are given by the person who sat in front of that PC and looked; an agent asks
# for them and copies the answer, and leaves them empty if it has none. An empty one is not accepted, and that is meant so.
# SPDX-License-Identifier: GPL-3.0-or-later
param([Parameter(Position = 0)][ValidateSet('check', 'state', 'form', 'accept')][string]$What = 'check', [Parameter(Position = 1)][ValidateSet('', 'rdna2', 'rdna3', 'rdna4', 'nvidia', 'intel')][string]$Card = '', [Parameter(Position = 2)][string]$Form = '')
$ErrorActionPreference = 'Stop'; $file = Join-Path $PSScriptRoot 'cards.json'; $all = [IO.File]::ReadAllText($file) | ConvertFrom-Json; $utf8 = New-Object Text.UTF8Encoding $false
$family = @{ rdna2 = 'RX 6[3-9]\d\d'; rdna3 = 'RX 7[3-9]\d\d'; rdna4 = 'RX 90\d\d' }; if ($What -ne 'check' -and -not $Card) { throw 'which card: rdna2, rdna3 or rdna4' }
if ($Card -and -not $all.$Card) { if ($What -eq 'state') { 'off'; return }; throw "there are no trial programs for $Card yet. How the native renderer itself does there is what we want to know: docs\my-way\CONTRIBUTE-BACK.md" }
$empty = '{
  "card": "", "driver": "", "date": "YYYY-MM-DD", "renderer": "Radeon native renderer", "conditions": "as ours", "clock": "free or fixed",
  "laps": { "without": 0, "with": 0 }, "noise_fps": null,
  "fps": { "without": null, "with": null }, "low1": { "without": null, "with": null }, "over50": { "without": null, "with": null },
  "drive": { "minutes": 0, "errors_in_log": null, "card_lost": null },
  "person": { "who": "", "pictures_by_day": "", "pictures_by_night": "" },
  "report": ""
}
'
function Test-Number($x) { $x -is [int] -or $x -is [long] -or $x -is [double] -or $x -is [decimal] }
# What is missing in a proof, a line each
function Get-Faults([string]$Card, $p) {
    if ($p -isnot [Management.Automation.PSCustomObject]) { "the proof is not the form (cards.ps1 form $Card <file>)"; return }
    if ("$($p.card)" -notmatch $family[$Card]) { 'card: name the card, one of this family' }; if (-not "$($p.driver)".Trim()) { 'driver: empty' }; if ("$($p.date)" -notmatch '^20\d\d-\d\d-\d\d$') { 'date: YYYY-MM-DD' }
    if ("$($p.renderer)" -cne 'Radeon native renderer') { 'renderer: only runs of the Radeon native renderer count' }; if ("$($p.conditions)" -cne 'as ours') { "conditions: loop.ps1 check has to say 'as ours'" }; if ("$($p.clock)" -notin 'free', 'fixed') { 'clock: free or fixed' }
    foreach ($s in 'without', 'with') { if (-not (Test-Number $p.laps.$s) -or $p.laps.$s -lt 3) { "laps.${s}: three at the least" } }
    $noise = 0; if (Test-Number $p.noise_fps) { $noise = $p.noise_fps } else { 'noise_fps: what loop.ps1 noise says' }
    foreach ($m in @('fps', 'fps', 0.3), @('low1', '1% low', 0.7), @('over50', 'frames over 50 ms', 1)) {
        $a = $p.($m[0]).without; $b = $p.($m[0]).with; if (-not (Test-Number $a) -or -not (Test-Number $b)) { "$($m[0]): both sides"; continue }
        if ($(if ($m[0] -eq 'over50') { $b -gt $a + 1 } else { $b -lt $a - [math]::Max($m[2], $noise) })) { "$($m[1]): worse with it ($a to $b). Then the answer is off, not in use" }
    }
    if (-not (Test-Number $p.drive.minutes) -or $p.drive.minutes -lt 10) { 'drive.minutes: ten at the least' }; if (-not (Test-Number $p.drive.errors_in_log) -or $p.drive.errors_in_log -ne 0) { 'drive.errors_in_log: has to be 0' }; if ($p.drive.card_lost -isnot [bool] -or $p.drive.card_lost) { 'drive.card_lost: has to be false' }
    if (-not "$($p.person.who)".Trim() -or "$($p.person.who)" -match 'claude|opus|sonnet|gpt|deepseek|gemini|copilot|agent|\bai\b|\bbot\b') { 'person.who: the person who looked at the screen, no AI' }
    foreach ($k in 'pictures_by_day', 'pictures_by_night') { if ("$($p.person.$k)".Trim().Length -lt 10) { "person.${k}: what the person saw, in their own words, and where" } }
    if ("$($p.report)" -notlike 'https://*') { 'report: the link to the pull request or issue with the table and the pictures' }
}
function Get-Proven([string]$Card) { $Card -eq 'rdna2' -or -not @(Get-Faults $Card $all.$Card.proof) }                       # (RX 6000: from before this form was)
switch ($What) {
    'state' { $s = $all.$Card.pengvin; if ($s -eq 'in use' -and -not (Get-Proven $Card)) { 'trial' } elseif ($s -in 'in use', 'off') { $s } else { 'trial' } }
    'form' { if ($Form) { [IO.File]::WriteAllText($ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Form), $empty, $utf8); "written: $Form" } else { $empty } }
    'check' {
        $bad = $false
        foreach ($k in 'rdna2', 'rdna3', 'rdna4') { $s = $all.$k.pengvin; $f = @(if ($s -notin 'in use', 'trial', 'off') { 'pengvin: trial, in use or off' } elseif ($s -eq 'in use' -and $k -ne 'rdna2') { Get-Faults $k $all.$k.proof }); "${k}: $s$(if ($f) { '. NOT PROVEN, counts as a trial:' })"; $f | ForEach-Object { "  - $_" }; if ($f) { $bad = $true } }
        if ($bad) { exit 1 }
    }
    'accept' {
        if (-not $Form) { throw 'which form?' }; $p = [IO.File]::ReadAllText((Resolve-Path -LiteralPath $Form).ProviderPath) | ConvertFrom-Json; $f = @(Get-Faults $Card $p); if ($f) { 'not accepted:'; $f | ForEach-Object { "  - $_" }; exit 1 }
        $all.$Card.pengvin = 'in use'; $all.$Card.proof = $p; [IO.File]::WriteAllText($file, (($all | ConvertTo-Json -Depth 6) -replace "`r", '') + "`n", $utf8); "accepted: everybody with $($all.$Card.cards) has them from the start now"
    }
}
