TITLE: perf(gpu): XeFG 2x on its own compute queue, 3.7 ms -> 2.0 ms per real frame (stacked on #2422)

## Summary
Stacked on #2422 (`CJWLai-poem:xefg-2x`, head `6b728adf`). The first five commits here are #2422's; this PR adds one commit on top, `f68eda88`. Once #2422 merges, only that commit remains.

XeFG's interpolation now runs on a high-priority compute queue of its own instead of the title's graphics queue, so it overlaps the next frame's graphics work. In a GPU-bound scene on an RX 6800, measured at the same spot, XeFG 2x costs **~2.0 ms per real frame instead of ~3.7 ms (-46%)**, and real fps with 2x on goes from 30.3 to 32.4.

On by default, with no flag needed. `LARP_XEFG_QUEUE=graphics` puts XeFG back on the graphics queue, as in #2422; it exists only for testing and comparing.

The gain applies only when the GPU is the bottleneck. The compute queue fills shader units the graphics queue leaves idle. When the CPU limits the frame rate, the GPU already has idle time between frames, so XeFG's cost was mostly hidden there anyway.

## Root Cause / Motivation
XeFG (libxess_fg.dll) records its interpolation, which is compute passes (SetPipelineState, Dispatch, CopyResource), on the queue it is created with. Handing it a compute queue alone does not work:

1. **XeFG creates every command allocator and list as `D3D12_COMMAND_LIST_TYPE_DIRECT`**, whatever its queue. `ExecuteCommandLists` requires a list's type to match its queue's type, so the first interpolated frame fails with `DXGI_ERROR_INVALID_CALL` and the device is removed.
2. **Retyping all of XeFG's lists also fails.** On non-Intel GPUs, XeFG creates two DIRECT queues of its own: priority 0 for startup uploads and priority 100 for presenting/pacing. Lists sent to those queues must stay DIRECT, or the device is removed at the first upload.

I logged, with XeFG on the graphics queue, where in libxess_fg.dll each allocator and list is created and which queue each list is executed on. Only the lists executed on the queue handed to XeFG come from two places: list `+0x20a3e8` with allocator `+0x20a2e2`, and list plus allocators `+0x20fb32`.

The fix (`crates/larp-gpu/src/xefg_lists.rs`):
- **Compute queue for XeFG.** It gets a `D3D12_COMMAND_QUEUE_PRIORITY_HIGH` compute queue.
- **Retype hook.** Before XeFG is created, `ID3D12Device::CreateCommandAllocator`, `CreateCommandList` and `ID3D12Device4::CreateCommandList1` are hooked in the device vtable. A DIRECT allocator or list requested from one of those places (first stack frame inside libxess_fg.dll, offset from its base) is created as COMPUTE. Every other caller, and every other place inside XeFG, passes through unchanged.
- **Gated to one known DLL build.** The places are specific to libxess_fg.dll **1.3.1.78 (XeSS SDK 3.0.2)**, identified by its PE time stamp and image size. For any other build nothing is hooked: the log warns and XeFG stays on the graphics queue, as in #2422.
- **Fence before each present.** The graphics queue signals a fence and the compute queue waits on it, so XeFG reads a finished frame (color, depth, motion vectors).
- **Fallback.** If XeFG cannot be created on the compute queue, retyping stops and it is created on the graphics queue as before.

**Net cost:**
- +307 lines, of which 242 are the new `xefg_lists.rs`.
- 1 new flag, `LARP_XEFG_QUEUE=graphics`, only for testing (A/B against #2422's behavior). It can be removed once this has more play time.
- Hot path:
  - one fence Signal plus one Wait per present;
  - a 16-frame stack capture per DIRECT allocator/list creation (creation only, not per frame);
  - with `LARP_XEFG_QUEUE=graphics` or an unknown DLL, nothing is hooked.

## Shader / Pipeline Cache Impact
- [x] **NONE**: does not modify `crates/larp-shader/`, `shaders/`, or blob keys

## Before / After Evidence
**Setup:**
- GPU and driver: RX 6800, driver 32.0.21045.29003, Windows 11.
- Image: output 2560x1440, FSR Performance (XeFG inputs 1280x720), GI quality "default", Series X profile.
- Same exe for both runs; the graphics-queue run is the same code on the graphics queue. (The runs used the opt-in form of this change, `LARP_XEFG_QUEUE=compute`, before it was made the default.)
- Same spot, standing still, about 8,600 draws per frame.
- XeFG toggled 2x ↔ off in the F10 menu.
- Numbers are 5 s fps lines from the layer log.
- **Why the runs are short (1-2 minutes per queue):** the scene has to stay the same. Standing still at one spot for a short time keeps the game world (traffic, people, time of day) and the draw count close between the off and 2x halves: 8,120-8,970 draws per frame across all four halves. Longer runs drift, and the drift swamps a 1-2 ms difference.
- **GPU bound:** this spot is GPU bound (earlier GPU traces of such scenes on this card show the GPU ~99% busy), which is where the change matters.

| XeFG 2x | off | 2x | cost per real frame |
|---|---|---|---|
| graphics queue (#2422 as is) | 34.1 fps / 29.3 ms (11 lines) | 30.3 fps / 33.0 ms (7 lines) | **~3.7 ms** |
| own compute queue (this PR) | 34.5 fps / 28.9 ms (4 lines) | 32.4 fps / 30.9 ms (20 lines) | **~2.0 ms** |

- **Measured impact:** XeFG's cost per real frame drops by ~46%, from 3.7 to 2.0 ms. Real fps with 2x on goes from 30.3 to 32.4. No device removal in either run.
- **Shader / GPU spec check:**
  - The fix exists because of the D3D12 rule that a list's type must match its queue's type (`ExecuteCommandLists`).
  - With the hooks, no list of a wrong type reached any queue: every (list, queue) pair was logged in a diagnostic build.
  - No barrier or graphics-only call was recorded on the retyped lists: every first call on them was logged, and only compute and copy calls appeared.
  - The D3D12 Debug Layer could not be enabled in game on this setup: `D3D12GetDebugInterface` returned `0x887A002D`, so there is no Debug Layer run.
  - AMD only, like #2422's backend. NVIDIA is not affected: the flag is opt-in and XeFG is enabled only for AMD adapters.

## Target Track & Risk Scope
- [ ] Safe for **Windows NVIDIA [Stable]** (`main`)
- [x] AMD-specific (vendor-gated or targets `amd-test`)
- [ ] Linux / Proton-specific

## Testing & Verification
- [x] New regression / unit test added:
  - `only_direct_lists_from_known_places_become_compute`
  - `only_a_known_build_is_retyped`
- [x] `cargo test --workspace` passes (`0` failed) (on `f68eda88`)
- [x] `cargo check --workspace --features diagnostics` passes (on `f68eda88`)
- [x] `cargo build --release -p larp` succeeds (on `f68eda88`)
- [x] Tested in-game on hardware: RX 6800, driver 32.0.21045.29003, Windows 11, Series X profile.
  - The in-game runs used the same change on our AMD build, which carries #2422's XeFG commits on `release/amd-v1.3.0`, not on this exact branch.
  - **Not verified yet:** long sessions, a GPU trace showing the overlap, and other libxess_fg.dll versions (those are expected to stay on the graphics queue).

## Overlapping PRs
- #2422: the base of this PR.
- #3472 (closed): native AMD XeSS 2x-4x. Not related to queue placement.

## PR Quality & Hygiene Checklist
- [x] Focused on **one** clear fix or feature
- [x] Every changed line reviewed by the author
- [x] No binary files
- [x] No `linux/*` edits
- [x] Does not touch `crates/larp-gpu/src/pipeline/blobs.rs`

Goal: `goal:frame-pacing-perf`
