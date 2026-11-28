@echo off
rem Runs outside Claude: backs up the real save folder, then puts the saves the Claude app's
rem redirected folder holds into the real one (as the game sees it when started normally).
set "PKG=%LOCALAPPDATA%\Packages\Claude_pzs8sxrjxfjjc\LocalCache\Local\VIctory\data\7952987A\saves"
set "REAL=%LOCALAPPDATA%\victory\data\7952987A\saves"
for /f %%t in ('powershell -NoProfile -Command "Get-Date -Format yyyyMMdd-HHmmss"') do set "stamp=%%t"
set "BK=D:\dump\cool_fox-opt-saved\real-saves-before-fix-%stamp%"
set "LOG=D:\dump\victory-nvidia\fix-saves.txt"
echo backup of the real folder to %BK% > "%LOG%"
robocopy "%REAL%" "%BK%" /E /NFL /NDL /NJH /NP >> "%LOG%"
echo copy from the Claude folder to the real one >> "%LOG%"
robocopy "%PKG%" "%REAL%" /MIR /NFL /NDL /NJH /NP >> "%LOG%"
echo ---- real folder now: >> "%LOG%"
dir /s /b "%REAL%" >> "%LOG%"
echo DONE >> "%LOG%"
