@echo off
setlocal
set "ROOT=%TEMP%\luma_build_641"
if not exist "%~dp0work\rustup\toolchains\stable-x86_64-pc-windows-gnu\bin\rustc.exe" (
  echo This local build requires the project toolchain. For MSVC builds see README.md.
  exit /b 1
)
if not exist "%ROOT%\" mklink /J "%ROOT%" "%~dp0." || exit /b 1
if not exist "%ROOT%\src\panel.rs" exit /b 1
set "CARGO_HOME=%ROOT%\work\cargo"
set "RUSTUP_HOME=%ROOT%\work\rustup"
set "TOOLCHAIN=%RUSTUP_HOME%\toolchains\stable-x86_64-pc-windows-gnu"
set "CARGO_TARGET_DIR=%TEMP%\luma_target_641"
set "RUSTFLAGS=--sysroot=%TOOLCHAIN% -Clink-self-contained=yes"
set "PATH=%TOOLCHAIN%\bin;%ROOT%\work\mingw64\bin;%CARGO_HOME%\bin;%PATH%"
pushd "%~dp0" || exit /b 1
cargo test --locked --release || exit /b 1
cargo build --locked --release || exit /b 1
if /I "%~1"=="--check" goto done
if not exist dist mkdir dist
for %%F in (Luma.ico LICENSE THIRD-PARTY.txt) do copy /Y "%%F" dist\ >nul || exit /b 1
copy /Y "docs\guide.md" "dist\README.md" >nul || exit /b 1
copy /Y "%CARGO_TARGET_DIR%\release\luma-start.exe" dist\ || exit /b 1
:done
popd
echo Build complete.
