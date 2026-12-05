@echo off
REM CLIQ Quantum Computing Simulator Launcher for Windows

REM Get the directory where this script is located
set SCRIPT_DIR=%~dp0

REM Set Julia project directory to the julia folder in release
set JULIA_PROJECT_DIR=%SCRIPT_DIR%julia

REM Run CLIQ with the correct Julia project directory
java -Djulia.project.dir="%JULIA_PROJECT_DIR%" -jar "%SCRIPT_DIR%cliq-cli.jar" %*