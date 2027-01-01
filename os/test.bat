@echo off
rem Runs the mini PC's system in a virtual machine and shows its screen in your
rem browser. Nothing is kept: every run starts fresh.
title Couch Commander OS test
cd /d "%~dp0"
for %%i in ("%~dp0..") do set "ROOT=%%~fi"
set "PATH=%PATH%;%ProgramFiles%\Docker\Docker\resources\bin"
echo Started %date% %time% in %cd% > test-log.txt

docker info >nul 2>&1
if not errorlevel 1 goto ready
echo Docker is not running. Open Docker Desktop, wait for "Engine running",
echo then run this file again.
goto end

:ready
set "IP=localhost"
for /f "usebackq delims=" %%i in (`powershell -NoProfile -Command "(Get-NetIPConfiguration | Where-Object { $_.IPv4DefaultGateway } | Select-Object -First 1).IPv4Address.IPAddress"`) do set "IP=%%i"
echo Stopping the demo, because it uses the same address...
docker compose -f ..\demo\compose.yml down >> test-log.txt 2>&1
docker rm -f couchcommander-os >nul 2>&1

rem Docker's Linux can often run virtual machines fast, but only once this part
rem of it is loaded. Harmless if it is already, or if it can't.
docker run --rm --privileged -v /lib/modules:/lib/modules:ro alpine sh -c "uname -r; grep -m1 'model name' /proc/cpuinfo; grep -owm1 -e vmx -e svm /proc/cpuinfo || echo no nested virtualization; modprobe kvm_intel || modprobe kvm_amd; ls -la /dev/kvm" >> test-log.txt 2>&1
set "KVM="
docker run --rm --device /dev/kvm nixos/nix true >> test-log.txt 2>&1
if not errorlevel 1 set "KVM=--device /dev/kvm"
echo KVM: %KVM% >> test-log.txt

echo.
echo Building the system. The first time downloads several GB, so this can take
echo half an hour or more. After that it is quick.
echo.
echo When it says STARTING THE VIRTUAL MACHINE, give it a minute or two, then open:
echo.
echo   The TV:      http://localhost:6081/vnc.html?autoconnect=1^&resize=scale
echo   Your phone:  http://%IP%:8800
echo.
echo Close this window or press Ctrl+C to stop it.
echo.
powershell -NoProfile -Command "docker run --rm --init --name couchcommander-os --cap-add DAC_READ_SEARCH %KVM% -e COUCH_URL=http://%IP%:8800 -p 127.0.0.1:6081:6081 -p 127.0.0.1:2222:2222 -p 8800:8800 -v couchcommander-nix:/nix -v \"%ROOT%:/src\" nixos/nix sh /src/os/test.sh 2>&1 | ForEach-Object { \"$_\" } | Tee-Object -Append -FilePath test-log.txt"
docker rm -f couchcommander-os >nul 2>&1
echo.
echo Stopped. If something went wrong, tell Claude: it can read test-log.txt by itself.

:end
echo.
pause
