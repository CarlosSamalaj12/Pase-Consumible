@echo off
cd /d "%~dp0.."
if not exist "logs" mkdir "logs"
"backend\target\release\pases-print-agent.exe" >> "logs\print-agent.log" 2>&1
