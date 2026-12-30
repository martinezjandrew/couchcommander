@echo off
rem Starts the Couch Commander demo in Docker, then shows the address for your phone.
title Couch Commander demo
cd /d "%~dp0"
set "PATH=%PATH%;%ProgramFiles%\Docker\Docker\resources\bin"
set "DC=docker compose -f docker-compose.dev.yml"
echo Started %date% %time% in %cd% > demo-log.txt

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
if defined IP set "COUCH_URL=http://%IP%:8800"

echo Stopping any older demo...
docker ps -a >> demo-log.txt 2>&1
%DC% down --remove-orphans >> demo-log.txt 2>&1

echo Building. The first time can take 10 minutes or more...
powershell -NoProfile -Command "cmd /c '%DC% --progress plain build demo 2>&1' | Tee-Object -FilePath build-log.txt; exit $LASTEXITCODE"
if errorlevel 1 goto failed
%DC% up -d demo >> demo-log.txt 2>&1
if errorlevel 1 goto failed

echo Checking that it answers...
set tries=0
:check
timeout /t 2 /nobreak >nul
curl.exe -s -m 3 http://127.0.0.1:8800/ > "%TEMP%\couch-page.txt" 2>nul
findstr /c:"Couch Commander" "%TEMP%\couch-page.txt" >nul && goto running
set /a tries+=1
if %tries% lss 15 goto check
echo The new remote is not answering on port 8800. >> demo-log.txt
findstr /i "<title" "%TEMP%\couch-page.txt" >> demo-log.txt
goto failed

:running
echo The new remote is answering. >> demo-log.txt
%DC% ps -a >> demo-log.txt 2>&1
echo.
echo ============================================================
echo   Couch Commander is running.
echo   On your phone, on the same Wi-Fi, open:
echo.
echo       http://%IP%:8800
echo.
echo   The pretend living room is opening on this laptop.
echo   The home screen by itself: http://localhost:8090
echo   To stop it, double-click stop-demo.bat
echo ============================================================
timeout /t 3 /nobreak >nul
start "" http://localhost:8766
goto end

:failed
echo FAILED >> demo-log.txt
%DC% ps -a >> demo-log.txt 2>&1
%DC% logs --tail 60 demo >> demo-log.txt 2>&1
echo.
echo Something went wrong. Tell Claude: it can read the logs by itself.

:end
echo.
pause
