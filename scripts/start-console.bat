@echo off
cd /d "%~dp0.."
if not exist "backend\target\release\pases-server.exe" (
    echo No existe el ejecutable. Ejecute scripts\build.bat primero.
    pause
    exit /b 1
)
"backend\target\release\pases-server.exe"
pause
