@echo off
setlocal
cd /d "%~dp0"

set "DATABASE_ANSWERS=.local\pgsql\bin\pg_isready.exe --quiet --host 127.0.0.1 --port 5433"
set "PAGE_ANSWERS=curl.exe --silent --fail --output nul"
set "WAIT_A_MINUTE=--retry 60 --retry-delay 1 --retry-max-time 60 --retry-connrefused"
set "SERVER_HEALTH_PAGE=http://127.0.0.1:8080/health"
set "WEBSITE_PAGE=http://localhost:5173/BattleSim/"

if not exist ".local\postgres-data" (
    echo The database does not exist yet. Follow "Run it on your computer" in README.md once.
    pause
    exit /b 1
)
if not exist "server\.env" (
    echo server\.env does not exist yet. Follow "Run it on your computer" in README.md once.
    pause
    exit /b 1
)

echo [1/4] Database
%DATABASE_ANSWERS% || start "BattleSim database" /min /wait powershell -NoProfile -ExecutionPolicy Bypass -File server\scripts\Database.ps1 -Action Start
%DATABASE_ANSWERS% || (
    echo The database did not start. Its log is .local\postgres.log
    pause
    exit /b 1
)

echo [2/4] Server
set "IS_SERVER_RUNNING=no"
set "HAS_BUILD_FAILED="
%PAGE_ANSWERS% %SERVER_HEALTH_PAGE% && set "IS_SERVER_RUNNING=yes"
if %IS_SERVER_RUNNING%==yes echo The server was already running. To load new code, close its window and run this again.
if %IS_SERVER_RUNNING%==no (
    pushd server
    cargo build -p api || set "HAS_BUILD_FAILED=yes"
    popd
)
if defined HAS_BUILD_FAILED (
    echo The server did not compile.
    pause
    exit /b 1
)
if %IS_SERVER_RUNNING%==no start "BattleSim server" /d server cmd /k cargo run -p api

echo [3/4] Website
set "HAS_INSTALL_FAILED="
if not exist "web\node_modules" (
    pushd web
    call npm install || set "HAS_INSTALL_FAILED=yes"
    popd
)
if defined HAS_INSTALL_FAILED (
    echo The packages of the website were not installed.
    pause
    exit /b 1
)
%PAGE_ANSWERS% %WEBSITE_PAGE% || start "BattleSim website" /d web cmd /k npm run dev -- --strictPort

echo [4/4] Browser
%PAGE_ANSWERS% %WAIT_A_MINUTE% %SERVER_HEALTH_PAGE% || (
    echo The server does not answer. Its window shows why.
    pause
    exit /b 1
)
%PAGE_ANSWERS% %WAIT_A_MINUTE% %WEBSITE_PAGE% || (
    echo The website does not answer. Its window shows why.
    pause
    exit /b 1
)
start "" "%WEBSITE_PAGE%"
