# The tools

Everything we wrote to look into frames, traces, shaders and packs, as it was used. [INDEX.md](INDEX.md) lists all with one line each. **The improvement loop is not here:** it is in [`scripts/improve`](../scripts/improve), made for other people's PCs, and most need nothing else. These are the workbench behind it: rough, for people and agents who want to go deeper.

## Before you use one

```powershell
.\tools\set-paths.ps1 -Work <folder for builds, logs and results> -Game <the game> -Data <vodka's data folder>
```

The tools name the folders of one PC. This writes yours in the place of `@WORK@`, `@GAME@`, `@DATA@` and `@HOME@`. Do not commit that. Then **read a tool before you run it**, above all `.ps1` files that start the game: many were made for one test, with builds and folders that you do not have. Most Python tools only read files. They want Python 3.11, some NumPy or Pillow; scripts in `.sh` run in Git Bash.

## Begin with these

| Question | Tool |
|---|---|
| Is somebody at the PC? | `measure/who_is_here.ps1` |
| Run something at the lowest priority, on the last cores | `measure/polite.py`, `measure/lastcore.py` |
| End a step that takes longer than it should | `measure/guard.py` |
| What did the long frame wait for? | `scripts/improve/loop.ps1 trace` first; then `measure/critical_path.py`, `measure/blocked_by.py`, `measure/chain_where.py` |
| Which jobs are the largest? | `measure/big_jobs.py` |
| Is a new way of handing work over worth building? | `measure/list_play.py`: plays measured lists through both ways |
| Is the rewritten function the same, and faster? | `measure/bindbench.sh` |
| What is in one frame of the card, list by list? | `frame/perlist.py`, `frame/seq.py` |
| Which commands share data, so one has to wait? | `frame/collide.py`, `frame/why.py`; what a shader may write: `frame/slots_written.py` |
| How short could the frame be? What could run beside what? | `frame/critical.py`, `frame/twolanes.py`, `frame/beside_shadows.py` |
| **Is a new order of the frame right?** | `frame/same_data.py`: the check that counts |
| Fly with frames written down and check them | `frame/fly_check.sh` |
| Turn a switch on and off while standing, and read what it brought | `frame/live-turns.ps1`, `measure/turns_read.py`; pictures of both: `frame/shots_pair.py` |
| Where does the card stand still? | `measure/gpu_gaps.py`, `measure/holes_async.py` |
| Join draws, give pixel programs their rows | `scripts/improve/direct/make-pack.ps1`, step 6, with `pack.cs` (the ones to use) |
| Add missing programs to a pack | `packs/add_programs.py` |
| Take another form of a program into a pack | `measure/splice_pack.py` |

What to do with the answers: [GPU-FRAME.md](../docs/my-way/GPU-FRAME.md), [SHADERS.md](../docs/my-way/SHADERS.md), [CPU.md](../docs/my-way/CPU.md).

What they make from your game (packs, written-down frames, shader files, captures) stays on your PC.

Some tools want `@WORK@/victory-cache/shader-names.txt`, a list of hashes and names of the game's shaders. It is not here, because it was read out of the game. One line is `<hash of 16 hex digits> <group size, 8x8x1> <name>`; an empty file will do for most tools, which then show hashes.
