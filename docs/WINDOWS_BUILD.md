# Windows 10/11 x64 Build & Packaging Guide

---

## 1. Prerequisites

1. **OS**: Windows 10 or Windows 11 (x64).
2. **Rust Toolchain**: **Rust 1.85 or newer** (required by `edition = "2024"` in `Cargo.toml` and `vendor/gpui-pre-windows/Cargo.toml`).
   - Install via [rustup.rs](https://rustup.rs) targeting `x86_64-pc-windows-msvc`.
3. **MSVC Build Tools & Windows SDK**:
   - Visual Studio 2022 (or Build Tools) with **Desktop development with C++**, **MSVC v143 x64/x86 build tools**, and **Windows 10/11 SDK** (required by `gpui-pre-windows`, `rusqlite` bundled C build, `rquickjs` C build, and `embed-resource`).
4. **Static C Runtime Configuration**:
   - Already configured in `.cargo/config.toml`:
     ```toml
     [target.x86_64-pc-windows-msvc]
     rustflags = ["-C", "target-feature=+crt-static"]
     ```
   - This links `VCRUNTIME` statically so the app runs on clean Windows PCs without the Visual C++ Redistributable.
5. **Runtime Media DLLs (`libmpv-2.dll` + optional `vulkan-1.dll`)**:
   - **Building & `cargo test`** do **not** require `libmpv-2.dll` at compile time (`libloading` loads it at runtime).
   - **Running the app** requires `libmpv-2.dll` next to the `.exe` or in `third_party/mpv/libmpv-2.dll`.
   - On this workstation, `D:\Project-Code\tools\mpv-dev\libmpv-2.dll` (121,108,480 bytes) is already available locally and can be copied into `third_party/mpv/libmpv-2.dll` for local runs and packaging.
   - CI (`.github/workflows/windows.yml`) uses `shinchiro/mpv-winbuild-cmake` (`20261111`, SHA-256 verified) and builds Khronos `Vulkan-Loader` `v1.3.296` (`third_party/vulkan/vulkan-1.dll`) via `cmake -A x64`.
6. **Installer Packaging (Optional)**:
   - [Inno Setup 6](https://jrsoftware.org/isinfo.php) (`ISCC.exe`) for building the per-user Windows installer (`dist/TiyaTube-Setup.exe`).

---

## 2. Current Host Environment Findings (At Audit Time)

Checked on this Windows machine during repository audit:
- `git` `2.45.1.windows.1`: **Installed**.
- `cmake`: **Installed** (`C:\Program Files\CMake\bin\cmake.exe`).
- `C:\Windows\System32\vulkan-1.dll`: **Present**.
- `D:\Project-Code\tools\mpv-dev\libmpv-2.dll`: **Present**.
- `rustc` / `cargo` / `rustup`: **Not found on `PATH` or `%USERPROFILE%\.cargo\bin`**.
- `Visual Studio` / `Windows Kits` / `ISCC.exe`: **Not found in standard `Program Files` paths**.

> **Action Required Before Compiling**: Before Phase 0 builds can be run locally, install Visual Studio Build Tools (C++ workload + Windows SDK) and Rust (`rustup` stable MSVC) on this workstation (or run builds in a VS Developer PowerShell / CI runner).

---

## 3. Build, Run & Test Commands

### Compile (Debug & Release)
```powershell
# Verify compilation & unit tests (does not require libmpv-2.dll)
cargo test --locked

# Release build (matches CI)
cargo build --release --locked
cargo test --release --locked
```

### Stage Runtime DLLs & Run Locally
```powershell
New-Item -ItemType Directory -Force third_party\mpv | Out-Null
Copy-Item "D:\Project-Code\tools\mpv-dev\libmpv-2.dll" "third_party\mpv\libmpv-2.dll"

# Run with isolated test profile so personal %APPDATA% is untouched
$env:TIYATUBE_DATA_DIR = "$PWD\target\dev-profile"
cargo run --release
```

### Diagnostics Environment Variables
- `TIYATUBE_DATA_DIR=<dir>` (and legacy `STREAMTUBE_DATA_DIR`): override SQLite/settings directory.
- `TIYATUBE_PERF=1` (legacy `STREAMTUBE_PERF=1`): print startup timings and 2-second FPS/render diagnostics.
- `TIYATUBE_MPV_LOG=<file>` (legacy `STREAMTUBE_MPV_LOG`): write libmpv diagnostics.
- `TIYATUBE_PLAYBACK_TIMING=1` (legacy `STREAMTUBE_PLAYBACK_TIMING`): log open/seek-to-first-frame latency.

---

## 4. Packaging (Installer & Portable ZIP)

Following `.github/workflows/windows.yml` (updated for TiyaTube):

1. **Build Release Binary**:
   ```powershell
   cargo build --release --locked
   ```
   Output: `target\release\tiyatube.exe` (with embedded `assets\tiyatube.rc` icon resources `1`, `101..107`).
2. **Stage Third-Party DLLs**:
   - `third_party\mpv\libmpv-2.dll`
   - `third_party\vulkan\vulkan-1.dll` + `third_party\vulkan\LICENSE.txt` (Khronos Vulkan-Loader `v1.3.296`, built with `cmake -S vulkan-loader -B vulkan-loader/build -A x64 -D UPDATE_DEPS=ON -D BUILD_TESTS=OFF -D CMAKE_BUILD_TYPE=Release`).
3. **Verify DLL Load**:
   Verify both `third_party\vulkan\vulkan-1.dll` and `third_party\mpv\libmpv-2.dll` succeed with Win32 `LoadLibraryW`.
4. **Build Inno Setup Installer**:
   ```powershell
   & "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe" /DAppVersion=<version> installer\tiyatube.iss
   ```
   Produces `dist\TiyaTube-Setup.exe` (per-user `{localappdata}\Programs\TiyaTube`, registers `tiyatube://`, supports `/PORTABLEUPDATE=1`).
5. **Build Portable ZIP**:
   Bundle `tiyatube.exe`, `libmpv-2.dll`, `README.md`, `LICENSE.txt`, empty marker `tiyatube.portable`, and `vulkan\{vulkan-1.dll, LICENSE.txt}` into `dist\TiyaTube-<version>-windows-x64.zip`.
