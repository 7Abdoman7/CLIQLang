@echo off
REM Runs CLIQ from this folder without installing it (builds it first if needed).
set "SCRIPT_DIR=%~dp0"
if not exist "%SCRIPT_DIR%bin\cliq.exe" (
    call "%SCRIPT_DIR%build.bat"
    if errorlevel 1 exit /b 1
)
"%SCRIPT_DIR%bin\cliq.exe" %*
