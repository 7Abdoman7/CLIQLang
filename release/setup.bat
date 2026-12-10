@echo off
setlocal enabledelayedexpansion

echo CLIQ Setup Script for Windows
echo ==============================

REM Check if running as administrator
net session >nul 2>&1
if %errorLevel% neq 0 (
    echo ERROR: This script must be run as Administrator.
    echo Please right-click and select "Run as administrator".
    pause
    exit /b 1
)

set "SCRIPT_DIR=%~dp0"

REM Use the binary in bin\, or build it from source
if not exist "%SCRIPT_DIR%bin\cliq.exe" (
    echo No prebuilt binary in %SCRIPT_DIR%bin, building CLIQ from source...
    call "%SCRIPT_DIR%build.bat"
    if errorlevel 1 (
        pause
        exit /b 1
    )
)

REM Set installation directory
set "INSTALL_DIR=C:\Program Files\CLIQ"

if not exist "%INSTALL_DIR%" (
    echo Creating installation directory: %INSTALL_DIR%
    mkdir "%INSTALL_DIR%"
)

echo Copying CLIQ...
copy /Y "%SCRIPT_DIR%bin\cliq.exe" "%INSTALL_DIR%\" >nul
if %errorLevel% neq 0 (
    echo ERROR: Failed to copy cliq.exe to %INSTALL_DIR%.
    pause
    exit /b 1
)

REM Remove the wrapper older versions installed (it ran the Java jar)
if exist "C:\Windows\System32\cliq.bat" del "C:\Windows\System32\cliq.bat"

REM Add to PATH if not already there
echo Checking PATH...
echo %PATH% | findstr /C:"C:\Program Files\CLIQ" >nul
if %errorLevel% neq 0 (
    echo Adding CLIQ to system PATH...
    setx PATH "%PATH%;%INSTALL_DIR%" /M >nul
    if %errorLevel% neq 0 (
        echo WARNING: Failed to add to system PATH. You may need to add it manually.
    ) else (
        echo CLIQ added to PATH successfully.
    )
) else (
    echo CLIQ is already in PATH.
)

echo.
echo Installation completed successfully!
echo.
echo You can now use CLIQ from anywhere:
echo   cliq "your-file.cliq"
echo.
echo Note: You may need to restart your command prompt for PATH changes to take effect.
echo.
pause
