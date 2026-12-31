@echo off
rem Can Rust (https://rustup.rs) va Visual Studio Build Tools co "Desktop development with C++"
cd /d "%~dp0"
cargo build --release || (pause & exit /b 1)
copy /y target\release\mouse-cursor.exe . >nul
echo Xong: %~dp0mouse-cursor.exe
pause
