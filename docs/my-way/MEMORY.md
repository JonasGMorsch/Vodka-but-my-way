# Memory: RAM, the card's memory, and what travels between them

Research notes. Test PC: 64 GB DDR4-2133, Radeon RX 6800 with 16 GB, PCIe 3, Windows. All dates are 2026.
"fps" are real frames. "Usual renderer" and "Radeon native renderer" are explained in [CPU.md](CPU.md).
All switches with their defaults: [SWITCHES.md](../improvement-loop/SWITCHES.md). Scripts: [`tools/measure/`](../../tools/measure).

## 1. Count the whole PC, not the program

**We believed for weeks that we use less RAM than the official build. That was wrong.** Corrected on 28 Dec.

Task Manager and the in-game panel count the "working set". It leaves out memory in **large pages** (pieces of 2 MiB instead of 4 KiB). Our build
keeps a 6 GB block and 2.3 GB of the game's heaps in large pages. So the panel showed less while the PC had less free.

| Build, 4K, day route, 3 laps, 28 Dec | RAM the PC lost by starting it (±0.5 GB) |
|---|---|
| official 1.1.3 | 17.2 GB |
| this work, usual renderer | 20.7 GB |
| this work, Radeon native renderer | 19.6 GB |

The panel said 13.9 against 8.6 GB for the same runs.

**How to count:** free RAM of the whole PC before the start, and again in the world, nothing else open. The difference is the truth.
`ram_drives.py` does it over drives. Then look inside:

| Script | What it tells |
|---|---|
| `memmap.py` | every block of the process by kind and size |
| `memempty.py` | blocks that were asked for but never written |
| `block_used.ps1` | how much of the large block the game ever wrote |

Two more traps:

- **The card's memory can look like RAM.** 28 Dec: 17.9 GB seemed to be in RAM, but 4.4 GB of it was the card's memory seen through the bus. Reading one page
  took 219 us there and 9 us in real RAM: that is how to tell. Really in RAM: about 13.1 GB.
- **"RAM use falls while I play"** (7.8 to 3.5 GB) was not the game giving memory back. Windows moved pages out, 2.1 GB of them into its
  compressed store; the promised memory stayed at 24.6 GB (28 Dec). Who asks Windows for it is not known.

Laps of later builds (28 and 29 Dec, 4K, native renderer, large block of 1,024 MB) show 13.7 to 14.3 GB.

## 2. Large pages: `LARP_LARGE_HEAP_MB`

One block in 2 MiB pages, taken once at the start and given to our memory allocator (`large_heap()` in `apps/larp/src/main.rs`). At most 16,384 MB. If Windows
cannot give so much, it asks for half, and so on. It needs the Windows right "Lock pages in memory".

| Setting | Renderer | fps | CPU ms | RAM added |
|---|---|---|---|---|
| none | native, 28 Dec | 34.3 | 384 | 14.5 GB |
| 1,024 | native | 34.5 | 372 | 15.0 GB |
| 6,144 | native | 34.4 | 379 to 382 | 19.8 to 19.9 GB |
| none | usual, 25 Dec | 34.6 | 565 | not measured |
| 6,144 | usual | 34.9 | 557 | not measured |

With the native renderer only 685 of the 6,144 MB were ever written. **Use 1,024 with the native renderer.** With 16 GB of RAM use none.

- The game's own heaps in large pages: `LARP_LARGE_TITLE_HEAPS`. Without any large pages at all: 32.2 against 33.6 fps, 594 against 580 CPU ms.
- **Program code in large pages is slower:** 2 fps less. This processor keeps only 8 such pages of code in its fastest table. Data only
  (`LARP_LARGE_CODE_PAGES=data`, the default) gave 38.0 against 37.8 fps. Newer processors: not measured.
- The allocator's own switch for large pages caused freezes of 4.3 and 1.9 seconds. Do not use it.

## 3. The store of unpacked files: `LARP_INFLATE_CACHE_MB`

The game reads packed files again and again. We keep unpacked pieces in RAM (`crates/larp-hle/src/modules/dstorage/inflate_cache.rs`).

| RAM of the PC | Default |
|---|---|
| 48 GB or more | 2,048 MB |
| 24 GB or more | 512 MB |
| 15 GB or more | 192 MB |
| less | 0 (off) |

The default was once 12,288 MB from 48 GB on. That made the PC lose 28 GB and helped little:

| Store | fps | 1% low | RAM added | Date |
|---|---|---|---|---|
| 2 GB | 35.5 | 17.5 | 20.4 GB | 28 Dec, 1440p day |
| 12 GB | 35.5 | 18.1 | 26.2 GB | same |
| 2 GB | 37.6 | frames over 50 ms: 3.0 | about 10 GB less | 25 Dec, 720p |
| 12 GB | 37.2 | frames over 50 ms: 7.3 | | same |

At times Windows moves pages about for 3 to 16 seconds and the game drops from 33 to 36 fps down to 29 to 32. This happened mostly when free RAM ran out, once with 12 GB free. A store that is too large costs more than it gives.

**On the SSD:** `LARP_DSTORAGE_STORE_ZLIB=1` keeps unpacked pieces on the disk. CPU 445 down to 419 to 432 ms a frame (24 Dec). (A first note of that morning said
"no gain"; it was corrected.) It takes about 15 GB of disk and was tested only on one route driven again and again. `LARP_DSTORAGE_ZLIB_CAP_MB` limits it.

## 4. Streaming

`LARP_READ_LOG=<file>` writes every read; `reads.py` and `lives.py` show them. 26 Dec, driving through the city: the game put 452 MB a second into memory, and **55% of
it had been read before** in the same drive.

- **Keep things a little longer** (`LARP_LINGER_S`, 8 seconds; `title_opt/linger.rs`): the game threw objects away and loaded them again a moment later. 296 down to 148 MB a second handed
  out, about 6 ms of CPU a frame less. The time shrinks to 0 when the pool or the card gets full.
- **Check a file once** (`LARP_STORE_CHECK_ONCE`). Together with the change above: CPU 487 to 463 ms (26 Dec).
- Neighbouring reads are joined and plain file handles are used (`LARP_PC_READS_TOGETHER`, native renderer): 8 readers beside 36 busy threads got 310 MB a second before and 690 after;
  with nobody busy 800 and 1,080. Measured off the game, 28 Dec.
- 8, 12 and 20 file threads (`LARP_DSTORAGE_WORKERS`) were level.
- zlib built with clang unpacks 2 to 4% faster (12% beside a busy neighbour thread), see [BUILD.md](BUILD.md).

What did nothing: larger texture budgets (`LARP_STREAM_CATEGORIES=200`; textures used 776 of 1,855 MiB, so nothing was full) and a larger budget for traffic (`LARP_TRAFFIC_MB=1500`).

**Unpacking on the graphics card** (DirectStorage's own way) was only calculated, not built: unpacking is 1.3 of about 390 ms of CPU a frame, and the game's files are packed in formats
(zlib, console textures) that the card's unpackers do not read.

## 5. The card's memory

At 4K the game takes 14 to 15 of our 16 GB. When it does not fit, Windows moves blocks out over the bus and you get hitches of 0.5 to 2.6 seconds (seen 7 Dec with an older build).

The Radeon native renderer sizes its stores by the card (`crates/hustler-pc`, `by_card.rs`). MiB:

| Card | Textures kept though nobody shows them | Pool made ahead | Targets made ahead | Stop making ahead below |
|---|---|---|---|---|
| 8 GB | 256 | 128 | 48 | 768 |
| 12 GB | 512 | 256 | 96 | 1,280 |
| 16 GB | 1,536 | 512 | 160 | 1,792 |
| 24 GB | 5,120 | 1,024 | 256 | 2,560 |

Between them it draws a straight line. `LARP_PC_BY_CARD=0` goes back to one number for all.

**Only the 16 GB row was measured.** The others are calculated. If you have 8, 12 or 24 GB, your report is worth more than ours:
card, resolution, memory used, 1% low, frames over 50 ms, with and without `LARP_PC_BY_CARD=0`.

- `LARP_ALIAS_SHARE=1` lets resources share memory as on the console. On our 16 GB card it took 352 to 448 MB *more* and 0.6 fps. It may help on 8 GB: not measured.
- `LARP_RESIDENCY_PRIORITY` tells Windows what to move out last (usual renderer).
- With the native renderer, memory is asked for in pieces of 16 MiB when needed (`LARP_PC_HEAP_AHEAD=0`): 1% low 24.0 to 25.8, RAM 20.4 to 19.6 GB (28 Dec).
- Memory the card never needed costs nothing until it is written: of one 564 MiB heap only 16 MiB ever were.

## 6. Shared memory

Task Manager's "shared GPU memory" was 1,588 MiB: 1,301 MiB of it are the game's own heaps that the card reads in place, 100 MiB the frames' data, 64 rows of textures, about 120 the driver's.
**This is not waste.** Moving the heaps to the card would mean copying them each time the game writes.

One thing to watch: the block for a frame's data must grow by whole 2 MiB. When it did not, *all* of it landed in ordinary memory and the card needed 29.2 in place of 27.6 ms (28 Dec).

## 7. What is copied to the card in each frame

The console has one memory for both. On a PC every changed byte must travel. Most of what the game "writes" is the same as before.

| Copy | Before | After | Switch |
|---|---|---|---|
| usual renderer: heap uploads | 35 MB | 12 MB | `LARP_HEAP_UNCHANGED` |
| usual renderer: objects | 15.7 MB | 0.58 MB | `LARP_OBJECT_CHANGED` |
| usual renderer: whole copy queue | about 68 MB | about 24 MB | the two above and `LARP_TRANSIENT_USED` |
| native: the frame's data | 17 MB | 5.2 MB | `LARP_PC_KNOWN_FRAMES` |
| native: buffers | 23.5 MiB | 18.7 of them were there already | `LARP_PC_KNOWN_BUFFERS` |
| native: counted lists | 7.5 MiB | 0.34 MiB | `LARP_PC_COUNTED_LISTS` |

What it gave: usual renderer at 720p 37.8 to 38.8 fps, at 4K 30.0 to 30.4 (24 Dec). Native: 36.9 to 37.8 fps and 406 to 387 CPU ms for the frame's data, then 37.7 to 38.2 for the buffers.
The native renderer sent about 18 to 20 MiB a frame on 28 Dec (a note one hour earlier said 29; that was corrected), and less since.

**How it works:** for each piece of 256 bytes we keep a mark (a 64-bit checksum). Same mark = same content = no copy. Making marks for 9.4 MB takes 0.80 ms; comparing the bytes took 1.48.

**How to be sure:** `LARP_PC_KNOWN_CHECK=1` reads back and compares. 0 of 1.68 million pieces differed. `LARP_PC_SENT_CENSUS` with `census_read.py` shows who sends what.

**The bug to expect:** flicker. If the *card* writes into such a buffer, the mark is old and must be forgotten.

Do not try again without a new reason: letting the processor write straight into the card's memory (`LARP_HEAP_DIRECT`, `LARP_OBJECT_DIRECT`) was slower on PCIe 3; `LARP_PC_IN_PLACE` gave nothing.
On PCIe 4 or 5: not measured. Fewer barriers around small copies: 215 to 230 against 212 to 223 ns each, nothing.

## 8. Give memory back at the right time

Rule: **never in the middle of handing work to the card. One batch, while the card works.**

Giving memory back makes Windows interrupt every core to clear its tables. In the middle of the submission this lands on the frame's chain. Three small savings once looked like "no gain":
the trace showed 2 ms saved and 5 ms of new interrupts.

- Our first explanation for the slow seconds of section 3 was the allocator giving back pages after 200 ms. **Wrong:** 10 seconds in its place changed nothing.
- Making memory is dear too: 4.5 ms for a heap of 32 MiB, about 48 us for each stretch of a tiled texture. Make it in the menu (`LARP_UPLOAD_READY_MB`) or beside the drawing (`LARP_TILE_QUEUE=1`).

## 9. For PCs with 16 GB of RAM

**Never measured by us.** What we would try first, in this order:

```
LARP_LARGE_HEAP_MB=0
LARP_INFLATE_CACHE_MB=192
LARP_UPLOAD_READY_MB=0
LARP_XMA_CACHE_MB=64
LARP_LINGER_S=0
```

Then put back one at a time and look at frames over 50 ms.

## 10. Open ideas (estimates, not measured)

- The streamed pool of the native renderer holds 2.4 GB in RAM; about 1.75 GB of it are copies of things the card has already. If they could be dropped safely, that is the largest saving left.
- 928 of 1,536 MiB of one shared heap were never written (28 Dec). Smaller first sizes could save address space and start time, hardly RAM.
- A store for unpacked files that chooses by "how often read again" instead of "last read" could do with less than 2 GB.
