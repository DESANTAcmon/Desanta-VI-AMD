@echo off
rem Desanta-VI 2 for AMD: Series S profile (720p inside: faster, softer), if Series X is too slow. Made for a Ryzen 7 5800X3D + RX 9070 + 32 GB.
rem Put desanta-vi.exe and this file next to game_scarlett_master.exe (your own dump), then double-click this file.
if not exist "%~dp0game_scarlett_master.exe" (
  echo Put desanta-vi.exe and Play-AMD.cmd next to game_scarlett_master.exe ^(your own dump^) and start it again.
  pause
  exit /b 2
)
echo Desanta-VI 2 for AMD ^(Series S^) - keep this window open while you play; closing it ends the game.
"%~dp0desanta-vi.exe" play "%~dp0game_scarlett_master.exe" --series-s --dlss off --no-framegen-ready --set VICTORY_WINDOW_KB=1024 --set VICTORY_WINDOW_TAILS=1 --set VICTORY_CARD_BUFFERS_MB=4096 --set VICTORY_CARD_WINDOWS_MB=512 --set VICTORY_BUDGET_PACK=1
pause
