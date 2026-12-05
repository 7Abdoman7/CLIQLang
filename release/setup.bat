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

REM Check if Java is installed
java -version >nul 2>&1
if %errorLevel% neq 0 (
    echo ERROR: Java is not installed or not in PATH.
    echo Please install Java 22 or higher from https://www.oracle.com/java/technologies/downloads/
    pause
    exit /b 1
)

echo Java found successfully.

REM Set installation directory
set "INSTALL_DIR=C:\Program Files\CLIQ"
set "WRAPPER_PATH=C:\Windows\System32\cliq.bat"

REM Create installation directory
if not exist "%INSTALL_DIR%" (
    echo Creating installation directory: %INSTALL_DIR%
    mkdir "%INSTALL_DIR%"
) else (
    echo Installation directory exists, will overwrite previous version...
)

REM Copy files
echo Copying CLIQ files...
copy "cliq-cli.jar" "%INSTALL_DIR%\" >nul
if %errorLevel% neq 0 (
    echo ERROR: Failed to copy CLIQ jar file.
    echo Make sure cliq-cli.jar is in the same directory as this setup script.
    pause
    exit /b 1
)

REM Create wrapper script
echo Creating CLIQ wrapper script...
(
echo @echo off
echo setlocal
echo.
echo REM Check if file argument is provided
echo if "%%~1"=="" (
echo     echo Usage: cliq "file.cliq" [args...]
echo     exit /b 1
echo ^)
echo.
echo REM Set paths
echo set "CLIQ_DIR=%INSTALL_DIR%"
echo set "JAR_FILE=%%CLIQ_DIR%%\cliq-cli.jar"
echo set "INPUT_FILE=%%~1"
echo shift
echo.
echo REM Check if input file exists
echo if not exist "%%INPUT_FILE%%" (
echo     echo ERROR: Input file not found: %%INPUT_FILE%%
echo     exit /b 1
echo ^)
echo.
echo REM Check if CLIQ installation exists
echo if not exist "%%JAR_FILE%%" (
echo     echo ERROR: CLIQ not found at %%CLIQ_DIR%%
echo     echo Please run setup.bat to install CLIQ.
echo     exit /b 1
echo ^)
echo.
echo REM Run CLIQ
echo java -jar "%%JAR_FILE%%" "%%INPUT_FILE%%" %%*
) > "%WRAPPER_PATH%"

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
