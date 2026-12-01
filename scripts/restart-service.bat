@echo off
call "%~dp0stop-service.bat"
powershell -NoProfile -Command "Start-Sleep -Seconds 2" >nul 2>&1
call "%~dp0start-service.bat"
