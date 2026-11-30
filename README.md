# Desanta-VI 2 for AMD

**GTA VI (the Xbox Series build) on a PC with an AMD Radeon card.** This is Desanta-VI 2 (the build tuned and
measured on a 16 GB / RTX 3060 PC: [Desanta-VI-2](https://github.com/DESANTAcmon/Desanta-VI-2)), set up for a
stronger AMD PC: **Ryzen 7 5800X3D, Radeon RX 9070 (16 GB), 32 GB of RAM**.

> This repository contains **no game files**. You need your own legally obtained dump of the Xbox Series build
> v1.0.2.1 (the folder with `game_scarlett_master.exe`).

**Not tested on an AMD card yet.** Please report how it runs (see the end).

## How to play

1. Download the zip from [Releases](../../releases) and unzip it.
2. Put `desanta-vi.exe`, `Play-AMD.cmd` and `Play-AMD-Fast.cmd` next to `game_scarlett_master.exe` in your dump.
3. Double-click **`Play-AMD.cmd`** (Series X: 1440p, the full picture). Keep its window open while you play.
4. Windows may say the publisher is unknown (the program is not signed): "More info", "Run anyway".
5. The first start may ask to download NVIDIA's DLSS files and AMD's FSR 3 files: say **no** to both (DLSS is
   NVIDIA-only, and in this build FSR 3 frame generation needs DLSS). On Windows 10 say **yes** to Microsoft's newer
   Direct3D 12 runtime.
6. The first start plays a few seconds and restarts itself once. The first minutes stutter while the graphics driver
   builds shaders; it gets smoother after that.

If Series X is too slow, use **`Play-AMD-Fast.cmd`** instead (Series S: 720p inside, faster, softer).

## Frame generation on AMD

The game's own frame generation path needs NVIDIA's DLSS, so it is off on AMD. Use AMD's driver instead:
**AMD Software: Adrenalin Edition > Gaming > Graphics > AMD Fluid Motion Frames 2 (AFMF 2): On**. It works on any
DirectX 12 game and roughly doubles the frames shown on an RX 9070. Also turn on **Radeon Anti-Lag** there.

## Settings in the launchers

| | Play-AMD.cmd | Play-AMD-Fast.cmd |
|---|---|---|
| Profile | Series X (2560x1440) | Series S (720p inside) |
| Memory windows | 1 MB with trimmed tails | same |
| Game buffers kept on the card | 4 GB (the RX 9070 has 16 GB) | same |
| Card windows | 512 MB | same |

In the game: **F1** settings menu, **F3** stats panel. Saves are in `%LOCALAPPDATA%\victory\data`. Back them up now
and then.

## What Desanta-VI 2 changes

- **No crash when a gun is drawn** (a texture upload outside its texture, inside the graphics driver).
- **No crash about two minutes in** (a copy between two depth textures of different shape).
- **No crash when the memory shared with the graphics card runs out**: new windows of game memory are held back
  before the limit, idle copies let go sooner.
- **Saves kept on restarts** from the game's menu.
- Memory and thread tuning measured on a 16 GB PC, plus optional PlayStation button prompts
  (`VICTORY_PROMPTS=playstation`, with a button movie built on your own PC: see the Desanta-VI-2 README).

## If something goes wrong

Send these two files and say what happened (black screen, crash at the start, crash later, ...):
- the newest log in `%LOCALAPPDATA%\victory\logs\`
- `%LOCALAPPDATA%\VIctory\data\7952987A\crashes.log`

(paste `%LOCALAPPDATA%` into the File Explorer address bar to get there)

## Building it yourself

```
cargo build --release --locked -p victory
```

The program is built as `target\release\victory.exe`; the release renames it to `desanta-vi.exe`.

## Licence and credits

GPL-3.0-or-later (see `LICENSE`). Desanta-VI 2 is a modified version of VIctory (github.com/Marvisak/VIctory) and
VIctory-NVIDIA (github.com/trustno1-coder/VIctory-NVIDIA); the PlayStation button prompts are ported from
ProjectLeonida/mandy. The changes are Desanta-VI's, made in 2026-11.
