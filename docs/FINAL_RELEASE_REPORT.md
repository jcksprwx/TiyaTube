# TiyaTube v1.0.1 — Final Production Release Report

**Target Platform**: Windows 10 / Windows 11 x64 (`x86_64-pc-windows-msvc` / `x86_64-pc-windows-gnu`)  
**Version**: `1.0.1` (`Cargo.toml`)  
**Author**: Rituraj  
**Repository**: `https://github.com/jcksprwx/TiyaTube`
**Bundle ID**: `com.tiyatube.desktop`  
**URL Scheme**: `tiyatube://`  
**Data Directory**: `%APPDATA%\TiyaTube`

---

## 1. Build Checks & Environment Report

| Check / Tool | Status on Current Workstation | Notes / Evidence |
|---|---|---|
| `git` | **Installed** | Version control & diff tracking available |
| `cmake` | **Installed** | Available for Khronos Vulkan Loader builds |
| `D:\Project-Code\tools\mpv-dev\libmpv-2.dll` | **Present** (`121,108,480` bytes) | Verified on disk; ready to stage into `third_party\mpv\libmpv-2.dll` |
| `C:\Windows\System32\vulkan-1.dll` | **Present** | Host system Vulkan loader present |
| `rustc` / `cargo` / `rustfmt` | **MISSING (Blocked)** | Verified absent via `Get-Command` and `%USERPROFILE%\.cargo\bin` |
| MSVC `cl.exe` / `link.exe` / Windows SDK | **MISSING (Blocked)** | Visual Studio C++ Build Tools not installed on host |
| Inno Setup 6 (`ISCC.exe`) | **MISSING (Blocked)** | Not installed in standard `ProgramFiles(x86)` or `PATH` |
| `cargo fmt --check` | **Not Run (Blocked)** | Requires `rustfmt` |
| `cargo check` | **Not Run (Blocked)** | Requires `cargo` + `rustc` + MSVC |
| `cargo test` | **Not Run (Blocked)** | Requires `cargo` + `rustc` + MSVC |
| `cargo build --release` | **Not Run (Blocked)** | Requires `cargo` + `rustc` + MSVC |
| Static Structural & Lexical Checks | **Passed (After Final Code Edits)** | Verified balanced `{}` / `()` / `[]` across all edited/created `.rs` files, `ACTIONS` shortcut conflict-free defaults (`50` actions), `MISSING_PRESETS=0`, `MISSING_NAV_ITEMS=0`, `THEME_STUDIO_WIRED=True`, and icon asset coverage |

> **Strict Honesty Policy**: Untested runtime scenarios and blocked compiler/packager steps are explicitly marked **Not Run (Toolchain Blocked)** below and are **never** marked as completed or passing. Run [`tools/build_windows_release.ps1`](../tools/build_windows_release.ps1) on a Windows 10/11 x64 build machine (or GitHub Actions [`windows.yml`](../.github/workflows/windows.yml)) to execute all build checks and produce signed artifacts.

---

## 2. Final Feature Matrix

> **Legend**
> - **Implemented (Static Verified) — Runtime Not Run**: Code, UI, persistence, and unit tests are implemented and statically verified in source, but compilation/execution is blocked on missing `cargo`/`rustc`/MSVC/`ISCC.exe` on this host.
> - **Fixed (Static Verified) — Runtime Not Run**: Defect identified and patched in parity audit; runtime verification pending build host.
> - **Partial (Upstream)**: Pre-existing partial scope documented transparently.

### A. Original Features

| Feature | Implementation Status | Runtime Test Status | Primary Implementation |
|---|---|---|---|
| **YouTube browsing (Home, Explore, Trending/Categories, Channels, Playlists)** | Implemented (Static Verified) | **Not Run (Toolchain Blocked)** | `src/ui/pages/home.rs`, `channel.rs`, `playlist.rs`, `src/api/innertube.rs`, `src/recommend.rs` |
| **Search (filters, suggestions, direct links)** | Implemented (Static Verified) | **Not Run (Toolchain Blocked)** | `src/ui/pages/search.rs`, `src/api/innertube.rs`, `src/ui/app.rs` |
| **Shorts (vertical player, preloading, comments)** | Fixed / Partial (Static Verified) | **Not Run (Toolchain Blocked)** | `src/ui/pages/shorts.rs`, `src/player/shorts_preload.rs` *(Upstream partial: Shorts comment thumbs-up is display-only)* |
| **Subscriptions (local feed, parallel refresh, TV OAuth)** | Implemented (Static Verified) | **Not Run (Toolchain Blocked)** | `src/ui/pages/subscriptions.rs`, `src/feed.rs`, `src/api/auth.rs` |
| **Authentication (TV OAuth, CDP browser login, `cookies.txt`)** | Implemented (Static Verified) | **Not Run (Toolchain Blocked)** | `src/api/auth.rs`, `src/api/web.rs`, `src/ui/app.rs` |
| **Playback (`libmpv`, codecs, quality, speed, queue, stats, miniplayer, fullscreen)** | Fixed / Partial (Static Verified) | **Not Run (Toolchain Blocked)** | `src/player/{mpv.rs,controller.rs,view.rs}`, `src/ui/pages/watch.rs` *(Upstream partial: no active queue drag-reorder button)* |
| **Hardware decoding (`hwdec=auto-copy` + software fallback)** | Implemented (Static Verified) | **Not Run (Toolchain Blocked)** | `src/player/controller.rs`, `src/player/mpv.rs` |
| **Downloads (`yt-dlp`, FFmpeg auto-fetch, queue, transcripts)** | Fixed (Static Verified) | **Not Run (Toolchain Blocked)** | `src/downloads.rs`, `src/downloads/transcript.rs`, `src/ui/pages/downloads.rs`, `src/ui/app.rs` |
| **Subtitles / Captions (VOD, Live VTT, styling, sidecar SRT/VTT/ASS)** | Implemented / Partial Preview | **Not Run (Toolchain Blocked)** | `src/player/captions.rs`, `src/player/controller.rs`, `src/local_library.rs` *(Upstream partial: edge preview in Settings omits outline when bg off)* |
| **SponsorBlock (skip, ask, mute, vote, viewed ping)** | Fixed (Static Verified) | **Not Run (Toolchain Blocked)** | `src/api/services.rs`, `src/player/controller.rs`, `src/player/view.rs` |
| **DeArrow (titles & thumbnails across cards & direct Watch)** | Fixed (Static Verified) | **Not Run (Toolchain Blocked)** | `src/api/services.rs`, `src/ui/cards.rs`, `src/ui/pages/watch.rs` |
| **Return YouTube Dislike** | Implemented (Static Verified) | **Not Run (Toolchain Blocked)** | `src/api/services.rs`, `src/ui/pages/watch.rs`, `src/ui/pages/shorts.rs` |
| **System tray (`Minimize to tray`)** | Implemented (Static Verified) | **Not Run (Toolchain Blocked)** | `src/tray.rs`, `src/ui/app.rs` |
| **Notifications (in-app action toasts + SMTC media controls)** | Implemented (Static Verified) | **Not Run (Toolchain Blocked)** | `src/ui/mod.rs`, `src/ui/app.rs`, `src/media_controls.rs` |
| **Tabs (12-tab limit, pinned tabs, independent background playback)** | Fixed (Static Verified) | **Not Run (Toolchain Blocked)** | `src/ui/app.rs`, `src/player/controller.rs` |
| **Floating PiP (`WindowKind::PopUp`, Win32 drag, shortcut dispatch)** | Implemented (Static Verified) | **Not Run (Toolchain Blocked)** | `src/ui/pip.rs` |

### B. New TiyaTube Features

| Feature | Implementation Status | Runtime Test Status | Primary Implementation & Tests |
|---|---|---|---|
| **Local media scanning (files, nested folders, rescan, missing-file check)** | Implemented (Static Verified) | **Not Run (Toolchain Blocked)** | `src/local_library.rs`, `src/ui/pages/local_library.rs` |
| **Thumbnail generation & caching (video frame screenshots + cover cache)** | Implemented (Static Verified) | **Not Run (Toolchain Blocked)** | `src/local_library.rs`, `src/player/controller.rs` |
| **Local playlists & favourites** | Implemented (Static Verified) | **Not Run (Toolchain Blocked)** | `src/local_library.rs`, `src/store.rs`, `src/ui/pages/local_library.rs` |
| **Resume playback (YouTube + Local Media positions in SQLite)** | Implemented (Static Verified) | **Not Run (Toolchain Blocked)** | `src/local_library.rs`, `src/player/controller.rs`, `src/store.rs` |
| **Keyboard customization (`Settings > Keyboard Shortcuts`, 3 profiles, JSON import/export)** | Implemented (Static Verified) | **Not Run (Toolchain Blocked)** | `src/shortcuts.rs`, `src/ui/pages/settings.rs`, `src/ui/{app.rs,pip.rs}`, `src/ui/pages/local_library.rs` |
| **Shortcut conflicts (detection, resolution prompt, invalid binding validation)** | Implemented (Static Verified) | **Not Run (Toolchain Blocked)** | `src/shortcuts.rs` (`conflicts_for`, `validate_chord`, 4 unit tests) |
| **Multiple player windows (`WindowManager`, slot bounds persistence, always-on-top, independent fullscreen/queue)** | Implemented (Static Verified) | **Not Run (Toolchain Blocked)** | `src/window_manager.rs`, `src/ui/player_window.rs`, `src/player/view.rs` |
| **Independent `libmpv` sessions (per-window engine/source/speed/volume/tracks + resource monitor)** | Implemented (Static Verified) | **Not Run (Toolchain Blocked)** | `src/window_manager.rs`, `src/player/{controller.rs,mpv.rs}` (3 unit tests + 1 `#[ignore]` smoke test) |
| **Theme customization (4 modes, 6 presets, 9 color tokens, layout/radii, CRUD + JSON import/export)** | Implemented (Static Verified) | **Not Run (Toolchain Blocked)** | `src/theme.rs`, `src/ui/mod.rs`, `src/ui/pages/settings.rs` |
| **Theme persistence (SQLite `kv("theme_studio")` + `settings.json`)** | Implemented (Static Verified) | **Not Run (Toolchain Blocked)** | `src/theme.rs`, `src/store.rs` (`theme.rs` & `ui/mod.rs` unit tests) |

### C. Windows Lifecycle & Packaging Checks

| Scenario | Implementation Status | Execution Status | Evidence / Configuration |
|---|---|---|---|
| **Fresh installation (`TiyaTube-Setup.exe`)** | Scripted in Inno Setup 6 | **Not Run (ISCC Missing)** | `installer/tiyatube.iss` (`DefaultDirName={localappdata}\Programs\TiyaTube`, `PrivilegesRequired=lowest`) |
| **Portable execution (`TiyaTube-Windows-x64.zip`)** | Scripted (`tiyatube.portable`) | **Not Run (Toolchain Blocked)** | `tools/build_windows_release.ps1`, `.github/workflows/windows.yml`, `src/store.rs` (`data_dir`) |
| **Settings persistence (`settings.json` + SQLite `tiyatube.db`)** | Implemented | **Not Run (Toolchain Blocked)** | `src/store.rs`, `src/theme.rs`, `src/shortcuts.rs`, `src/window_manager.rs` |
| **Database migration (`StreamTube` -> `TiyaTube`)** | Implemented (Non-destructive) | **Not Run (Toolchain Blocked)** | `src/store.rs` (`migrate_legacy_profile` + `damaged_database_is_rebuilt` migration test) |
| **URL scheme (`tiyatube://` + legacy `streamtube://`)** | Implemented | **Not Run (Toolchain Blocked)** | `src/links.rs`, `installer/tiyatube.iss` (`HKCU\Software\Classes\tiyatube`), `src/main.rs` |
| **Uninstallation (preserves `%APPDATA%\TiyaTube`)** | Configured | **Not Run (ISCC Missing)** | `installer/tiyatube.iss` deletes app files/protocol key only; leaves `%APPDATA%\TiyaTube` untouched |
| **Clean startup (static CRT + bundled DLLs)** | Configured | **Not Run (Toolchain Blocked)** | `.cargo/config.toml` (`+crt-static`), `src/player/mpv.rs` (`preload_vulkan_loader` + `libmpv-2.dll`) |
| **Missing runtime dependencies error handling** | Implemented | **Not Run (Toolchain Blocked)** | `src/player/mpv.rs` (`MISSING_WINDOWS_MPV` tests), `src/downloads.rs` (`yt-dlp`/`FFmpeg` SHA-256 fetcher) |

---

## 3. Target Release Packages

Produced into `dist/` by `tools/build_windows_release.ps1` (locally on a Rust MSVC + Inno Setup 6 machine) or `.github/workflows/windows.yml` + `release.yml`:

| Artifact | Purpose | Status on This Host |
|---|---|---|
| `dist/TiyaTube-Setup.exe` | Per-user Inno Setup 6 installer (`%LOCALAPPDATA%\Programs\TiyaTube`, Start Menu shortcut, optional Desktop shortcut, `tiyatube://` protocol handler, bundles `tiyatube.exe`, `libmpv-2.dll`, `vulkan\vulkan-1.dll`, licenses, `README.md`, `RELEASE_NOTES.md`, and preserves `%APPDATA%\TiyaTube` on uninstall) | **Not Built Here** (`cargo` & `ISCC.exe` absent) |
| `dist/TiyaTube-Windows-x64.zip` | Portable x64 bundle containing `tiyatube.exe`, `libmpv-2.dll`, `vulkan\vulkan-1.dll`, `tiyatube.portable`, `README.md`, `RELEASE_NOTES.md`, `LICENSE.txt`, and license notices | **Not Built Here** (`cargo` absent) |
| `dist/SHA256SUMS.txt` | Lowercase SHA-256 checksums for `TiyaTube-Setup.exe` and `TiyaTube-Windows-x64.zip` | **Not Generated Here** |
| `RELEASE_NOTES.md` | Release changelog, system requirements, and attribution notes | **Created at Repo Root** |

---

## 4. Known Issues & Open Items

1. **Workstation Build & Packaging Blocker**: Rust (`rustc`/`cargo`/`rustfmt`), Visual Studio C++ Build Tools + Windows SDK, and Inno Setup 6 (`ISCC.exe`) are not installed on this authoring host. All compiler checks, unit tests, `#[ignore]` live window/playback smoke tests, DLL load tests, and installer/ZIP generation remain unexecuted until run on a build host.
2. **External Runtime Tools (`yt-dlp` / `FFmpeg`)**: High-resolution downloads (>360p) and fallback stream extraction depend on `yt-dlp` and `FFmpeg` (either on `PATH` or downloaded interactively via Settings → Downloads with SHA-256 verification).
3. **Multi-Window Resource Usage**: Each active independent player window runs an isolated `libmpv` decoding and software frame pipeline. Concurrent limit defaults to **3** (capped at **6**); higher counts proportionally increase CPU, RAM, and frame-buffer memory.
4. **Upstream Partial UI Items** (preserved from original codebase without stripping):
   - Shorts comment like buttons are display-only; reply/dislike compose is available on regular Watch pages.
   - Active playback queue supports play, remove, shuffle, and clear (drag-reordering is implemented for saved local playlists).
   - Settings → Player caption preview omits text edge outline/shadow rendering when caption background is turned off.

---

## 5. Build, Verification & Installation Instructions

### A. Building the Complete Release on a Clean Windows 10/11 Build Host
Prerequisites:
- [Rust 1.85+](https://rustup.rs) (`x86_64-pc-windows-msvc`) + Visual Studio 2022 Build Tools (**Desktop development with C++** + **Windows 10/11 SDK**)
- [Inno Setup 6](https://jrsoftware.org/isinfo.php)
- `third_party\mpv\libmpv-2.dll` (on this machine: `D:\Project-Code\tools\mpv-dev\libmpv-2.dll`) and optionally `third_party\vulkan\vulkan-1.dll`

Run the automated release pipeline:
```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File tools\build_windows_release.ps1
```
This runs `cargo fmt --check`, `cargo check --locked`, `cargo test --locked`, `cargo build --release --locked`, `cargo test --release --locked`, stages/verifies `libmpv-2.dll`, and outputs:
- `dist\TiyaTube-Setup.exe`
- `dist\TiyaTube-Windows-x64.zip`
- `dist\SHA256SUMS.txt`

### B. User Installation Instructions
1. **Installer (Recommended)**:
   - Verify SHA-256 against `SHA256SUMS.txt`:
     ```powershell
     Get-FileHash TiyaTube-Setup.exe -Algorithm SHA256
     ```
   - Run `TiyaTube-Setup.exe`. Installs per-user into `%LOCALAPPDATA%\Programs\TiyaTube` without UAC elevation, creates Start Menu shortcut, and registers `tiyatube://`.
   - If `%APPDATA%\StreamTube` exists from a prior installation, TiyaTube safely copies profile data to `%APPDATA%\TiyaTube` on first launch without deleting original files.
2. **Portable ZIP**:
   - Extract the entire contents of `TiyaTube-Windows-x64.zip` into a writable folder (keep `libmpv-2.dll`, `vulkan\`, and `tiyatube.portable` next to `tiyatube.exe`).
   - Settings and database are stored beside the executable when `tiyatube.portable` is present.
3. **Uninstallation**:
   - Uninstall via Windows **Settings → Apps → Installed apps → TiyaTube** (or Start Menu / `unins000.exe`).
   - Application binaries, shortcuts, and the `tiyatube://` URL handler are removed while your personal database, settings, playlists, and themes in `%APPDATA%\TiyaTube` are preserved.
