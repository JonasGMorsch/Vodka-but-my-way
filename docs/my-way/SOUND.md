# Sound: what it costs and how it got cheaper

Research notes. Test PC: Xeon E5-2696 v3 (18 cores, 36 threads), RX 6800. All dates are 2026. Terms are explained in [CPU.md](CPU.md).

## 1. Why sound matters at all

The console has special hardware for sound. On a PC the processor does this work. The game's sound thread has a deadline: when it is late, you hear crackling.
When it is on time, **faster sound gives no fps**: nobody waits for it (checked in a trace of the waits, 25 Dec). What it gives is less CPU time and power, and no
crackling on slower processors.

| What | Share | Date |
|---|---|---|
| all sound | 17.8 ms of CPU a frame | 26 Dec |
| another trace, in detail | 16.7 ms: 10.8 Opus, 3.1 reverb, 1.5 filters, 1.3 the rest | 26 Dec |
| all sound | 14 of 354 ms | 29 Dec, 4K, native renderer |

`sound_cost.py` (in [`tools/measure/`](../../tools/measure)) reads these numbers from a trace.

Two words:

- **Opus** and **XMA**: two formats in which the game's sounds are packed.
- **Reverb** (convolution): the echo of a room, made by multiplying the sound with a recorded echo.

## 2. Off the game's sound thread: `LARP_AUDIO_ASYNC`

On the console, unpacking Opus and making reverb run beside the processor. Here they ran inside the game's call, on its most urgent thread.
Now threads of ours do both. The game already knows the answer "not ready yet", so it sees the same results in the same order.

- Files: `crates/larp-hle/src/modules/apu.rs` (Opus), `dsp.rs` (reverb), `apu/workers.rs` (how many threads).
- On by default. `LARP_AUDIO_ASYNC=0` goes back.
- Threads for Opus: a quarter of the processor's threads, 1 to 4. For reverb: an eighth of the cores, 1 to 2. `LARP_AUDIO_LOGICAL_CAP` makes it count fewer.
- `LARP_AUDIO_TIMING=1` writes times to the log.
- Older notes and private builds had two switches with other names. There is only this one now.

| PC | The game's sound thread before | After |
|---|---|---|
| ours (4 Dec, older build) | full: 100% of a core, a third of it Opus | 46 to 52%; no late reverb block in 48 streams |
| tester, Ryzen 9 5900X | 97% | 80%; the crackling below 30 fps was gone |
| tester, Xeon E5-2667 v4 (8 cores) | at least 90% busy in 54% of all moments | never; the radio's crackling was gone |

Quiet scenes: no change in fps. One tester of another build reported crackling; it was not reproduced on this code. Four and six cores: not measured.

Mistakes made on the way, so that you can test for them:

1. **A lost wake-up.** A finished result behind an unfinished one woke nobody. Remember that a wake is owed.
2. **Two threads for one stream.** Hand the work over while you still hold the lock, or two packets change places.
3. **No limit.** Without a limit on waiting blocks, memory grows when the workers are late.

## 3. Do not unpack the same frame twice: XMA

93 to 94% of the XMA frames had been unpacked before (23 Dec). The unpacked samples are kept (`crates/larp-hle/src/modules/xma_cache.rs`).

- `LARP_XMA_CACHE_MB`: 192 by default, 0 is off, at most 4,096.
- The key is a checksum of the frame **and of the one before it**, because an XMA frame depends on the last one.
- Proof: `LARP_XMA_CACHE_VERIFY=1` unpacks anyway and compares. 786,432 of 786,432 were the same.

For Opus we counted too (`LARP_AUDIO_REPEATS=1`): only 31% repeat. Keeping them would cost more RAM than it saves CPU. Not built.

## 4. Reverb

The recorded echoes are long: 65 to 103 pieces of 1,024 samples. The first pieces must be done at once. The late ones need not, so they are done in pieces 8 times as long. That takes about a fifth of the
multiplications (`crates/larp-hle/src/modules/dsp/tail.rs`).

- One block with 90 pieces: 69 to 36 us.
- Difference to the old way over 35 long echoes: -80 dB or less, which is very quiet. No listening test was made.
- `LARP_DSP_TAIL=0` is the old way. `LARP_DSP_SIMD` chooses the wide instructions. `LARP_DSP_DUMP` writes blocks for tests.

## 5. Filters

The game's own filter code is rewritten in `apps/larp/src/title_opt/filters.rs`, bit `0x10000` of `LARP_TITLE_CUTS`.

- The two filters: 902 to 442 ns and 533 to 267 ns a call.
- The result is **not the same to the bit**: the order of adding differs, so the last digit is rounded differently. The test `filters_sound_the_same` shows that it is as near to the exact
  value as the game's own. This is the one rewrite where we allowed that.

## 6. Opus built better

The Opus library is C code (`third-party/opus-1.5.2`, built by `crates/larp-opus/build.rs`).

| Way of building | Result |
|---|---|
| clang in place of Microsoft's compiler | 10% less time, same bits |
| stronger optimization, tuned for this processor, longer loops, aligned code | nothing |
| allowing FMA (multiply and add in one step) | 4% more, but other bits. **Not taken** |

The library picks AVX2 while running, so this build is safe for other PCs. If clang is missing, the build still works but slower: see [BUILD.md](BUILD.md) for how to notice.

This is why Opus is still the largest part: the library is good already.

## 7. Could the graphics card do it?

Asked often. **It was never tried in code.** It was decided on paper:

- **Opus:** no. Each packet needs the one before it, step by step. A graphics card is made for thousands of equal pieces side by side. No PC card we know of has hardware for Opus.
- **Reverb:** it would fit. But it is at most 3.1 of about 390 ms of CPU (0.8%). Against that stand two trips over the bus, one more delay for the sound, and a card that is busy 90 to 99% of the time.
- **Hardware sound queues** (AMD TrueAudio, TrueAudio Next): AMD's library is from 2016 to 2019 and we found nothing about RX 6000 cards. Windows shows two engines "Audio 0" and "Audio 1" on our card. We did not find a way to use them, and
  did not try. TrueAudio Next is only a way to reserve normal compute units, so it takes them from the picture.

If somebody wants to try: reverb only, on the asynchronous compute queue, long echoes only (the late pieces of section 4 have the most time). A fair test needs a slow processor and a card that is not full.

## 8. Other switches of the sound output

`crates/larp-hle/src/modules/audio.rs` and `placement.rs`:

| Switch | What |
|---|---|
| `LARP_AUDIO_BUFFER_MS` | how much sound lies ready (60). More = safer, but later |
| `LARP_AUDIO_PRIORITY`, `LARP_AUDIO_MMCSS` | how urgent the sound threads are for Windows |
| `LARP_AUDIO_CORES` | on which cores they run |
| `LARP_XMA_HOLD_MS`, `LARP_XMA_REFILL` | how XMA sound is kept ready |

We measured no gain from changing them. If you hear crackling, first find out which thread is late (`LARP_AUDIO_TIMING=1`, then a trace), then change one of them.

The crate `crates/hustler-sound` is another way of making the sound, on three threads. We found nothing in the main program that uses it.

## 9. How to test sound without a good ear

1. Same input, both ways, compare the samples. All tests above do that; run `cargo test -p larp-hle` with the settings from [BUILD.md](BUILD.md).
2. For a change that rounds differently: compare both with an exact calculation, not with each other.
3. In the game: car radio on, people talking, drive fast for 3 minutes. Look in the log for late blocks.
4. Then a person listens. A machine does not hear a wrong echo.

## 10. Open ideas (estimates, not measured)

- A small store for Opus only for sounds that start again from the beginning: perhaps a few percent of the Opus time.
- Unpacking XMA ahead of time: moves work, does not remove it. Useful only if a trace shows the sound thread late.
- The loops that mix all voices are the game's code and were not rewritten. Together they are part of the "rest" of 1.3 ms, so at most about 1 ms a frame.
- Processors with 4 to 6 cores: are our 2 to 3 sound threads too many there? A before and after from such a PC would help.
