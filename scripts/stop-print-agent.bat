@echo off
taskkill /F /IM pases-print-agent.exe >nul 2>&1
if errorlevel 1 (
    echo El Agente Puente no estaba en ejecucion.
) else (
    echo Agente Puente detenido correctamente.
)
