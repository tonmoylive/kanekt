@echo off
REM Kanekt — one-click Windows build. Double-click this file.
REM Needs: Rust (stable, from https://rustup.rs) and Node.js 20+ in PATH.
setlocal
echo === Kanekt Windows build ===
where cargo >nul 2>&1 || (echo ERROR: Rust/cargo not found. Install from https://rustup.rs and reopen this file. & pause & exit /b 1)
where node >nul 2>&1 || (echo ERROR: Node.js not found. Install Node.js 20+ from https://nodejs.org and reopen this file. & pause & exit /b 1)
where npm >nul 2>&1 || (echo ERROR: npm not found. & pause & exit /b 1)
echo [1/4] Installing frontend dependencies...
call npm install || (echo npm install failed. & pause & exit /b 1)
echo [2/4] Installing Tauri CLI (if needed)...
call npx --yes @tauri-apps/cli --version >nul 2>&1
echo [3/4] Building Kanekt (this takes a few minutes on first run)...
call npm run tauri build || (echo Build failed — see the error above. & pause & exit /b 1)
echo [4/4] Copying portable exe...
if not exist dist-windows mkdir dist-windows
copy /Y src-tauri\target\release\Kanekt.exe dist-windows\Kanekt.exe
echo.
echo DONE. Portable exe: dist-windows\Kanekt.exe
echo Copy it anywhere and double-click — no install needed.
echo First run: allow Kanekt in the Windows Firewall prompt (Private networks).
pause
