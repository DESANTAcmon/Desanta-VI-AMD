# Desanta-VI 2

**GTA VI (the Xbox Series build) on a normal PC with 16 GB of RAM and an RTX 3060, with frame
generation.** Desanta-VI 2 is a build tuned, fixed and measured on a mid-range PC, not on a
high-end one: everything in it was kept only when a run on that PC showed it helps.

> This repository contains **no game files**. You need your own legally obtained dump of the
> Xbox Series build v1.0.2.1 (the folder with `game_scarlett_master.exe`).

## Measured on this PC

| | |
|---|---|
| CPU | Intel Core i7-10700 (8 cores) |
| RAM | 16 GB DDR4-2933, dual channel |
| GPU | NVIDIA GeForce RTX 3060 12 GB (PCIe 3.0, no Resizable BAR) |
| OS | Windows 11 |
| Profile | Series S (720p inside), DLSS Performance, FSR 3 frame generation 2x |

| Scene | Time a frame | Real fps | Shown with frame generation |
|---|---|---|---|
| Medium (5,000-7,500 draws) | ~100 ms | ~10 | ~20 |
| Busy (7,500-9,500 draws) | ~114 ms | ~9 | ~17-18 |
| Heavy city (9,500+ draws) | ~127-134 ms | ~7.5-8 | ~15-16 |

Stability: 45 minutes of story missions and open-world driving without a crash. On this PC the
CPU is the limit (the GPU waits most of each frame), and with only 16 GB of RAM Windows pages to
disk now and then, which shows as short stutters. With 32 GB it runs smoother.

## How to play

1. Download the zip from [Releases](../../releases) and unzip it.
2. Put `desanta-vi.exe` and `Play-Desanta.cmd` next to `game_scarlett_master.exe` in your dump.
3. Double-click `Play-Desanta.cmd`. Keep its window open while you play.
4. Windows may say the publisher is unknown (the program is not signed): "More info", "Run anyway".
5. The first start asks once to download NVIDIA's DLSS files and AMD's FSR 3 frame generation
   files from their makers: say **yes** to both (frame generation needs them). On Windows 10 also
   say yes to Microsoft's newer Direct3D 12 runtime.
6. The first start plays about 20 seconds, then restarts itself once. The first minutes stutter
   while the graphics driver builds shaders; it gets smoother after that.

Tips:
- **NVIDIA Control Panel, Shader Cache Size: Unlimited.** Otherwise the driver throws away the
  compiled shaders and the stutter comes back at the next start.
- Close other programs while playing (Discord, browsers, launchers): with 16 GB every GB counts.
- In the game: **F1** settings menu, **F3** stats. FULLSCREEN (NO BORDER) in F1 gives steadier
  frame pacing.
- Leave **MFG UNLOCKER** in F1 **off**. It is a third-party mod (not from NVIDIA, not part of
  Desanta-VI 2) that makes an RTX 20/30 card pose as a newer one for DLSS frame generation. On the
  test PCs it either failed to start or loaded the graphics card heavily and lowered the real fps.
  The built-in FSR 3 frame generation is what the numbers above use. If you already turned it on:
  close the game, delete `%LOCALAPPDATA%\victory\victory-settings.txt`, start it again.
- Testing it? Open an issue with your CPU, RAM (sticks and speed), GPU, fps in the city and in quiet
  places, how long you played, and the newest log from `%LOCALAPPDATA%\victory\logs\`.
- Saves are in `%LOCALAPPDATA%\victory\data`. Back them up now and then.
- A controller works (Xbox pad; a PS4/PS5 pad through DS4Windows).

## What Desanta-VI 2 changes

Fixes:
- **No crash when a gun is drawn**: a texture upload outside its texture, inside the graphics
  driver, is caught.
- **No crash about two minutes in**: a copy between two depth textures of different shape is caught.
- **No crash when the memory shared with the graphics card runs out** (half of the PC's RAM,
  7.4 GB on a 16 GB PC): new windows of game memory are held back before the limit, and idle
  copies are let go sooner.
- **Frame generation and saves on restarts**: FSR 3 frame generation is only switched on when
  DLSS is on, so a restart from the game's menu no longer starts without saves.
- **No black water**: the game's two water light programs come out wrong on RTX 30 cards and
  leave black blocks under water; they are left out.

Tuning for 16 GB of RAM and an 8-core CPU (each measured against the build before it):
- 1 MB windows of game memory with their tails trimmed: a smaller footprint in the shared memory.
- 2 GB of the game's buffer copies kept on the graphics card instead of in the PC's RAM, 256 MB
  of card windows.
- Translator and helper thread counts set for 8 cores (6 / 3 / 3).
- Smaller buffers: indirect budgets packed together, 64 MB of kept snapshots instead of 256.

Tried and **not** kept, because they were slower on this PC: using game memory in place (Ports 1
and 5, in-place buffers), fewer translator threads with joined submissions, giving memory back
right away, freeing command allocators and idle textures early, and file reads past the Windows
cache.

## Building it yourself

```
cargo build --release --locked -p victory
```

The program is built as `victory.exe` (`target\release`); the release renames it to
`desanta-vi.exe`. You need Rust (the version in `rust-toolchain.toml` installs itself) and the
Visual Studio Build Tools with "Desktop development with C++".

## Licence and credits

GPL-3.0-or-later (see `LICENSE`). Desanta-VI 2 is a modified version of VIctory
(github.com/Marvisak/VIctory) and VIctory-NVIDIA (github.com/trustno1-coder/VIctory-NVIDIA); the
changes above are Desanta-VI's, made in 2026-11.
