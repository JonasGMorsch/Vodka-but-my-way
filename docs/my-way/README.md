# The knowledge base

What we know about making this fast, by topic. Each page says how to do it, what it brought in numbers, **what failed**, and where the code, the switch or the tool is. Nothing here was measured on another PC than ours unless it says so.

## In which order

0. **[OUR-SETUP.md](OUR-SETUP.md): the conditions all of this was measured under.** Set them first.
1. [LESSONS.md](LESSONS.md): ten minutes that save days.
2. [BUILD.md](BUILD.md): a build that can be compared with ours.
3. [The loop](../improvement-loop/AGENT-GUIDE.md): `setup`, `noise`. Now you can measure.
4. **Find your limit, then take that page.** The loop's second table says it:

| It says | The limit is | Read |
|---|---|---|
| drawing queue near 100%, processor's busiest thread well below | the card | [GPU-FRAME.md](GPU-FRAME.md), then [SHADERS.md](SHADERS.md) |
| drawing queue well below 100% | the processor, or a wait | [WAIT-CHAIN.md](../improvement-loop/WAIT-CHAIN.md), then [CPU.md](CPU.md) |
| single long frames, good average | loading, memory or a lock | [WAIT-CHAIN.md](../improvement-loop/WAIT-CHAIN.md), then [MEMORY.md](MEMORY.md) |
| card memory full, or RAM short | memory | [MEMORY.md](MEMORY.md) |
| things missing in the picture and `a pipeline that will not draw` in the log | a program the pack does not have | [SHADERS.md](SHADERS.md), missing programs |

5. [SWITCHES.md](../improvement-loop/SWITCHES.md) and [FINDINGS.md](../improvement-loop/FINDINGS.md) before every new idea: it may be there already, with its result.
6. [CONTRIBUTE-BACK.md](CONTRIBUTE-BACK.md) when you have something.

[RESULTS.md](RESULTS.md) has all before-and-after numbers. [SOUND.md](SOUND.md) is a topic of its own. [../history](../history/README.md) is the raw material: search it, do not read it from top to bottom.

## Open jobs, by what we would do first

| Job | Needs | Why |
|---|---|---|
| **The native renderer on RX 7000 and 9000, on RTX 30 and newer, on Intel Arc** | such a card | the aim is that everybody gets it. The files can be made for all of them (`play\make-native.ps1`), nobody has reported a run |
| **The native renderer without Resizable BAR** (RTX 20) and without mesh shaders or DXR 1.1 (RX 5000, GTX) | patience, such a card | what still shuts these cards out: [which card](../improvement-loop/RADEON-NATIVE.md#which-card) |
| Run the loop on an **Intel Arc** card | an Arc card | nobody ever did; most to find |
| Run the loop on an **RTX**; is async compute worth it there? | an RTX card | the processor work should help at once, the queue work is unknown |
| Register choices for **RDNA 3 and 4** | RX 7000 or 9000 | the tools are there ([shader-register-pressure](../development/shader-register-pressure.md)), the card is missing |
| 16 GB of RAM, 6 to 8 cores, 8 GB cards | such a PC | our defaults come from 64 GB, 36 threads and 16 GB |
| More of the lighting beside the drawing | RDNA 2, patience | what is left of the order of the frame: [GPU-FRAME.md](GPU-FRAME.md) |
