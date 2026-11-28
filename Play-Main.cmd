@echo off
rem Main launcher: VIctory-NVIDIA with Desanta-VI fixes, Series S, DLSS Performance, FSR 3 frame generation 2x,
rem finer memory windows, 16 GB card budgets and fewer threads for the i7-10700 (test run C, 2026-11-28).
set "VICTORY_CACHE_DIR=%LOCALAPPDATA%\victory\cache-nvidia"
set "VICTORY_FIDELITYFX_DIR=%~dp0amd-sdk\FidelityFX\bin"
set "VICTORY_STREAMLINE_DIR=%~dp0nvidia-sdk\Streamline\bin\x64"
set "DS4WINDOWS=D:\dump\tools\DS4Windows\DS4Windows\DS4Windows.exe"
if exist "%DS4WINDOWS%" (
  tasklist /FI "IMAGENAME eq DS4Windows.exe" 2>nul | find /I "DS4Windows.exe" >nul || start "" "%DS4WINDOWS%"
)
echo Keep this window open while you play; closing it ends the game.
powershell -NoProfile -ExecutionPolicy Bypass -Command "& '%~dp0scripts\play-nvidia.ps1' -Exe 'D:\dump\Gta6LegallyDumped\game_scarlett_master.exe' -SeriesS -Dlss off -FrameGen -FgType fsr -More @{VICTORY_WINDOW_KB='1024'; VICTORY_WINDOW_TAILS='1'; VICTORY_CARD_BUFFERS_MB='1024'; VICTORY_CARD_WINDOWS_MB='256'; VICTORY_THIN_THREADS='6'; VICTORY_UNDER_THREADS='3'; VICTORY_VIEW_THREADS='3'}"
