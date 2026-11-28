# Dependencies & Licensing Audit

Audited from `Cargo.toml`, `Cargo.lock`, `vendor/`, and `third_party/`.

---

## 1. Direct Rust Crate Dependencies (`Cargo.toml`)

| Crate | Cargo.toml Spec | Resolved (`Cargo.lock`) | Purpose in Codebase |
|---|---|---|---|
| `gpui-kit` | `"0.10"` | `0.10.0` | Cross-platform GPU UI framework wrapper (`gpui-pre` `0.3.12`) + `Input`, `SelectableText`, `TextView`, `Scrollbar`, `Tooltip`, Lucide icons, `Theme` |
| `anyhow` | `"1"` | `1.0.104` | Error propagation across API, player, downloads, and store |
| `serde` | `"1"` (`derive`) | `1.0.229` | Serialization for `Settings`, `Route`, `VideoItem`, `ChannelItem`, `PlaylistItem`, backups |
| `serde_json` | `"1"` | `1.0.154` | Innertube JSON, `settings.json`, i18n catalogs, import/export |
| `ureq` | `"3"` (`json`, `socks-proxy`) | `3.5.2` | Synchronous HTTP/1.1+TLS client with HTTP/SOCKS proxy & IPv4 support |
| `url` | `"2"` | `2.5.9` | URL parsing in API / stream / download modules |
| `rusqlite` | `"0.43"` (`bundled`) | `0.43.0` | Bundled SQLite engine (zero external `sqlite3.dll` needed on Windows) |
| `parking_lot` | `"0.12"` | `0.12.5` | Fast `Mutex`/`RwLock`/`Condvar` for `store`, `mpv`, `proxy`, `cards`, `recommend` |
| `sha2` | `"0.11"` | `0.11.1` | SponsorBlock/DeArrow prefix hashing, GitHub release/tool SHA-256 verification |
| `sha1` | `"0.11"` | `0.11.0` | `SAPISIDHASH` computation in `src/api/web.rs` |
| `base64` | `"0.22"` | `0.22.1` | Protobuf `SearchFilter` encoding, auth/CDP helpers |
| `chrono` | `"0.4"` (`std`, `clock`) | `0.4.45` | Timestamp formatting in history, corrupt DB backup stamps, relative dates |
| `dirs` | `"6"` | `6.0.0` | `%APPDATA%`, `Downloads`, `Pictures`, `Documents` resolution |
| `if-addrs` | `"0.15"` (`link-local`) | `0.15.0` | Local private IPv4 enumeration for `src/lan_cast.rs` |
| `libloading` | `"0.9"` | `0.9.1` | Runtime loading of `libmpv-2.dll` (`mpv-2.dll`) and `vulkan-1.dll` |
| `image` | `"0.25"` (`default-features = false`) | `0.25.10` | Frame/thumbnail/animated GIF+WebP decoding (`LruImageCache`, `Player`, `Preview`) |
| `futures` | `"0.3"` | `0.3.34` | `mpsc` / `oneshot` channels bridging background threads to GPUI async tasks |
| `smallvec` | `"1"` | `1.16.6` | `RenderImage` frame storage |
| `unicode-linebreak` | `"0.1"` | `0.1.5` | UAX #14 line breaking for WebVTT captions (`src/player/captions.rs`) |
| `unicode-segmentation` | `"1"` | `1.13.3` | Grapheme cluster width calculation in `captions.rs` |
| `rand` | `"0.9"` | `0.9.5` | Feed shuffling, loopback/proxy secret tokens, temp browser profile IDs |
| `open` | `"5"` | `5.4.5` | Opening external web URLs (`open_web`) and folders |
| `raw-window-handle` | `"0.6"` | `0.6.2` | Extracting Win32 `HWND` for SMTC, tray, `WM_SETICON`, PiP drag, `IsIconic`, maximize restore |
| `rquickjs` | `"0.14"` | `0.14.0` | Embedded QuickJS runtime for solving YouTube EJS stream challenges when Deno/Node are absent |

### Platform-Specific Dependencies
- **Windows (`cfg(target_os = "windows")`)**:
  - `windows = "0.62"` (`0.62.2`): `Foundation`, `Media` (SMTC), `Win32_System_Com`, `Win32_System_LibraryLoader`, `Win32_System_WinRT`, `Win32_UI_Shell`, `Win32_UI_Shell_Common`, `Win32_UI_WindowsAndMessaging`.
  - `[build-dependencies] embed-resource = "3"` (`3.0.12`): compiles `assets/streamtube.rc` (`.ico` resources `1`, `101..107`) into the PE binary.
- **Linux (`cfg(target_os = "linux")`)**: `zbus = "5"`, `wayland-client = "0.31"`, `wayland-protocols = "0.32"` (untouched; guarded by `cfg(target_os = "linux")`).
- **macOS (`cfg(target_os = "macos")`)**: `objc2 = "0.6"` (untouched; guarded by `cfg(target_os = "macos")`).

### Vendored `[patch.crates-io]` Crates
1. `vendor/gpui-pre-windows` (`0.3.12`, Apache-2.0, Zed snapshot `d2a4fb6`): patched for RTL DirectWrite glyph ordering (`src/direct_write.rs`) and native Windows touchscreen pan scroll events (`src/events.rs`).
2. `vendor/xim-ctext` (`0.3.1`, MIT): Linux XIM non-UTF-8 compound text crash fix.

---

## 2. External Runtime Dependencies & Bundled Binaries

| Dependency | Required / Optional | How Obtained / Loaded | Notes for TiyaTube |
|---|---|---|---|
| **`libmpv-2.dll`** | **Required** for all video/audio playback | Loaded dynamically at runtime via `libloading` from `<exe_dir>\libmpv-2.dll`, `third_party/mpv/libmpv-2.dll`, or system `PATH`. | Pinned in CI to `shinchiro/mpv-winbuild-cmake` (`20261111`). Local machine already has `D:\Project-Code\tools\mpv-dev\libmpv-2.dll` (121 MB). |
| **`vulkan-1.dll`** | Optional fallback | Loaded from `System32\vulkan-1.dll` first; if absent (e.g. Intel HD 4000 / VMs), preloads `<exe_dir>\vulkan\vulkan-1.dll` (Khronos Vulkan-Loader `v1.3.296`). | Required because `libmpv-2.dll` has a PE import on `vulkan-1.dll` even though rendering uses `"sw"`. |
| **`yt-dlp.exe`** | Optional (recommended) | Detected on `PATH`, custom `ytdlp_path`, or auto-downloaded from GitHub Releases into `data_dir()` with SHA-256 verification. | Used for >360p downloads and fallback stream extraction. |
| **`ffmpeg.exe` / `ffprobe.exe`** | Optional (recommended) | Sibling of `yt-dlp` / `PATH` / auto-downloaded from `yt-dlp/FFmpeg-Builds` (`ffmpeg-master-latest-win64-gpl.zip`) with SHA-256 verification. | Joins video+audio downloads >360p; **TiyaTube can also reuse `ffprobe`/`ffmpeg` when present for fast local media metadata & thumbnail extraction**, falling back to `libmpv` when absent. |
| **`deno` (>=2.3) or `node` (>=22)** | Optional accelerator | Probed on `PATH` and standard install dirs by `src/api/jsc.rs`. | Accelerates EJS challenge solving; falls back to embedded `rquickjs`. |

---

## 3. Dependency Policy for TiyaTube Features

We **do not need to add any new external Cargo crates** for TiyaTube's four new feature groups:
1. **Local Media Library**: Uses existing `std::fs`, `rusqlite`, `sha2`, `image`, `libmpv` (already loaded via `libloading`), and optional `ffmpeg`/`ffprobe` (`std::process::Command`). Avoids adding `walkdir`, `symphonia`, or `notify` unless recursive watching is later requested—manual/startup/on-demand incremental scans with `mtime`+`size` checks are deterministic and dependency-free.
2. **Advanced Keyboard Shortcut Manager**: Uses existing `gpui-kit`, `serde`, `serde_json`, and `Settings` in `store.rs`.
3. **Multiple Independent Native Player Windows**: Uses existing `gpui-kit` multi-window APIs (`open_window`, `AnyWindowHandle`, `WindowId`), `windows` (`SetWindowPos` for always-on-top, `HWND` for SMTC), and existing `Mpv`/`Player`.
   - *Note*: Verify `windows = "0.62"` features in `Cargo.toml` if any new Win32 symbol (e.g., `SetWindowPos` / `HWND_TOPMOST` — already covered by `Win32_UI_WindowsAndMessaging`) is needed; no new crate is required.
4. **Advanced Theme Customization**: Uses existing `gpui-kit` (`Hsla`, `Rgba`, `Theme`), `serde_json`, `src/ui/mod.rs` (`Pal`), and `src/ui/app_icon.rs` (`logo_svg`).

*Conclusion*: Keeping `Cargo.lock` minimal avoids supply-chain bloat, preserves fast offline `--locked` builds, and respects the project's strict dependency discipline.
