# The wait chain: how to find what holds a frame

This is the way most of our gains were found. Not by looking for slow functions: most of them hold up nobody. A frame is late because **one** thread waited for something, which waited for something else, and so on. Follow that to its end, and you have the one thing worth changing.

You need no other tool than the loop, and a build with its `.pdb` beside it (cargo makes both).

## 1. Record once

```powershell
.\scripts\improve\loop.ps1 trace
```

One lap, 15 seconds of it recorded: every switch between threads on every core, who woke whom, 1,000 samples a second for each core, **and the whole call path of each sample and of each place where a thread goes on after a wait.** It is held in memory and written as one packed file when the recording is over. Windows asks for administrator rights; tell the person first. If Windows drops events the script says so and gives nothing.

One recording answers many questions. Read it as often as you like, the game does not start for it:

```powershell
$t = '<results folder>\logs\<name>.trace'
.\scripts\improve\loop.ps1 trace -Read $t                              # what an average frame hangs on
.\scripts\improve\loop.ps1 trace -Read $t -Frame 1                     # the longest frame, step by step (2: the second longest)
.\scripts\improve\loop.ps1 trace -Read $t -Function texture_send       # every path through a function: how long it works, how long it sleeps
.\scripts\improve\loop.ps1 trace -Read $t -Thread larp-submit          # the chain behind another thread
```

`-Depth 30` shows whole call paths; 5 functions are the default.

## 2. Is it the processor at all?

Look at the first lines. If most of the frame is *waits that no thread of the game ended*, asleep in the thread that waits for the card, and the card's drawing queue is near 100% busy, the card is the limit: the chain has nothing for you. **Fly it again at a small picture** (`setup -Resolution 854x480`, upscaler off, no frame generation). The card is then quick, and the processor's waits come out.

## 3. One long frame

Begin with `-Frame 1`, not with the average. This is a real reading of a small test program with a fault planted in it:

| at ms | ms | thread | what | where (innermost first) |
|---|---|---|---|---|
| 0.00 | 4.00 | planner | runs | busy < lay_out_scene < frame |
| 4.01 | 26.02 | worker | runs | busy < **load_texture** < draw_lists |
| 4.01 | 26.02 | planner | slept until worker woke it | **wait_for_lists** < frame |
| 30.05 | 5.41 | planner | sleeps until the card, a timer, a file or Windows wakes it | wait_for_card < frame |

`planner` would look guilty in any list of slow frames: it took 35 ms. It slept for 31 of them. The cause is a texture that the worker loads while the frame waits for its lists.

Ask at each step:

1. **Did it run, or sleep?** If it slept: who woke it, and what was *that* thread doing all the time?
2. **Must this wait be here?** Can the work be done earlier, later, or by a thread nobody waits for? This is the question with the large gains.
3. **If it must: is the work itself needed?** Look at what it handles. Ours often did the same thing twice.
4. Only then: can it be quicker?

Then `-Frame 2`, `3`, `4`. If they end at the same place, you have it. If each ends elsewhere, go to the average.

## 4. What it gave us

- **The longest job of the chain, 4.4 ms, was our own copy** of the frame's data to the card. It should have sent only what is new, and never did: the game keeps one writable view of the whole block, so all of it looked changed. 17 MB a frame became 5.2; processor 406 to 387 ms a frame.
- **Three helpers made that same job much quicker (3.7 to 1.55 ms) and gave not one fps.** Nobody was waiting for it any more. This is why we ask who waits before we make anything faster.
- **The same with buffers:** of 23.5 MB copied a frame, 18.7 were on the card already. 37.7 to 38.2 fps, 1% low 26.6 to 27.7.
- **The card stood still while memory was given to textures:** the drawing queue held by it 270 ms in 13 seconds, then 84, by making the memory ready before anybody waited for it.
- **50 small jobs, one after the other,** none over 0.3 ms: here there is no culprit. Such a chain gets shorter only as all of it gets lighter, for example with less traffic to memory.

## 5. What can mislead you

| | |
|---|---|
| A function you know is not called there | The linker keeps one copy of functions with the same code, under one of their names. Look at the caller |
| Only the file's name, `amdxc64.dll` | The driver and Windows' own files come without names |
| A function is missing from a path | The compiler put it into its caller |
| *the game's own code* | It has no names. The functions of ours it calls, and is called by, do |
| *(no path)* | Windows could not walk the stack there. A few percent are normal |
| *woken by nobody of the game* | The card, a timer, a file and other programs look the same from here. The path tells: a wait for a fence is the card |
| The waker is not always the cause | A thread that only passes the word on is one step of the chain. Go on behind it |
| VIrage is in the recording | Once a second it goes through all programs on the PC, inside the game: 27 ms on a thread of its own. Frames with it were 0.4 ms longer here. It is not there in play |
| The fps of a traced lap | Recording costs a little. Never compare them with other laps |

## 6. When this is not enough

For the inside of Windows and of the driver, and for each piece of work on the card's queues, use Microsoft's toolkit (Windows ADK, *Windows Performance Toolkit*). In an administrator window, while the game flies:

```powershell
xperf -on PROC_THREAD+LOADER+PROFILE+CSWITCH+DISPATCHER -stackwalk Profile+CSwitch+ReadyThread -SetProfInt 10000 -BufferSize 1024 -MinBuffers 256 -MaxBuffers 1024 -f kernel.etl
xperf -start card -on "802ec45a-1e99-4b83-9920-87c98277ba9d:0xC008011:5" -BufferSize 1024 -MinBuffers 64 -MaxBuffers 512 -f card.etl
Start-Sleep 15
xperf -stop card; xperf -stop
xperf -merge kernel.etl card.etl all.etl
```

- `wpa all.etl` shows it: *CPU Usage (Precise)*, with the columns *New Thread Stack*, *Readying Thread* and *Readying Thread Stack*, is the wait chain; *GPU Hardware Queue* has the card's work and its gaps.
- An agent takes text: `xperf -i all.etl -symbols -o all.txt -a dumper -stacktimeshifting`, with the build's folder in `_NT_SYMBOL_PATH`. It is large (some GB) and slow; cut it with `-range <from us> <to us>` and unpack the slices side by side, one for each core.
- These files are large. Keep them off a disk that is nearly full, and delete them when they are read.

**Please post the chain with your numbers:** "frame 1, 2 and 4 end in X, called by Y" helps the next one more than an fps figure.
