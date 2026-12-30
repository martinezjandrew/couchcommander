@echo off
rem Makes couchcommander-usb.iso, the USB stick image that installs the mini PC.
title Couch Commander USB image
cd /d "%~dp0"
set "PATH=%PATH%;%ProgramFiles%\Docker\Docker\resources\bin"
echo Started %date% %time% in %cd% > usb-log.txt

docker info >nul 2>&1
if not errorlevel 1 goto ready
echo Docker is not running. Open Docker Desktop, wait for "Engine running",
echo then run this file again.
goto end

:ready
echo Building the USB image. The first time downloads several GB, so this can
echo take an hour or so. You can keep using the computer.
echo.
if exist couchcommander-usb.iso del couchcommander-usb.iso
powershell -NoProfile -Command "docker run --rm --name couchcommander-usb -v couchcommander-nix:/nix -v \"${PWD}:/src\" nixos/nix sh /src/nixos/build-usb.sh 2>&1 | ForEach-Object { \"$_\" } | Tee-Object -Append -FilePath usb-log.txt"
if not exist couchcommander-usb.iso goto failed
echo.
echo   Done: couchcommander-usb.iso is in this folder.
echo   Next: SETUP.md, stage 1.
goto end

:failed
echo FAILED >> usb-log.txt
echo.
echo Something went wrong. Tell Claude: it can read usb-log.txt by itself.

:end
echo.
pause
