@echo off
REM Double-click to build. Pass -InstallPrereqs on first run if tools are missing.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0build.ps1" %*
echo.
pause
