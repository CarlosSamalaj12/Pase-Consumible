@echo off
setlocal EnableExtensions
cd /d "%~dp0.."

set "ROOT_DIR=%CD%"
set "EXE_PATH=%ROOT_DIR%\backend\target\release\pases-server.exe"
set "DIST_INDEX=%ROOT_DIR%\frontend\dist\index.html"
set "REBUILD=0"
set "SILENT_MODE=0"

:parse_args
if "%~1"=="" goto :args_done
if /I "%~1"=="--rebuild" set "REBUILD=1"
if /I "%~1"=="/rebuild" set "REBUILD=1"
if /I "%~1"=="--silent" set "SILENT_MODE=1"
if /I "%~1"=="/silent" set "SILENT_MODE=1"
shift
goto :parse_args

:args_done
if not exist "logs" mkdir "logs"
if not exist "data" mkdir "data"

rem Lee el puerto desde data\config.json (por defecto 8090)
set "SERVER_PORT=8090"
for /f "usebackq delims=" %%P in (`powershell -NoProfile -ExecutionPolicy Bypass -Command "try { $c = Get-Content -Raw 'data\config.json' | ConvertFrom-Json; if ($c.port) { $c.port } else { 8090 } } catch { 8090 }"`) do set "SERVER_PORT=%%P"

rem Decide si hace falta compilar
set "NEED_BUILD=%REBUILD%"
if not exist "%EXE_PATH%" set "NEED_BUILD=1"
if not exist "%DIST_INDEX%" set "NEED_BUILD=1"

if "%NEED_BUILD%"=="1" goto :do_build
goto :install_autostart

:do_build
if "%SILENT_MODE%"=="1" (
    echo [%date% %time%] ERROR: Falta compilar el sistema. Ejecute scripts\iniciar.bat manualmente.>> "logs\service.log"
    exit /b 1
)

echo.
echo === Compilando Pase Consumible ===
echo.

rem Si estaba corriendo (por --rebuild), detener antes de sobrescribir el ejecutable
taskkill /IM pases-server.exe /T /F >nul 2>&1
taskkill /IM pases-print-agent.exe /T /F >nul 2>&1

echo [1/3] Compilando frontend...
pushd frontend
if not exist "node_modules" (
    call npm install --no-audit --no-fund
    if errorlevel 1 (
        popd
        goto :build_error
    )
)
call npm run build
if errorlevel 1 (
    popd
    goto :build_error
)
popd

echo [2/3] Compilando backend (Rust release)...
if exist ".toolchain\cargo\bin\cargo.exe" (
    set "CARGO_HOME=%ROOT_DIR%\.toolchain\cargo"
    set "RUSTUP_HOME=%ROOT_DIR%\.toolchain\rustup"
    set "CARGO_EXE=%ROOT_DIR%\.toolchain\cargo\bin\cargo.exe"
    goto :cargo_ready
)
if exist "%USERPROFILE%\.cargo\bin\cargo.exe" (
    set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
    set "CARGO_EXE=%USERPROFILE%\.cargo\bin\cargo.exe"
    goto :cargo_ready
)
where cargo >nul 2>&1
if not errorlevel 1 (
    set "CARGO_EXE=cargo"
    goto :cargo_ready
)

echo Rust/Cargo no esta instalado. Instalando automaticamente...
where winget >nul 2>&1
if not errorlevel 1 (
    winget install --id Rustlang.Rustup -e --accept-package-agreements --accept-source-agreements --silent
)
if not exist "%USERPROFILE%\.cargo\bin\cargo.exe" (
    echo Intentando descarga directa de rustup-init.exe...
    powershell -NoProfile -ExecutionPolicy Bypass -Command "[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; $tmp = Join-Path $env:TEMP 'rustup-init.exe'; Invoke-WebRequest -Uri 'https://win.rustup.rs/x86_64' -OutFile $tmp -UseBasicParsing; & $tmp -y --default-toolchain stable --profile minimal; Remove-Item $tmp -Force -ErrorAction SilentlyContinue"
)
if not exist "%USERPROFILE%\.cargo\bin\cargo.exe" (
    echo.
    echo ERROR: No se pudo instalar Rust/Cargo automaticamente.
    echo Instale Rust manualmente desde https://rustup.rs y vuelva a ejecutar scripts\iniciar.bat
    echo.
    pause
    exit /b 1
)
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
set "CARGO_EXE=%USERPROFILE%\.cargo\bin\cargo.exe"

:cargo_ready
pushd backend
"%CARGO_EXE%" build --bins --release
if errorlevel 1 (
    popd
    goto :build_error
)
popd

echo [3/3] Copiando interfaz compilada...
if not exist "backend\target\release\dist" mkdir "backend\target\release\dist"
xcopy /E /I /Y "frontend\dist\*" "backend\target\release\dist\" >nul
if errorlevel 1 goto :build_error

echo Compilacion completada.
goto :install_autostart

:build_error
echo.
echo ERROR: La compilacion no termino correctamente.
echo.
pause
exit /b 1

:install_autostart
rem Crea o actualiza el acceso directo en Inicio de Windows (sin .vbs y sin ventana al reiniciar)
powershell -NoProfile -ExecutionPolicy Bypass -Command "$s = New-Object -ComObject WScript.Shell; $st = $s.SpecialFolders('Startup'); $lnk = $s.CreateShortcut((Join-Path $st 'Pases Jardines del Lago.lnk')); $lnk.TargetPath = Join-Path $env:SystemRoot 'System32\conhost.exe'; $lnk.Arguments = '--headless cmd.exe /c scripts\iniciar.bat --silent'; $lnk.WorkingDirectory = $env:ROOT_DIR; $lnk.WindowStyle = 7; $lnk.Description = 'Servicio de Pase Consumible - Jardines del Lago'; $lnk.Save()" >nul 2>&1

rem Verifica si el servicio ya esta respondiendo
powershell -NoProfile -ExecutionPolicy Bypass -Command "try { $r = Invoke-WebRequest -UseBasicParsing -Uri ('http://127.0.0.1:' + $env:SERVER_PORT + '/api/health') -TimeoutSec 2; if ($r.StatusCode -eq 200) { exit 0 } else { exit 1 } } catch { exit 1 }" >nul 2>&1
if not errorlevel 1 (
    if "%SILENT_MODE%"=="0" (
        start "" "http://localhost:%SERVER_PORT%"
    )
    exit /b 0
)

rem Lanza el servidor completamente oculto en segundo plano
echo.>> "logs\service.log"
echo [%date% %time%] Iniciando servicio de pases...>> "logs\service.log"

if "%SILENT_MODE%"=="1" set "PASES_NO_BROWSER=1"
powershell -NoProfile -ExecutionPolicy Bypass -Command "Start-Process -FilePath 'cmd.exe' -ArgumentList '/c','backend\target\release\pases-server.exe >> logs\service.log 2>&1' -WorkingDirectory $env:ROOT_DIR -WindowStyle Hidden"

rem Si existe configuracion de Agente Puente (VPS), lo levanta oculto tambien
if exist "data\print-agent.json" if exist "backend\target\release\pases-print-agent.exe" (
    tasklist /FI "IMAGENAME eq pases-print-agent.exe" 2>nul | find /I "pases-print-agent.exe" >nul
    if errorlevel 1 (
        powershell -NoProfile -ExecutionPolicy Bypass -Command "Start-Process -FilePath 'cmd.exe' -ArgumentList '/c','backend\target\release\pases-print-agent.exe >> logs\print-agent.log 2>&1' -WorkingDirectory $env:ROOT_DIR -WindowStyle Hidden"
    )
)

rem Espera hasta 30 segundos a que /api/health responda
powershell -NoProfile -ExecutionPolicy Bypass -Command "$ok = $false; for ($i = 0; $i -lt 30; $i++) { Start-Sleep -Seconds 1; try { $r = Invoke-WebRequest -UseBasicParsing -Uri ('http://127.0.0.1:' + $env:SERVER_PORT + '/api/health') -TimeoutSec 2; if ($r.StatusCode -eq 200) { $ok = $true; break } } catch {} }; if ($ok) { exit 0 } else { exit 1 }"
if not errorlevel 1 exit /b 0

echo [%date% %time%] ERROR: El servicio no respondio en 30 segundos.>> "logs\service.log"
if "%SILENT_MODE%"=="0" (
    echo.
    echo ERROR: El servicio no respondio en el puerto %SERVER_PORT%.
    echo Revise logs\service.log para ver el detalle.
    echo.
    pause
)
exit /b 1
