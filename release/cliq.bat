@echo off
setlocal

REM Check if file argument is provided
if "%~1"=="" (
    echo Usage: cliq "file.cliq" [args...]
    exit /b 1
)

REM Set paths
set "CLIQ_DIR=C:\Program Files\CLIQ"
set "JAR_FILE=%CLIQ_DIR%\cliq-cli.jar"
set "INPUT_FILE=%~1"
shift

REM Check if input file exists
if not exist "%INPUT_FILE%" (
    echo ERROR: Input file not found: %INPUT_FILE%
    exit /b 1
)

REM Check if CLIQ installation exists
if not exist "%JAR_FILE%" (
    echo ERROR: CLIQ not found at %CLIQ_DIR%
    echo Please run setup.bat to install CLIQ.
    exit /b 1
)

REM Run CLIQ
java -jar "%JAR_FILE%" "%INPUT_FILE%" %*
