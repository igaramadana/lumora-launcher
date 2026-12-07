@echo off
setlocal enabledelayedexpansion
title Lumora Launcher - Production Build

cd /d "%~dp0"

echo [Lumora Launcher] Setting up MSVC + Rust toolchain...

set "VCVARS="
if exist "C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Auxiliary\Build\vcvars64.bat" (
    set "VCVARS=C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Auxiliary\Build\vcvars64.bat"
) else if exist "C:\Program Files\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat" (
    set "VCVARS=C:\Program Files\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat"
) else if exist "C:\Program Files\Microsoft Visual Studio\2022\Professional\VC\Auxiliary\Build\vcvars64.bat" (
    set "VCVARS=C:\Program Files\Microsoft Visual Studio\2022\Professional\VC\Auxiliary\Build\vcvars64.bat"
) else if exist "C:\Program Files\Microsoft Visual Studio\2022\Enterprise\VC\Auxiliary\Build\vcvars64.bat" (
    set "VCVARS=C:\Program Files\Microsoft Visual Studio\2022\Enterprise\VC\Auxiliary\Build\vcvars64.bat"
)

if defined VCVARS (
    call "!VCVARS!" >nul
) else (
    set "MSVC=C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Tools\MSVC\14.44.35207"
    set "SDK=C:\Program Files (x86)\Windows Kits\10"
    set "SDKVER=10.0.26100.0"
    set "PATH=!MSVC!\bin\Hostx64\x64;!SDK!\bin\!SDKVER!\x64;!PATH!"
    set "LIB=!MSVC!\lib\x64;!SDK!\Lib\!SDKVER!\ucrt\x64;!SDK!\Lib\!SDKVER!\um\x64;!LIB!"
    set "INCLUDE=!MSVC!\include;!SDK!\Include\!SDKVER!\ucrt;!SDK!\Include\!SDKVER!\um;!SDK!\Include\!SDKVER!\shared;!INCLUDE!"
)

set "PATH=%USERPROFILE%\.cargo\bin;!PATH!"

where cargo >nul 2>&1
if errorlevel 1 (
    echo [ERROR] Cargo was not found. Make sure Rust is installed in %USERPROFILE%\.cargo\bin
    pause
    exit /b 1
)

where pnpm >nul 2>&1
if errorlevel 1 (
    echo [ERROR] pnpm was not found in PATH.
    pause
    exit /b 1
)

if not exist "node_modules" (
    echo [Lumora Launcher] Installing frontend dependencies...
    call pnpm install
    if errorlevel 1 (
        echo [ERROR] pnpm install failed.
        pause
        exit /b 1
    )
)

echo [Lumora Launcher] Building production binary and NSIS installer...
call pnpm tauri build

if errorlevel 1 (
    echo.
    echo [ERROR] Production build failed with error code %errorlevel%.
    pause
    exit /b %errorlevel%
)

echo.
echo [Lumora Launcher] Build complete!
echo   Portable EXE : src-tauri\target\release\lumora-launcher.exe
echo   NSIS Setup   : src-tauri\target\release\bundle\nsis\
echo.

if exist "src-tauri\target\release\bundle\nsis" (
    start "" "src-tauri\target\release\bundle\nsis"
)

pause
endlocal
