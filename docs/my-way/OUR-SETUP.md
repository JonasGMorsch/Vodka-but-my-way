# Our setup: play and measure like this

**Everything we say about this fork was seen and measured under the conditions on this page.** With other ones you test something else. This happened: a careful report from an RX 7900 XTX measured the translating renderer, because our scripts took that one without a word. They no longer do.

## In short

| | Ours | Not ours |
|---|---|---|
| **Renderer** | the **Radeon native renderer** (`LARP_DIRECT=1` and a [pack](../improvement-loop/RADEON-NATIVE.md)), on [every card that can run it](../improvement-loop/RADEON-NATIVE.md#which-card), not on Radeon alone | the usual renderer, which translates the console's command lists |
| **Upscaler** | **FSR 4.1**, mode **performance** | the game's own, FSR 3.1, quality modes |
| **Frame generation** | **XeSS, 2x**, on a queue of its own, evenly paced | FSR's |
| **Output** | 3840x2160, so about 1920x1080 is drawn | 2560x1440 at performance draws 1280x720 |
| **Build** | [play/build.ps1](../../play/build.ps1): fat LTO, **clang** for the C and C++ parts, for this processor | a build without clang, a quick or a debug build |
| **Console profile** | Series X | Series S |
| **Switches** | [play/switches.json](../../play/switches.json), `both` and `native` | none |
| **Picture settings** | [play/settings.ini](../../play/settings.ini) | your own |
| **Route in the loop** | `lap-day`, 45 s through the densest streets | `lap-night` |

**Why XeSS for the generated pictures and FSR for the upscaling?** FSR's frame generation leaves a trail behind cars at speed; XeSS's does not. The owner saw that in play, on an RX 6800; it is an observation, not a measurement. FSR 4.1 looked best to us of the upscalers this card can run.

**Why 4K performance, also on a smaller screen?** FSR 4.1 was at its best there: thin things like hair were clean at exactly half the width and height, and grainy at sizes beside it.

## Get it

**First the shader files,** on a Radeon RX 6000, a GeForce RTX 30, an Arc A or newer: `play\make-native.ps1`, once. It makes them from your own game, for your card, and says whether they are the same as ours. [More](../improvement-loop/RADEON-NATIVE.md).

**To play:** the scripts in [play/](../../play/README.md) set the switches. For the picture:

```powershell
cd play
.\manual.ps1 -Picture ours      # FSR performance, XeSS 2x and the rest into your settings file; -Picture before puts yours back
```

`manual.ps1` starts the native renderer. On a card that can run it, but without a pack, it stops and says how to make one; `-Usual` starts the other renderer on purpose. Each start lists the picture settings that are not as ours.

**To measure:**

```powershell
.\scripts\improve\loop.ps1 setup -Pack <your pack>
.\scripts\improve\loop.ps1 check
```

That sets renderer, switches, picture, output size and route as above. The line `conditions` of `check` says **as ours**, or names each difference. `-Usual`, `-MyPicture` and `-Resolution` choose something else on purpose; the line then says so, and so should your report.

## The clock is yours

**Let your processor run at its full speed.** That is the default, and it shows what your PC can do. But know this: **with a free clock, equal runs differ more.** Modern processors may draw far more power than they are made for, but only for a time window; after that, or when they get warm, the clock falls. Graphics cards and laptops behave alike. On our PC the clock moved by 9% *within one lap*, and most of our gains are about 1%. So with a free clock:

- run `loop.ps1 noise` first. Nothing smaller than its number is a result;
- fly more laps, by turns (the loop does that), and let the PC warm up: the first start does not count;
- look at the column *processor GHz*. The loop warns when the two sides had different clocks;
- to prove a **small** gain, hold the clock for that test: `setup -Clock fixed` turns the turbo off while the loop flies and back on afterwards.

**Our published numbers are with the clock held at 2.30 GHz**, on a Xeon E5-2696 v3 (18 cores, 36 threads) with 64 GB and an RX 6800. That is slower than we play. Your fps will be other ones for that reason alone: compare **two settings on your PC**, not your PC with ours.

## Where our setup may not fit

- **RX 7000 and 9000: nobody has run the native renderer there yet, as far as we know.** We still want you to begin with it, because that is what is worth knowing. Save first: on our RX 6800 it lost the graphics card six times on 27 December, before one cause was closed.
- **Fewer threads or less RAM.** Measure our set first, so that there is something to compare, then tune: `LARP_THIN_THREADS=12` is for 24 threads and more, and `LARP_INFLATE_CACHE_MB=2048` made the lows worse on a PC with 32 GB (usual renderer). [FLAGS.md](../improvement-loop/FLAGS.md) has the rest.
- **GeForce RTX 30 and newer, Intel Arc: the native renderer too.** The aim is that everybody gets it. `make-native.ps1` makes the files for these cards as well; nobody has played with ours there yet, so save first and tell us, also when it fails. Keep FSR performance and XeSS 2x for the first run, so that it can be compared; which version of FSR the card gets stands in the log. This renderer has no DLSS here yet. (The trail behind cars was seen on a Radeon.)
- **RX 5000 and older, RTX 20, GTX:** the native renderer asks for something these do not have ([what](../improvement-loop/RADEON-NATIVE.md#which-card)). Until somebody finds a way around it: the usual renderer, with our picture settings and output size, so that the rest is alike.

## For agents

1. Build with `play\build.ps1`, never around clang ([AGENTS.md](../../AGENTS.md)).
1. Run `loop.ps1 check` and read the lines `renderer` and `conditions` **before** the first flight. On a card that can run the native one, `usual renderer` means that you are about to measure the wrong thing: make the pack first: `play\make-native.ps1 -Show` says what is missing for it.
2. Name the renderer in every table and every sentence with a number. "35 fps" alone says nothing.
3. Switches such as `LARP_DEFER_LISTS` and `LARP_TILE_QUEUE` tune the usual renderer's way of translating. A result with them there says nothing about the native one.
4. Never change the person's own settings file without their yes. The loop has its own copy.
