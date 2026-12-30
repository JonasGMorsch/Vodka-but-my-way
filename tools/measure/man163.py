base = r'@WORK@\to-team\r163-vram-20261129'
open(base + r'\logs\prison_medians.txt', 'w', encoding='utf-8').write(
"""prison medians (~4400-4450 draws, n=34), from scripts/timeline_json.py:
run156: fps 18.5 ms 54.0 prep 40.7 copies 14.9 tex 2.1 gpu-wait 6.4 cb 4.8 dead 2.2 draws 4436.0
run161: fps 18.8 ms 53.3 prep 40.5 copies 15.2 tex 2.0 gpu-wait 5.8 cb 4.8 dead 2.0 draws 4446.5
run162: fps 18.4 ms 54.4 prep 39.8 copies 14.3 tex 2.1 gpu-wait 6.5 cb 4.8 dead 3.5 draws 4406.5
run163: fps 18.2 ms 55.0 prep 39.5 copies 14.4 tex 2.1 gpu-wait 7.2 cb 4.8 dead 3.6 draws 4429.5
""")
man = """# R163 — one-sided write-combined buffers, lowest shared memory (2026-11-29)

This is GTA6 Xbox build `@GAME@` on VIctory (AMD-BR private fork).

Test box:
- RX 6800 (RDNA2, 16 GB) with **Resizable BAR / SAM on**
- Xeon E5-2696 v3 (18 cores / 36 threads), 64 GB RAM
- Windows 11, High Performance power plan

R163 follows the R162 QA pack and holds its fps class. Write-combined title buffers (>=1 MiB) now keep ONE side in ReBAR card memory instead of a PC side plus a card side, so shared GPU memory falls again.

## Result

Prison scene, same spot (~4400 draws per frame). Each run's figures are the median of 34 frame samples.

| | R161 (older QA) | R162 (last QA) | **R163 (this build)** |
|---|---|---|---|
| fps | 18.8 | 18.4 | **18.2** |
| frame ms | 53.3 | 54.4 | 55.0 |
| prep ms | 40.5 | 39.8 | 39.5 |
| GPU wait ms | 5.8 | 6.5 | 7.2 |
| **shared GPU memory (Task Manager)** | 6.6 GB | 4.6 GB | **3.9 GB** |
| dedicated GPU memory | 13.3 GB | 14.0 GB | ~14.0 GB |
| WC buffers one-sided in ReBAR | — | — | **16+ buffers, 170 MB+** |
| staging blocks | 0.9 GB | 0.4 GB | **0.4 GB** |

- There was no device removal and no crash over the run.
- fps -0.2 vs R162 is inside the box's noise; the point of this build is memory, which it moves.

## What changed vs R162

The binary has one new setting, **`VICTORY_WC_BAR=1`**:
- Write-combined title buffers of 1 MiB and up get their host copy in card memory the CPU maps (ReBAR), instead of a PC-memory side plus a card side.
- Default is off (old two-sided behaviour); R163 turns it on.

The other settings are the R162 env: `WINDOWS_BAR_MB=6144`, `POOL_SMALL=1`, `WINDOWS_BAR_PERCENT=90`, THIN, RELAY, and so on.

## Contents

- `bin\\victory.exe`: the exact binary that ran R163.
- `play_r163.ps1`: a standalone launcher with the full R163 env. **Edit `$GameDir` and `$DataDir` at the top.** Logs go next to the script as `qa-<time>.err/.out`.
- `scripts\\launch_r163.ps1`: the lab launcher, for reference.
- `logs\\run163.*`: the frame log, per-thread CPU, GPU engines and memory samples.
- `logs\\run162-previous-qa.err`: the R162 log, for comparison.
- `logs\\prison_medians.txt` and `logs\\timeline_r156_r161_r162_r163.json`: the numbers above, plus per-frame data.

## How to test

1. Use a LOCAL copy of the game. Run only one VIctory process at a time.
2. **Disconnect any real gamepad.** `VICTORY_KEYS` presses Enter through the menus on a timer, and a real pad disables it. You can also advance the menus by hand.
3. Turn Resizable BAR / SAM on if the board has it. Without it the windows stay in shared memory, as in older builds.
4. Run `play_r163.ps1`. The first run builds the shader cache in `.\\cache` and loads slower.
5. Report the following:
   - fps in prison
   - Task Manager **Dedicated / Shared GPU memory** in prison
   - any device removed error (`0x887A0005` / `0x887A0006`)
   - visual issues

## Watch for

- **Textures loading late or blurry, or the VRAM running full.** Dedicated sits near the budget on a 16 GB card. If it pages, try `VICTORY_WINDOWS_BAR_PERCENT=85` or `80`.
- **Black walls or missing small textures** come from the small-texture pool. Retry with `VICTORY_POOL_SMALL=0`.
- **Flicker or garbage on surfaces** comes from the windows in VRAM. Retry with `VICTORY_WINDOWS_BAR_MB` removed.
- Also check the older issues: purple or magenta surfaces, and white eyes.

## Known

- On RX 6750 XT, `VICTORY_INPLACE=2` killed the device in older tests. If the game dies early there, retry with `VICTORY_INPLACE=1`.
- There is no frame generation: these are real rendered frames.
"""
open(base + r'\MANIFEST.md', 'w', encoding='utf-8').write(man)
print('manifest written')
