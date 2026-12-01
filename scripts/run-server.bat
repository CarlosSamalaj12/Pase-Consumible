@echo off
cd /d "%~dp0.."
if not exist "logs" mkdir "logs"
if not exist "data" mkdir "data"
echo.>> "logs\service.log"
echo [%date% %time%] Iniciando servicio de pases...>> "logs\service.log"
"backend\target\release\pases-server.exe">> "logs\service.log" 2>&1
echo [%date% %time%] Servicio detenido.>> "logs\service.log"
