@echo off
cd /d "%~dp0.."
wscript.exe "%~dp0start-print-agent.vbs"
echo Agente Puente de impresion iniciado en segundo plano.
echo Revise logs\print-agent.log para ver el estado de conexion.
