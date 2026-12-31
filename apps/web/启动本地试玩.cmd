@echo off
setlocal
cd /d "%~dp0" || exit /b 1
title Main God Space 06.1 - Local
set "MGS_WEB_ROOT="
set "MGS_WEB_PORT="
set "MGS_WEB_SAVE_DIR="
set "MGS_ROLE_AI="
set "MGS_OFFLINE=1"
set "MGS_NODE=node.exe"
where.exe node.exe >nul 2>nul
if errorlevel 1 (
  if exist "E:\DevTools\nodejs\node.exe" (
    set "MGS_NODE=E:\DevTools\nodejs\node.exe"
  ) else if exist "%ProgramFiles%\nodejs\node.exe" (
    set "MGS_NODE=%ProgramFiles%\nodejs\node.exe"
  ) else (
    echo Node.js 22 or newer is required. Please install it and open this launcher again.
    pause
    exit /b 1
  )
)
set "NO_OPEN="
if /i "%~1"=="--no-open" set "NO_OPEN=--no-open"
"%MGS_NODE%" "%~dp0open.mjs" %NO_OPEN%
if errorlevel 1 (
  echo The game could not start. Check that the entire package was extracted.
  pause
  exit /b 1
)
