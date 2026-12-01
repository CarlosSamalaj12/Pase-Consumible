@echo off
powershell -NoProfile -ExecutionPolicy Bypass -Command ^
  "try { $r = Invoke-WebRequest -UseBasicParsing -Uri 'http://127.0.0.1:8090/api/health' -TimeoutSec 4; Write-Host ('Servicio activo. HTTP ' + $r.StatusCode + ' - ' + $r.Content) } catch { Write-Host 'Servicio detenido o sin respuesta en el puerto 8090.'; exit 1 }"
