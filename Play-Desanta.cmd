@echo off
rem Desanta-VI 2: starts the game with the settings tuned and measured on a 16 GB PC with an RTX 3060.
rem Put desanta-vi.exe and this file next to game_scarlett_master.exe (your own dump), then double-click this file.
if not exist "%~dp0game_scarlett_master.exe" (
  echo Put desanta-vi.exe and Play-Desanta.cmd next to game_scarlett_master.exe ^(your own dump^) and start it again.
  pause
  exit /b 2
)
if not exist "%~dp0desanta-vi.exe" (
  echo desanta-vi.exe is missing: put it next to this file.
  pause
  exit /b 2
)
echo Desanta-VI 2 - keep this window open while you play; closing it ends the game.
"%~dp0desanta-vi.exe" play "%~dp0game_scarlett_master.exe" --series-s --dlss performance --framegen 2 --fg-type fsr --set VICTORY_WINDOW_KB=1024 --set VICTORY_WINDOW_TAILS=1 --set VICTORY_CARD_BUFFERS_MB=2048 --set VICTORY_CARD_WINDOWS_MB=256 --set VICTORY_THIN_THREADS=6 --set VICTORY_UNDER_THREADS=3 --set VICTORY_VIEW_THREADS=3 --set VICTORY_WATER_LIGHT=0 --set VICTORY_BUDGET_PACK=1 --set VICTORY_KEEP_SNAPSHOTS_MB=64
