@echo off
rem Starts the game on an AMD card (tested setup: none yet; made for RX 9070, Ryzen 7 5800X3D, 32 GB).
rem Put this file and victory.exe into the folder of your own dump, next to game_scarlett_master.exe.
rem Series S profile (720p inside, fastest), no DLSS (NVIDIA only), no frame generation (in this build
rem it needs DLSS; switched on without it the game stops at the start), finer memory windows.
if not exist "%~dp0game_scarlett_master.exe" (
  echo Put victory.exe and this file next to game_scarlett_master.exe ^(your own dump^) and start it again.
  pause
  exit /b 2
)
echo Keep this window open while you play; closing it ends the game.
"%~dp0victory.exe" play "%~dp0game_scarlett_master.exe" --series-s --dlss off --no-framegen-ready --set VICTORY_WINDOW_KB=1024 --set VICTORY_WINDOW_TAILS=1
