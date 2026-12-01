@echo off
taskkill /IM pases-server.exe /T /F >nul 2>&1
if errorlevel 1 (
    echo El servicio no estaba en ejecucion.
) else (
    echo Servicio detenido.
)
powershell -NoProfile -Command "Start-Sleep -Seconds 1" >nul 2>&1
