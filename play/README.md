# Play with the best build you have

```powershell
cd play
.\manual.ps1 -Show            # asks for your folders, once; starts nothing
.\build.ps1 -Name first       # builds the program as ours is built, with clang; offers to fetch what is missing
.\manual.ps1 -Usual           # the first start, with the usual renderer: go until you stand in the world, then close
.\make-native.ps1             # the shader files of our renderer, from your own game (RX 6000, RTX 30, Arc A and newer)
.\manual.ps1 -Picture ours    # play, with our picture settings
```

`.\manual.ps1 -Show` starts nothing and says which build, renderer and switches it would use. (If Windows refuses to run scripts: `Set-ExecutionPolicy -Scope Process Bypass`, for this window only.)

**Our picture settings** (FSR performance, XeSS frame generation 2x and the rest of [settings.ini](settings.ini)): `.\manual.ps1 -Picture ours`, and `-Picture before` puts yours back. Why these: [OUR-SETUP.md](../docs/my-way/OUR-SETUP.md).

It copies your saves first, sets the switches of [switches.json](switches.json), starts the game under one fixed name and says at the end which lines of the log deserve a look.

## Switch to a better build

The list `builds.local.json` says which build is the best. A new one takes its place when it earned it:

1. **Quick build** of the change, measured against a quick build of the best one: `loop.ps1 ab "old:exe=..." "new:exe=..."`. Not better: stop here.
2. **Full build** ([BUILD.md](../docs/my-way/BUILD.md)). Measure it against the best full build.
3. **Pictures** of the same places with both, if anything about drawing changed.
4. **A drive of at least 3 minutes** with `LARP_LOG=info` and an autosave in it: no error, no lost card, no long pause.
5. Then:

```powershell
.\promote.ps1 -File <vodka.exe> -Name v9a -What "what is new" -Against v8o -Numbers "35.1 against 34.6 real fps, 1% low 30.4 against 30.0" -LongDrive passed
```

It refuses without numbers and a long drive. `-Force` does it all the same, and the list says so. **Back again:** `.\promote.ps1 -Back`, or for one time `.\manual.ps1 -Exe v8o`. Old builds are never overwritten, and a program that is not the one written down is not started.

[builds.example.json](builds.example.json) shows how our own list looks.

## The two renderers

**Play the native renderer, on every card that can run it** ([which](../docs/improvement-loop/RADEON-NATIVE.md#which-card)): 35.4 against 30.4 real fps on our RX 6800, and 6 GB less RAM. It needs a pack made once from your own game: **`.\make-native.ps1`** does it all and tells you what it is missing ([what it does](../docs/improvement-loop/RADEON-NATIVE.md)). Without one the script stops on such a card and says so. `-Usual` starts the **usual renderer**, which translates the console's commands: for the drive the pack is made from, and for comparing. On all other cards it is the one you get.

`switches.json` is what we play with on an RX 6800, 64 GB and 36 threads. On another PC let the loop find yours. With 16 GB of RAM begin with `-Set LARP_LARGE_HEAP_MB=0,LARP_INFLATE_CACHE_MB=512` (a guess, not measured).

Agents: this is the person's game and their saves. Do not start it unless they asked for that; measuring is the loop's job.
