# Audio: decode Opus and convolve reverb on our own threads, as the console's audio hardware does beside the CPU

On CPUs with slow cores, one core was pinned at 100% for the whole session. It was the title's audio thread. A third of its time went into decoding Opus, and about a tenth into reverb convolution. On the console, both jobs run on dedicated audio hardware beside the CPU. Here they ran inside the title's own calls. This PR moves both onto threads of ours. The title sees results arrive exactly as the console delivers them, in the same order, with identical samples.

Two commits. Each changes one file (`apu.rs`, `dsp.rs`) and has its own off switch. No other code is touched.

## What was seen

Test machine:
- CPU: Xeon E5-2696 v3 (18 cores / 36 threads, 2.3 GHz base, Haswell).
- GPU: RX 6800 16 GB.
- RAM: 64 GB.
- Build and settings: `release` build, `scripts\play.ps1 -Build release -Log -Borderless`, Series X, PC FSR + frame generation from the F1 menu.

In Task Manager, one logical processor stayed full in cutscenes and in play, with frame generation on or off. `xperf` (1 kHz stack sampling, 20 s) named it the title's `TimeCritical` audio thread.

| On the title's audio thread | Share of the thread |
|---|---|
| `apu::XApuEnqueueCommand` → `opus_pure` decode, synchronous | 31-33% |
| `dsp::XDspSubmitCommand` → `convolve::Fft::run` / `mac_bins_avx2` (6 s stereo responses) | 8-10% |
| The title's own audio engine (translated code) | the rest |

Neither decode nor convolution is the title's work. In both cases the HLE does, synchronously, what the console's hardware does asynchronously.

## What is changed

### `apu.rs`: Opus decoded on our own threads (`VICTORY_APU_ASYNC`, on unless `0`; `VICTORY_APU_THREADS`, 4)

- **Enqueue:** `XApuEnqueueCommand` validates the command and queues it in a slot. It sends the work to one of 4 decoder threads (`victory-apu-N`, `THREAD_PRIORITY_HIGHEST`) and returns.
- **Order:** a stream's commands always go to the same thread (`stream % threads`), so they run in order on one decoder.
- **Results:** `XApuDequeueResult` and `XApuGetResultCount` return only the finished front part of the queue. Results come back in command order, which is how the title consumes them. A result not yet decoded reads as pending, as on hardware. The result event is still signalled when a result completes.
- **Disconnect:** `XApuDisconnect` waits for commands in flight before it frees the connection.
- **Fallback:** if a send fails, the command runs inline as before.

### `dsp.rs`: reverb convolved on our own threads (`VICTORY_DSP_ASYNC`, on unless `0`; `VICTORY_DSP_THREADS`, 2)

The module's own notes already say the title reads a block's status **one block later**. That is 21 ms at 1024 frames, and a 6 s stereo response takes about 0.6 ms per block. The DSP's contract was always asynchronous.

- **Submit:** `XDspSubmitCommand` copies the input block (deinterleaved). The copy is needed because the title convolves in place, so input and output are the same buffer. It writes `submitted`, returns the ticket, and sends the block to a DSP thread (`victory-dsp-N`).
- **Complete:** that thread convolves and writes the output. Then it writes `result`, a release fence, and `completed`. The title can never see the ticket before the samples.
- **Order:** a stream's blocks go to one thread, in order.
- **Deactivate:** `XDspDeactivate` waits for the stream's blocks in flight.
- **Unchanged:** silence and dry streams still complete at once.
- **Late blocks:** a block submitted while the stream's previous one is still running is counted and logged ("the title sees it late"). The count is also reported on every stream deactivation (`late_commands_all_streams`).

## Tests

- `apu::tests::decodes_on_our_threads_in_command_order`: 8 streams, activate and process each, synchronous vs asynchronous. Same results, same order, same PCM bytes.
- `dsp::tests::convolves_on_our_threads_as_at_once`: a long decaying response (8 partitions), 40 interleaved in-place stereo blocks with ramps and silent blocks. Each block is waited for through its `completed` ticket, as the title does. The output is **bit for bit** equal to the synchronous path.
- All existing `apu` / `dsp` tests pass (15 in all). Unit tests stay synchronous unless they ask, so nothing else changes under test.

## Measured in game (same machine)

| | Before | After |
|---|---|---|
| Opus decode | on the title's audio thread, ~33% of a core | on 4 threads of ours, ~6-9% each |
| Title audio thread (comparable play, 20 s xperf) | pinned (66% of samples in the cutscene trace; full in Task Manager) | 46-52% of a core, no longer pinned |
| Reverb blocks | on the title's audio thread | on 2 threads of ours; **0 late** blocks over 48 convolution streams |

Frame rate was not the goal and is not claimed. On this machine the GPU and list translation set the frame. The gain is a core that is no longer saturated. That matters most on CPUs with fewer or slower cores, where the title's audio thread competes with its job workers and our list translators.

## What could still be done (ideas, not in this PR)

1. **Non-uniform partitioned convolution.** The reverb uses uniform partitions for responses of up to 6 s. A small first partition (low latency) plus geometrically larger later ones (Gardner / Garcia scheme, as Wwise and Steam Audio do) cuts the FFT and multiply-add work several times. The far tail can then be computed a block or more ahead on the DSP threads.
2. **XMA decode ahead.** The XMA decoder already has its own thread, but it ran at 25-50% of a core here. Decoding a stream's next packets while the current ones play, per stream on a small pool, would spread it the same way.
3. **Decoded-PCM cache for repeated one-shots.** Footsteps, UI clicks and gunshots are decoded again every time they play. Opus is stateful, but a stream that starts from a reset with the same packet sequence produces the same PCM. A small cache keyed by (reset, packet hash run) could skip re-decoding, with a strict size cap and an off switch.
4. **Native implementations of the title's hot mixer loops.** About 70% of what remains on the audio thread is the title's own submix code, run as translated x64. If a few hot loops (submix sum, volume ramps, sample-rate conversion) are found, replacing them with AVX2 host routines, as other HLE hooks already do, could take the thread far below one core.
5. **Its own core for the audio thread.** The title pins its audio thread to console processor 13 alone, so on a PC it shares a physical core with an HT sibling (processor 12) that runs other title threads. Keeping that sibling free, or giving the audio thread a dedicated physical core, costs nothing on CPUs with many cores.
6. **Not GPU audio.** AMD TrueAudio Next (GPU convolution) was considered and rejected: these GPUs already run at 95-99% in play, and spare CPU cores are what most players have.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
