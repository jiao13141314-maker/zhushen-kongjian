@echo off
call %~dp0test-core.cmd || exit /b 1
call %~dp0test-ai.cmd || exit /b 1
call %~dp0test-engine.cmd || exit /b 1
call %~dp0test-build.cmd || exit /b 1
exit /b 0
