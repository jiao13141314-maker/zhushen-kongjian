@echo off
setlocal
cd /d "%~dp0" || exit /b 1
title Main God Space v0.16.0
set "MGS_WEB_ROOT="
set "MGS_WEB_PORT="
set "MGS_WEB_GATE_PORT="
set "MGS_WEB_SAVE_DIR="
set "MGS_ROLE_AI="
set "NODE_OPTIONS="
set "NODE_PATH="
set "NO_OPEN="
if /i "%~1"=="--no-open" set "NO_OPEN=--no-open"
"%~dp0runtime\node.exe" "%~dp0choose.mjs" %NO_OPEN%
if errorlevel 1 (
 echo Please unzip the whole folder before starting the game. See README.
 if not defined NO_OPEN pause
 exit /b 1
)
