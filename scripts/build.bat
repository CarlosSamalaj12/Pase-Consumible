@echo off
setlocal
cd /d "%~dp0.."

echo [1/4] Instalando dependencias del frontend...
pushd frontend
call npm install --no-audit --no-fund
if errorlevel 1 goto :error
echo [2/4] Compilando frontend...
call npm run build
if errorlevel 1 goto :error
popd

echo [3/4] Compilando backend en modo release...
if exist ".toolchain\cargo\bin\cargo.exe" (
    set "CARGO_HOME=%CD%\.toolchain\cargo"
    set "RUSTUP_HOME=%CD%\.toolchain\rustup"
    set "CARGO_EXE=%CD%\.toolchain\cargo\bin\cargo.exe"
) else (
    set "CARGO_EXE=cargo"
)
pushd backend
"%CARGO_EXE%" build --bins --release
if errorlevel 1 goto :error
popd

echo [4/4] Copiando interfaz junto al ejecutable...
if not exist "backend\target\release\dist" mkdir "backend\target\release\dist"
xcopy /E /I /Y "frontend\dist\*" "backend\target\release\dist\" >nul
if errorlevel 1 goto :error

echo.
echo Compilacion completada.
echo Inicie el servicio con scripts\start-service.bat
echo.
pause
exit /b 0

:error
echo.
echo ERROR: la compilacion no termino correctamente.
pause
exit /b 1
