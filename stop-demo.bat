@echo off
cd /d "%~dp0"
set "PATH=%PATH%;%ProgramFiles%\Docker\Docker\resources\bin"
docker compose -f docker-compose.dev.yml rm -s -f demo
pause
