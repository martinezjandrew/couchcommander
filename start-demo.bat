@echo off
rem Starts the Couch Commander demo in Docker, then shows the address for your phone.
title Couch Commander demo
cd /d "%~dp0"
set "PATH=%PATH%;%ProgramFiles%\Docker\Docker\resources\bin"

docker info >nul 2>&1
if not errorlevel 1 goto ready
echo Starting Docker Desktop. This can take a minute or two...
if not exist "%ProgramFiles%\Docker\Docker\Docker Desktop.exe" goto nodocker
start "" "%ProgramFiles%\Docker\Docker\Docker Desktop.exe"
set tries=0

:wait
timeout /t 5 /nobreak >nul
docker info >nul 2>&1
if not errorlevel 1 goto ready
set /a tries+=1
if %tries% lss 36 goto wait
echo.
echo Docker did not start within 3 minutes. Open Docker Desktop, accept its
echo terms if it asks, wait for "Engine running", then run this file again.
goto end

:nodocker
echo Docker Desktop was not found in its usual folder.
goto end

:ready
set "IP="
for /f "usebackq delims=" %%i in (`powershell -NoProfile -Command "(Get-NetIPConfiguration | Where-Object { $_.IPv4DefaultGateway } | Select-Object -First 1).IPv4Address.IPAddress"`) do set "IP=%%i"
if defined IP set "COUCH_URL=http://%IP%:8765"
echo Building and starting the demo. The first time can take 5 to 10 minutes...
docker compose -f docker-compose.dev.yml up -d --build --remove-orphans demo
if errorlevel 1 goto failed

echo.
echo ============================================================
echo   It is running.
echo   On your phone, on the same Wi-Fi, open:
echo.
echo       http://%IP%:8765
echo.
echo   The pretend living room is opening on this laptop.
echo   The home screen by itself: http://localhost:8090
echo   To stop it, double-click stop-demo.bat
echo ============================================================
timeout /t 3 /nobreak >nul
start "" http://localhost:8766
goto end

:failed
echo.
echo Something went wrong. Copy the text above and paste it to Claude.

:end
echo.
pause
