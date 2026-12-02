# TiyaTube v1.0.3 — Release Notes

TiyaTube is a native desktop media and YouTube client for **Windows (x64 & ARM64)**, **macOS (Apple Silicon)**, and **Linux (x86_64)** authored by **Rituraj** ([github.com/jcksprwx/TiyaTube](https://github.com/jcksprwx/TiyaTube)), written in Rust with GPU-accelerated GPUI rendering, SQLite persistence, and isolated `libmpv` playback. Built upon Stream Tube Desktop by Avaneesh Inamdar under the MIT License.

---

## What's New in v1.0.3

- **Updated Windows App & Shortcut Icons**: Regenerated all 7 accent `.png` and `.ico` variants (`assets/accent/`, including resource `101`) from the new TiyaTube logo so the window titlebar, taskbar, Start Menu, and Desktop shortcuts display the updated icon.
- **Auto-Updater Architecture Fix**: Fixed `pick_asset` in `src/updater.rs` to distinguish `TiyaTube-Setup.exe` (x64) from `TiyaTube-Setup-arm64.exe` (ARM64) by `target_arch` instead of picking alphabetically.
- **Website Updates**: Added `TiyaTube-1.0.3-macos-arm64.dmg` and updated platform links and animations on `tiyatube.pages.dev`.
- **Full Cross-Platform Automated Release**: Builds and publishes **Windows x64**, **Windows ARM64**, **macOS ARM64 (`.dmg`)**, and **Linux x86_64** (`AppImage`, `.deb`, `.rpm`, `.tar.gz`).

---

## Previous Release (v1.0.2)

### Platforms & Automated Releases
- **Windows x64** (`TiyaTube-Setup.exe`, `TiyaTube-Windows-x64.zip`)
- **Windows ARM64** (`TiyaTube-Setup-arm64.exe`, `TiyaTube-Windows-arm64.zip`) — native `aarch64-pc-windows-msvc` build with bundled ARM64 `libmpv-2.dll` and `vulkan-1.dll`
- **macOS ARM64 (Apple Silicon)** (`TiyaTube-1.0.2-macos-arm64.dmg`) — `TiyaTube.app` bundle with bundled `libmpv.2.dylib`
- **Linux x86_64** (`TiyaTube-1.0.2-linux-x86_64.tar.gz`, `.deb`, `.rpm`, `.AppImage`)

### Fixes & Improvements
- **Playback & Network Reliability**:
  - Retry bot-checked videos over the alternate IP family (`IPv4` / `IPv6`).
  - Keep `302 Found` CDN fallback in the local stream proxy with a 10s idle read timeout and 200ms retries.
  - Fix autoplay, SponsorBlock mute handling, mini player behavior, and lower playback CPU/GPU load.
- **Watch History & Sync**:
  - Send watch-history pings to `www` using the live client version.
  - Ignore delayed local watchtime echoes when syncing remote history so paused playback does not rewind.
- **UI & Window Management**:
  - Fix clipped right-to-left (RTL) video titles on Linux (`gpui-pre-wgpu`).
  - Keep window `rem_size` synced with `ui_scale` across cached frames.
  - Hide the mini player automatically when playback finishes (EOF).
  - Restore window position, size, and target display accurately across restarts (including multi-DPI monitors).
  - Support macOS `.app` bundled `libmpv.2.dylib`, `process_alive` (`kill -0`), and `.dmg` updater asset matching.

---

## Previous Release (v1.0.1)

- Added **TiyaMusic** project link ([github.com/jcksprwx/TiyaMusic](https://github.com/jcksprwx/TiyaMusic)) in **Settings → About**
- Version bump to `1.0.1` for over-the-air GitHub Auto-Update verification (`v1.0.0` → `v1.0.1`)

## Highlights & Features

1. **Full TiyaTube Identity & Non-Destructive Data Migration**
   - Branded executable `tiyatube.exe`, bundle ID `com.tiyatube.desktop`, URL protocol `tiyatube://` (with legacy `streamtube://` support), per-user data directory `%APPDATA%\TiyaTube`, red/violet dark identity, custom icons, and startup splash screen.
   - Automatic safe copy migration from legacy `%APPDATA%\StreamTube` to `%APPDATA%\TiyaTube` without deleting original Stream Tube data.

2. **Original Feature Parity & Regression Fixes**
   - Preserves all core YouTube features (Home, Explore, Search + filters, Shorts + preload, Subscriptions, Channels, Playlists, TV OAuth / browser cookie auth), Comments/Replies, Live Streams & Chat, History/Watch Later/Liked, `libmpv` playback with hardware decoding, SponsorBlock, DeArrow, Return YouTube Dislike, Proxy & Content Filters, `yt-dlp`/FFmpeg downloads, system tray, SMTC media controls, tabs, and floating PiP.
   - Includes 8 source-level regression fixes (SponsorBlock viewed ping status handling, fullscreen `Escape` menu precedence, DeArrow branding on direct Watch navigation, download dropdown speed/ETA display, background tab labels, Settings download folder confirmation, Shorts account comments, and key-dismissible splash screen).

3. **Native Local Media Library** (`src/local_library.rs`, `src/ui/pages/local_library.rs`)
   - Import individual video/audio files (MP4, MKV, MOV, AVI, WebM, MP3, FLAC, WAV, AAC, M4A) or scan nested folders with hidden/system directory exclusion, cancellation support, and missing-file detection.
   - SQLite schema v2 persistence (`local_folders`, `local_media`, local playlists, favourites, resume position, recently played).
   - Cached thumbnail generation, track/sidecar subtitle selection, grid & list views, search, sorting, and integrated `libmpv` playback without deleting or modifying original media files.

4. **Advanced Keyboard Shortcut Manager** (`src/shortcuts.rs`, *Settings → Keyboard Shortcuts*)
   - 50 customizable actions across **General**, **Player**, **Local Library**, and **Multi-Window** categories.
   - **Default**, **Media**, and **Custom** profiles, live key capture (`Ctrl`/`Alt`/`Shift` combinations + Russian layout mapping), conflict detection & resolution, invalid binding rejection, instant live application, SQLite persistence, and JSON import/export.

5. **Multiple Independent Native Player Windows** (`src/window_manager.rs`, `src/ui/player_window.rs`)
   - Dedicated `WindowManager` and `PlayerSession` architecture supporting concurrent native windows (default max: **3**, configurable `1–6`), each with its own isolated `libmpv` engine, source (local file or YouTube), position, speed, volume, subtitle track, audio track, queue, always-on-top pin, and independent fullscreen.
   - Remembers per-slot window positions and sizes, safely isolates failures/closures, and monitors process CPU, working-set RAM, active `libmpv` engines, and HWDec status.

6. **Theme Studio & Enhanced Navigation** (`src/theme.rs`, *Settings → Theme Studio*)
   - 4 modes (**Dark**, **Light**, **Windows system**, **Custom**) and 6 curated presets (**TiyaTube Red**, **Midnight**, **Violet**, **Ocean**, **Light**, **Windows Native**).
   - Live editor + `#RRGGBB` hex inputs for Primary Accent, Secondary Accent, Background, Sidebar, Cards, Text, Borders, Hover, and Selection, plus Layout Density, Sidebar Width (`180–320 px`), Card Radius, Thumbnail Radius, Save/Rename/Duplicate/Delete, JSON Import/Export, and Restore Defaults.
   - Expanded sidebar navigation exposing Home, Shorts, Subscriptions, Explore, Music, Local Library, History, Watch Later, Liked Videos, Downloads, Playlists, and Settings.

---

## Packaging & System Requirements

- **OS**: Windows 10 or Windows 11 (x64)
- **Packages** (produced by `tools/build_windows_release.ps1` or GitHub Actions `windows.yml`):
  - `TiyaTube-Setup.exe` — Per-user Inno Setup 6 installer (`%LOCALAPPDATA%\Programs\TiyaTube`, registers `tiyatube://`, preserves `%APPDATA%\TiyaTube` on uninstall)
  - `TiyaTube-Windows-x64.zip` — Self-contained portable archive with `tiyatube.portable` marker
  - `SHA256SUMS.txt` — SHA-256 verification checksums
- **Bundled Runtime Dependencies**:
  - Static MSVC C runtime (`+crt-static` in `.cargo/config.toml` — no Visual C++ Redistributable required)
  - `libmpv-2.dll` (placed alongside `tiyatube.exe`)
  - Optional `vulkan\vulkan-1.dll` (Khronos Vulkan Loader fallback when host GPU drivers omit it)
  - QuickJS (`rquickjs`) + `yt.solver` JS challenge assets embedded in binary
  - License notices (`LICENSE`, third-party notices)

---

## Build & Verification Summary

- **Auto-Update**: Checks `https://api.github.com/repos/jcksprwx/TiyaTube/releases/latest` (and `/releases?per_page=15` fallback) and verifies SHA-256 before launching `TiyaTube-Setup.exe`.
- **Unit Tests**: `cargo test` passed (**133 passed; 0 failed; 30 ignored** network/live-UI tests).
- **Windows Release Packaging**: Built with Rust (`x86_64-pc-windows-gnu`), `libmpv-2.dll`, and Inno Setup 6 (`TiyaTube-Setup.exe`, `TiyaTube-Windows-x64.zip`, `SHA256SUMS.txt`).

---

## Licensing & Attribution

TiyaTube is authored by **Rituraj** ([github.com/jcksprwx/TiyaTube](https://github.com/jcksprwx/TiyaTube)) and licensed under the **MIT License** (`LICENSE`). Preserves upstream attribution to **Avaneesh Inamdar** (Stream Tube Desktop) and third-party notices for libmpv, Khronos Vulkan Loader, SmartTube/ExoPlayer subtitle utilities (`third_party/smarttube-subtitles/`), yt-dlp EJS (`third_party/ejs/`), QuickJS, SQLite, and GPUI.
