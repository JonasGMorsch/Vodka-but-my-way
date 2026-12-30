# VIctory Bogdy V3.2 DELUXE against ours (read 2026-12-28, 18:16 to 18:30)

- Source: `runners\bogdy\engine-3.2-deluxe` (tag v3.2.0-deluxe, ef1deb4), mirror `runners\bogdy-live.git` (git.gtahub.st). Their own site git.victorybogdy.com now leads to a Discord invitation for git, API and pages: contact goes through there (the owner's to do).
- It is **Darner with Hustler's renderer** (`native/crates/bogdy-pc` = our `hustler-pc`): files can be compared one by one. GPL-3.0-or-later, credit in each port.
- Their numbers (RX 9060 XT, 1440p, FSR 4 ultra quality, 9 places): 3.1.1 28.0 fps / 16.5 GB RAM; DELUXE 36.6 / 10.7. RX 6000 not tested by them. How they count RAM is not said: not to be put beside ours.
- Shader replacements: 93 theirs, 98 ours, none only theirs. Nothing against spills.

| # | What | State |
|---|---|---|
| 1 | RX 6000: at most 4 ray structures built beside each other, instances never updated in place ("cards are lost in long rows of them") | written, branch `work/bogdy-ports`, `LARP_PC_RAYS_CAREFUL=0`, `LARP_PC_RAYS_AT_ONCE`; no cost seen standing still, **but at scene changes: 1% low 17.9 fps with 4, 22.5 with 16, which is ours now**. Our older renderer has the rule. Not proven to be the cause of our losses of 12/27 |
| 2 | Upload job runs past its empty list (10 bytes at +0x53FEB7B; a mistake of the game's own) | written; bytes checked against our image |
| 3 | Picture drawn in steps of 8: 1080 rows for 2160, not 1088 (the owner's idea, too) | in, seen in the game: clean at the bottom, the owner finds it sharper |
| 4 | Reading threads above normal while they read | written, `LARP_PC_READS_RANK=0` |
| 5 | Shared heap in pieces of 16 MiB | written (`system/memory.rs`); watch "blocks in two pieces of it" (was 2) |
| 6 | Plain file handles, neighbouring reads joined (412 -> 580 MB/s, theirs) | in v8i (77ca608c): 310 -> 690 MB/s beside a busy processor, slowest hundredth 8 -> 0.45 ms, off the game; `LARP_PC_READS_TOGETHER=0` |
| 7 | A texture somebody waits for goes first, lists of 16 MiB (ours 64) | written, `LARP_PC_WAITED_FIRST=0`, `LARP_PC_FILES_AT_ONCE_MIB`; ours besides: `LARP_PC_NEW_MIB` (off) |
| 8 | Record guard, batch list guard (5,500 entries), pool of render targets 4 GiB | looked at 12/28: the programs that fade and the wait for windows far away are in ours; our pool of constants (14 MiB more, theirs 46) took 12.4 at the most |
| 9 | Leaf shapes in traced sun shadows (`sun_uv_alpha`, 20 programs), leaves at night (`light_nearby`) | to do, one pack |
| 10 | FSR generation's depth; textures loaded for the screen's size (`finer.rs`); fog and water filters | to do, after pictures |
| 11 | Try by switch: `LARP_ANISO_ALL=1`, `LARP_SUBRENDER_BOOST_PRIORITY=highest` | to do |
