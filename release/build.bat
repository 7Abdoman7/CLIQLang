@echo off
REM Builds the CLIQ binary from source (needs Rust: https://rustup.rs) and puts it in release\bin\.
setlocal

set "SCRIPT_DIR=%~dp0"
set "APP_DIR=%SCRIPT_DIR%..\my-maven-project\rust\app"

where cargo >nul 2>&1
if %errorLevel% neq 0 (
    echo ERROR: cargo ^(Rust^) is not installed or not in PATH.
    echo Install Rust from https://rustup.rs, then run this script again.
    exit /b 1
)

cargo build --release --manifest-path "%APP_DIR%\Cargo.toml"
if %errorLevel% neq 0 exit /b 1
if not exist "%SCRIPT_DIR%bin" mkdir "%SCRIPT_DIR%bin"
copy /Y "%APP_DIR%\target\release\cliq-1-0-0-cli.exe" "%SCRIPT_DIR%bin\cliq.exe" >nul
echo Built %SCRIPT_DIR%bin\cliq.exe
