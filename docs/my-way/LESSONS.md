# Lessons, most of them paid for

## Measuring

- **Nothing smaller than your own noise is a result.** Fly the same build against itself first.
- **Hold the processor's clock.** With the turbo on, ours changed by 9% within one lap, while most gains were about 1%. For weeks our comparing told us little.
- **The first start does not count.** It was about 1 fps slower whatever it ran.
- **Check that the switch reached the game.** Two whole sessions compared a build with itself. The game's log has to name the switch; an exact tie is suspicious.
- **Compare quick builds with quick builds, full with full,** and always against the best build you have, on the same route.
- **A lap at exactly 30.0 fps is held by a 60 Hz screen** when frames are generated. Throw it away.
- **Nothing heavy beside a lap.** Not even "just a small build".
- **Judge a change by a trace as well,** not by fps alone. A sound idea may be hidden by another limit; keep it and test the stack again later.
- **Small gains count.** Steps of 1% made most of the way. Keep them, stack them, measure the stack.
- **A smaller number in one counter is not a faster frame.** Once two queues overlap, "the card worked less" is an illusion of the way it is counted. Only the time from frame to frame counts.
- **Estimates of a gain from tables are too high.** Drawing shadows beside the lighting was estimated at 0.6 to 1.0 ms and gave 0.2 ms standing still: both sides slow each other. It gave more in the drive, in the worst frames.

## Finding what to change

- **Ask what the longest frame waited for, not which function is slow.** Follow it to the end. It was often a wait of our own.
- **Aim at a whole cost, not at a tenth of it.** Leaving work out beats making it faster.
- **Do the thinking before the build.** Recorded frames, logs and traces answer most questions. Put a whole batch into one build, then fly a few laps.
- **Prove a rewrite off the game:** real recorded inputs, every result compared bit by bit, nanoseconds counted. Most ideas end here and cost nobody anything.
- **Fewer registers or more waves is not faster by itself.** Of 26 shaders that got more waves, 3 became faster.
- **A card at 99% that stays under its power limit is waiting.** Look for what it waits for, not for more work to give it.

## Changing the picture or the order

- **Pictures before numbers.** The largest "gain" we ever had was missing light on the roads.
- **Make sure that you photograph the game.** On 29 December our script took pictures of the wrong screen, and "no difference at all" was the clue.
- **For every change of order: does each read still find what the same command wrote?** `tools/frame/same_data.py` answers it from a written-down frame. An older check had passed a version that would have wiped the shadows of glass.
- **By day is not by night.** The same code took another way at night, because each lamp has a shadow map of its own.
- **A file and its readers have one layout.** Shader files from two makers in one pack gave striped shadows on walls and trees.
- **Behind an upscaler, two pictures of one frame have two sizes.** In films a strip stood below the black bar at the top. It looked like the frame generation inventing a picture, with XeSS and with FSR alike. It was a draw of the game's own: it puts saved depth back in rows of the 4K picture, onto a depth of 1080 rows. One written-down frame showed it; guessing had not.

## The card

- **Never do these on an AMD card: they hung ours every time.** Task (amplification) shaders; `ExecuteIndirect` that sets root arguments. Keep raw buffer views under 2 GiB.
- **Never record hardware counters across two command lists.** The whole PC went down right after we did, most likely because of it.
- **Never open the driver's compiler while somebody plays.** Counting registers offline froze the game for half a second each time.
- **At least 30 seconds between tests that may lose the card,** and one test at a time (`--test-threads=1`).
- **The driver keeps compiled shaders by the program's file name.** A new name means compiling everything again.

## The PC and the person

- **The person's saves are not yours.** Test runs start a new game. Ours once flew inside the real save, and wrote autosaves into it.
- **Do not start the game while the person is at the PC,** unless they said yes. Announce what is queued.
- **While they play:** two cores at the lowest priority, no driver, no large files on the disk the game streams from.
- **The game inherits your priority and cores.** Started from a window that was held to one core it ran at 7 fps.
- **A pause cure was a new freeze.** Holding the world still behind the save page also held it at each autosave. A drive of at least 3 minutes, with an autosave in it, comes before "it works".
- **Keep the last good build one word away.** Every bad evening ended with it.
- **If the whole PC crashes, read Windows' log before you blame the build.** Twice it named the processor's cache, and a lowered voltage was the suspect, not our code.
