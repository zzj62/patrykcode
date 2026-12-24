@echo off
setlocal
pushd "%~dp0packages\desktop" || exit /b 1
if not exist "target\debug\patrykcode.exe" (
    cargo build --locked -p opencode-desktop --bin patrykcode || exit /b 1
)
start "patrykcode" "target\debug\patrykcode.exe" --live --patrykcode
popd
