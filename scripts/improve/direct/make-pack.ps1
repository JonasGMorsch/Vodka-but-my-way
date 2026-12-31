# The shader files of the Radeon native renderer, step by step, out of the player's own game. play\make-native.ps1 calls this with everything found and built; use it alone
# for other options. Windows PowerShell 5.1; pack.cs does the heavy part. The files hold the game's programs: never share or commit them.
#   .\make-pack.ps1 -Lists <cache>\pipelines -Card rdna2 -BaseMaker <their make-pack.exe> -Maker <our make-pack.exe> -Shaders <shader-replace> -Dxc <folder of dxc.exe> -Out <folder>
#   -Lists     created-pipelines.bin and created-shaders.bin, which a drive with the usual renderer writes down
#   -BaseMaker make-pack of Hustler AMD (tools\pack-base). Our translator refuses 52 programs, most of them trace rays; theirs makes them
#   -Maker     ours: cargo build --release -p hustler-pack
#   -FastMaths, -KillsGoOn   how our maker translates (LARP_AMD_FAST_FP, LARP_KILLS_GO_ON). Tuned on RX 6000 and on there; other cards keep the usual renderer's choices
#   -NotJoined               without the forms for joined draws
# Each step is left out if its result is there. SPDX-License-Identifier: GPL-3.0-or-later
param([Parameter(Mandatory)][string]$Lists, [Parameter(Mandatory)][ValidateSet('rdna2', 'rdna3', 'rdna4', 'nvidia', 'intel')][string]$Card, [Parameter(Mandatory)][string]$BaseMaker, [string]$BaseChoice = '', [Parameter(Mandatory)][string]$Maker,
    [Parameter(Mandatory)][string]$Shaders, [Parameter(Mandatory)][string]$Dxc, [Parameter(Mandatory)][string]$Out, [int]$Threads = [math]::Max(1, [Environment]::ProcessorCount - 2), [string]$FastMaths = '', [string]$KillsGoOn = '', [switch]$NotJoined)
$ErrorActionPreference = 'Stop'; $here = $PSScriptRoot; $utf8 = New-Object Text.UTF8Encoding $false
if (-not $BaseChoice) { $BaseChoice = Join-Path $here '..\..\..\tools\pack-base\amd-choice.txt' }
if (-not ('VodkaPack.Steps' -as [type])) { Add-Type -Path (Join-Path $here 'pack.cs') -ReferencedAssemblies System.Core }
[VodkaPack.Dxc]::Open($Dxc); [void][IO.Directory]::CreateDirectory($Out); $Out = (Resolve-Path -LiteralPath $Out).ProviderPath; $wide = Join-Path $Out 'wide-tiles'
$list = Join-Path $Lists 'created-shaders.bin'; if (-not (Test-Path -LiteralPath $list) -or (Get-Item -LiteralPath $list).Length -lt 150MB) { throw "$list is missing or not complete (about 197 MB): one drive with the usual renderer first" }

# Programs that spill registers into memory on RX 6000, and what cures them: another profile of our translator, fewer threads that do more each, or both, in this order
$fewer = @{ 'b33d65393cc79e79' = 'FewerThreads', 4; 'eeed82b877b44b5f' = 'FewerThreads', 4; '6832a9da15c2e584' = 'FewerThreadsRow', 2 }
$profiles = [ordered]@{ 'AggressiveRemat' = '6b82bc7d22016cb5', '6832a9da15c2e584'; 'NoFixedRemat' = 'bc1eb8310f9259e8', 'ce9bffef35f184db'; 'AggressiveSinkRemat' = , '1d434307d981352a' }
# Programs whose hand-written form was slower than the translated one in this renderer (RX 6800)
$plain = 'f22a76fcb967ee59,36f04a4ed0ad1d9b,940c2635dc1312f4,a25ed0e3d4d521ba,3592426e3e9142d8,b1317a69b11072be'
# The nine after PengVIn (ported\): what each binds in the pack it was written for (first 16 digits of the sha256), and extra options of dxc. A pack that binds one otherwise keeps its own
$pengvin = [ordered]@{
    '2809db6c31de483d' = , 'f88b55a11ffa98b2'; '2fe078146e7045ff' = , '10c9acd2181e2be1'; '5a51983c7d66607b' = , '1aa2036424a476cf'; '6d7fe7745ab9c6d8' = 'd19150412b3c0045', '-Gis', '-Qstrip_reflect', '-Qstrip_debug'; '940c2635dc1312f4' = , 'c82f61a027a25086'
    'a53a7977fe762268' = , '5525d83eeff7ff69'; 'b1317a69b11072be' = , 'f457e00fe101c5c3'; 'f22a76fcb967ee59' = , 'af85c44d68f6f482'; 'f607780aa8e502d0' = , '7e24a9a30e489305'
}
# Hair and soft shadows that move (12/31, looked at on an RX 6800 at 4K with FSR 4.1): the game takes a part of a pattern in each frame and leaves the mean to its console's upscaler.
# Changed by their shape, for every card; one that looks otherwise keeps its own. Stages: 0 quad masks, 2 pixel, 3 compute. The first four: a strand's dice go round evenly; which step each takes
$soft = @('b6df66af105d8b2d', 3, 'compute', (0, 2, 1, 3)), @('edc43d3e658a4b9d', 3, 'compute', (0, 2, 1, 3)), @('2d0cace65bc05bb2', 2, 'pixel', (, 3)), @('2d0cace65bc05bb2', 0, 'quad-mask-pixel', (, 3)),
    @('240cb516c1af0bc3', 3, 'compute'), @('1d44a723bdebbf27', 3, 'compute'), @('b4b0427232707598', 3, 'compute'), @('abd7a22106898c66', 3, 'compute')
# (written anew: the sun's shadows with nine turns, and the blur of hair along its strands; what each binds, as above)
$softWritten = @('191ecaed66eea3b1', 3, 'compute', 'cs_6_6', 'c4012f7202c4faf2'), @('3c0e984537499224', 2, 'pixel', 'ps_6_6', 'c4e85fcdb04144fa')
if (-not $FastMaths -and $Card -eq 'rdna2') { $FastMaths = '1' }; if (-not $KillsGoOn -and $Card -eq 'rdna2') { $KillsGoOn = 'all' }

# What the pack makers call the card. Intel's: they know no Arc; NVIDIA's form asks for groups of 32 lanes at the most, which is what an Arc has too
$kind = $(if ($Card -eq 'intel') { 'nvidia' } else { $Card })

function Step([int]$N, [string]$What, [string[]]$Results, [scriptblock]$Do) {
    if (-not ($Results | Where-Object { -not (Test-Path -LiteralPath $_) })) { "[$N of 7] ${What}: there already"; return }
    Write-Host "[$N of 7] $What ..."; $w = [Diagnostics.Stopwatch]::StartNew(); & $Do | ForEach-Object { "         $_" } | Tee-Object -Variable said | Out-Host; [IO.File]::AppendAllText((Join-Path $Out 'steps.log'), "[$N] $What`r`n$($said -join "`r`n")`r`n")
    $not = @($Results | Where-Object { -not (Test-Path -LiteralPath $_) }); if ($not) { throw "step $N did not make $($not -join ', '): $Out\steps.log and step-$N.log" }; Write-Host ('         {0:0.0} minutes' -f $w.Elapsed.TotalMinutes)
}
# A pack maker in a process of its own, with these switches alone
function Invoke-Maker([string]$Exe, [string]$Log, [Collections.IDictionary]$Switches, [string[]]$Arguments) {
    $i = New-Object Diagnostics.ProcessStartInfo $env:ComSpec, ('/d /s /c ""{0}" {1} > "{2}" 2>&1"' -f $Exe, (($Arguments | ForEach-Object { if ($_ -match '[\s,]') { "`"$_`"" } else { $_ } }) -join ' '), $Log); $i.UseShellExecute = $false; $i.CreateNoWindow = $true
    foreach ($k in @($i.EnvironmentVariables.Keys | Where-Object { $_ -like 'LARP_*' })) { $i.EnvironmentVariables.Remove($k) }; $i.EnvironmentVariables['RUST_LOG'] = 'warn'; foreach ($k in $Switches.Keys) { $i.EnvironmentVariables[$k] = "$($Switches[$k])" }
    $p = [Diagnostics.Process]::Start($i); $p.PriorityClass = (Get-Process -Id $PID).PriorityClass; $p.WaitForExit(); if ($p.ExitCode) { throw "$(Split-Path $Exe -Leaf) failed ($($p.ExitCode)): $Log" }; Get-Content -LiteralPath $Log | Where-Object { $_ -match '^\S+: \d+ failed|programs, \d+ MiB|chosen programs' }
}
$pack = Join-Path $Out 'render.pack'; $base = Join-Path $Out 'base.pack'; $how = [ordered]@{ MAKE_PACK_NOT_WRITTEN = $plain }; if ($FastMaths) { $how.LARP_AMD_FAST_FP = $FastMaths }; if ($KillsGoOn) { $how.LARP_KILLS_GO_ON = $KillsGoOn }; $strip = 'depth_of_field,vignette'
if (-not (Test-Path -LiteralPath $pack)) {
    Step 1 'all programs, by the pack maker of Hustler AMD' $base { Invoke-Maker $BaseMaker (Join-Path $Out 'step-1.log') $how ('--card', $kind, '--threads', $Threads, '--choice', $BaseChoice, $Lists, $base) }
    Step 2 'all that ours translates, over them' $pack { Invoke-Maker $Maker (Join-Path $Out 'step-2.log') $how ('--card', $kind, '--threads', $Threads, '--over', $base, '--choice', (Join-Path $here 'choice.txt'), '--written', $Shaders, '--without', $strip, $list, $pack) }
    foreach ($n in 'base.pack', 'base.pipelines') { Remove-Item -LiteralPath (Join-Path $Out $n) -ErrorAction SilentlyContinue }
}
$p = New-Object VodkaPack.Pack $pack
try {
    Step 3 'one layout of the tile list for all' (Join-Path $wide 'ffd9788ba9fec033.compute.bindings') { [VodkaPack.Steps]::WidenTiles($p, $wide) }
    if ($Card -eq 'rdna2') {
        $all = @($fewer.Keys) + @($profiles.Values | ForEach-Object { $_ }) | Sort-Object -Unique
        Step 4 "without registers in memory: $($all.Count) programs" @($all | ForEach-Object { Join-Path $wide "$_.compute.dxil" }) {
            $cured = Join-Path $Out 'cured'; $from = @{}
            foreach ($name in $profiles.Keys) {
                $f = Join-Path $cured $name; [void][IO.Directory]::CreateDirectory($f); $choice = Join-Path $cured "$name.txt"; [IO.File]::WriteAllText($choice, (($profiles[$name] | ForEach-Object { "$_ 3" }) -join "`n") + "`n", $utf8)
                $s = [ordered]@{ LARP_SHADER_PROFILES = "*=$name" }; foreach ($k in 'LARP_AMD_FAST_FP', 'LARP_KILLS_GO_ON') { if ($how[$k]) { $s[$k] = $how[$k] } }
                [void](Invoke-Maker $Maker (Join-Path $Out 'step-4.log') $s ('--card', $Card, '--threads', 2, '--wave', 64, '--over', $pack, '--choice', $choice, '--without', $strip, '--apart', $f, $list, (Join-Path $cured 'none.pack')))
                foreach ($h in $profiles[$name]) { $from[$h] = Join-Path $f "$h.compute" }
            }
            $made = @{}         # all of them first: half of these in the folder would be a mix nobody has measured
            foreach ($h in $all) {
                $row = $p.Find($h, 3); $code, $data = $(if ($from[$h]) { [IO.File]::ReadAllBytes("$($from[$h]).dxil"), [IO.File]::ReadAllBytes("$($from[$h]).bindings") } else { $p.Program($row), $p.Bindings($row) })
                if ($fewer[$h]) { $code = [VodkaPack.Steps]::($fewer[$h][0])($code, $fewer[$h][1]) }; $made[$h] = $code, $data
            }
            foreach ($h in $all) { [IO.File]::WriteAllBytes((Join-Path $wide "$h.compute.bindings"), $made[$h][1]); [IO.File]::WriteAllBytes((Join-Path $wide "$h.compute.dxil"), $made[$h][0]) }; "$($all.Count) made"
        }
    }
    $state = "$(& (Join-Path $here 'cards.ps1') state $Card)".Trim(); $trial = Join-Path $Out 'wide-tiles-pengvin'; $to = $(if ($state -eq 'in use') { $wide } elseif ($state -eq 'trial') { $trial })
    if ($to) {
        $mark = Join-Path $Out 'pengvin.txt'
        Step 5 "nine shorter programs, after PengVIn ($state)" $mark {
            if ($to -eq $trial) { [void][IO.Directory]::CreateDirectory($trial); Copy-Item "$wide\*" $trial -Force }; $did = @()
            foreach ($h in $pengvin.Keys) {
                $row = $p.Find($h, 3); if (-not $row) { "left out ${h}: not in the pack"; continue }; $b = $p.Bindings($row); if ([VodkaPack.Steps]::Sha($b).Substring(0, 16) -ne @($pengvin[$h])[0]) { "left out ${h}: this pack binds it in another way"; continue }
                $o = Join-Path $Out "$h.new"; $ErrorActionPreference = 'Continue'; $said = & (Join-Path $Dxc 'dxc.exe') -T cs_6_6 -E main -HV 2021 -Wno-conversion @(@($pengvin[$h]) | Select-Object -Skip 1) -Fo $o (Join-Path $here "ported\$h.compute.hlsl") 2>&1; $ErrorActionPreference = 'Stop'
                if ($LASTEXITCODE -or -not (Test-Path -LiteralPath $o)) { "left out ${h}: dxc refused it: $("$said".Split("`n")[0])"; continue }; [IO.File]::WriteAllBytes((Join-Path $to "$h.compute.bindings"), $b); Move-Item -LiteralPath $o (Join-Path $to "$h.compute.dxil") -Force; $did += $h
            }
            [IO.File]::WriteAllText($mark, "$state`: $($did -join ' ')`r`n", $utf8); "$($did.Count) made"
        }
    }
    Step 6 'hair and soft shadows that move' (Join-Path $Out 'soft.txt') {
        $to = @($wide, $(if ($state -eq 'trial') { $trial }) | Where-Object { $_ }); $did = @()
        foreach ($x in $soft) {
            $row = $p.Find($x[0], $x[1]); if (-not $row) { "left out $($x[0]) ($($x[2])): not in the pack"; continue }
            try { $code = $(if ($x.Count -gt 3) { [VodkaPack.Steps]::EvenDice($p.Program($row), [int[]]$x[3]) } else { [VodkaPack.Steps]::NineTurns($p.Program($row)) }) } catch { "left out $($x[0]) ($($x[2])): $($_.Exception.GetBaseException().Message)"; continue }
            foreach ($f in $to) { [IO.File]::WriteAllBytes((Join-Path $f "$($x[0]).$($x[2]).dxil"), $code) }; $did += "$($x[0]).$($x[2])"
        }
        foreach ($x in $softWritten) {
            $row = $p.Find($x[0], $x[1]); if (-not $row) { "left out $($x[0]): not in the pack"; continue }; $b = $p.Bindings($row); if ([VodkaPack.Steps]::Sha($b).Substring(0, 16) -ne $x[4]) { "left out $($x[0]): this pack binds it in another way"; continue }
            $o = Join-Path $Out "$($x[0]).new"; $ErrorActionPreference = 'Continue'; $said = & (Join-Path $Dxc 'dxc.exe') -T $x[3] -E main -HV 2021 -O3 -Wno-conversion -Qstrip_reflect -Qstrip_debug -I (Join-Path $here '..\..\..\shaders\replace') -Fo $o (Join-Path $here "ported\$($x[0]).$($x[2]).hlsl") 2>&1; $ErrorActionPreference = 'Stop'
            if ($LASTEXITCODE -or -not (Test-Path -LiteralPath $o)) { "left out $($x[0]): dxc refused it: $("$said".Split("`n")[0])"; continue }
            foreach ($f in $to) { Copy-Item -LiteralPath $o (Join-Path $f "$($x[0]).$($x[2]).dxil") -Force; [IO.File]::WriteAllBytes((Join-Path $f "$($x[0]).$($x[2]).bindings"), $b) }; Remove-Item -LiteralPath $o; $did += "$($x[0]).$($x[2])"
        }
        [IO.File]::WriteAllText((Join-Path $Out 'soft.txt'), "$($did -join ' ')`r`n", $utf8); "$($did.Count) of $($soft.Count + $softWritten.Count) made"
    }
    if ($kind -eq 'nvidia') { $w = @([VodkaPack.Steps]::TooWide($p, $wide)); if ($w) { throw "these programs ask for 64 lanes, which this card does not have: $($w -join ' ')" }; '         no program asks for more than 32 lanes' }
    if (-not $NotJoined) {
        $runs, $pixels, $reads = 'render.runs', 'render.pixels', 'render.reads' | ForEach-Object { Join-Path $Out $_ }
        Step 7 'the forms for joined draws, and what their pixel programs read' ($runs, $pixels, $reads) { [VodkaPack.Steps]::JoinDraws($p, $runs, $pixels, $Threads); [VodkaPack.Steps]::TableReads($p, $reads, $Threads) }
    }
} finally { $p.Close() }
