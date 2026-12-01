@echo off
setlocal EnableExtensions
cd /d "%~dp0.."

rem Detiene el servidor (y el agente puente si estuviera activo)
taskkill /IM pases-server.exe /T /F >nul 2>&1
if errorlevel 1 (
    echo El servicio no estaba en ejecucion.
) else (
    echo Servicio detenido correctamente.
)

taskkill /IM pases-print-agent.exe /T /F >nul 2>&1

rem Quita los accesos directos de inicio automatico en Windows
powershell -NoProfile -ExecutionPolicy Bypass -Command "$s = New-Object -ComObject WScript.Shell; $st = $s.SpecialFolders('Startup'); foreach ($name in @('Pases Jardines del Lago.lnk','Agente Puente Pase Consumible.lnk')) { $p = Join-Path $st $name; if (Test-Path $p) { Remove-Item $p -Force } }" >nul 2>&1

echo Inicio automatico desactivado.
if /I not "%~1"=="--silent" (
    timeout /t 2 /nobreak >nul
)
exit /b 0
