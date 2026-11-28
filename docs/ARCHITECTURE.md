# TiyaTube Architecture (Baseline Audit & Target Design)

> **Attribution**: TiyaTube is built on **Stream Tube** (`https://github.com/Avaneesh-Inamdar/Stream-Tube-Desktop`, MIT License, Copyright (c) 2026 Avaneesh Inamdar). Original developer attribution, `LICENSE`, `third_party/` notices, and `vendor/` notices are preserved intact.

---

## 1. Repository Layout

The workspace root (`Cargo.toml`, `package.name = "streamtube"`, `version = "1.0.2"`, `edition = "2024"`) contains the desktop GPUI application alongside packaging, vendored GPUI patches, third-party solvers, and an independent mobile subproject:

| Path | Role |
|---|---|
| `src/main.rs` | Entry point, single-instance handoff (`links`), GPUI `application()` setup, initial window creation, shutdown history flush |
| `src/store.rs` | Atomic `settings.json` persistence + SQLite (`rusqlite`, WAL mode, corruption self-rebuild) for subscriptions, profiles, history, playlists, feed cache, channel speeds |
| `src/api/` | YouTube Innertube (`innertube.rs`), TV OAuth (`auth.rs`), browser cookie CDP/history (`web.rs`, `web/reporting.rs`, `history.rs`), stream extraction (`streams.rs`), EJS solver (`jsc.rs`), SponsorBlock/DeArrow/RYD/RSS (`services.rs`), archived annotations (`annotations.rs`), HTTP transport (`http.rs`), shared models (`types.rs`, `json.rs`) |
| `src/player/` | Dynamic `libmpv-2.dll` loader + `sw` render thread (`mpv.rs`), `Player` state machine (`controller.rs`), GPUI video/controls surface (`view.rs`), local HTTP range/HLS/VTT proxy (`proxy.rs`), WebVTT normalizer (`captions.rs`), hover thumbnail preview player (`preview.rs`), ultrawide crop/stretch (`aspect.rs`), Shorts preloader (`shorts_preload.rs`) |
| `src/ui/` | `Shell` + `AppView` routing/tabs/modals/toasts (`app.rs`), `Pal` + `apply_theme` + widgets (`mod.rs`, `widgets.rs`), out-of-tree slot rendering (`slot.rs`), floating PiP (`pip.rs`), Music mode bar (`music.rs`), cards (`cards.rs`), bounded image LRU (`image_cache.rs`), accent icon theming (`app_icon.rs`), history sync coalescer (`history.rs`), caption picker (`transcript_menu.rs`), Linux topbar drag (`topbar_drag.rs`) |
| `src/ui/pages/` | Page views: `home.rs`, `watch.rs`, `shorts.rs`, `subscriptions.rs`, `channel.rs`, `playlist.rs`, `library.rs`, `search.rs`, `downloads.rs`, `settings.rs` |
| `src/downloads.rs`, `src/downloads/transcript.rs` | `yt-dlp` / `ffmpeg` / native fallback download queue (max 3 concurrent), external player launcher, `.txt`/`.srt` transcript export, GitHub tool auto-downloader |
| `src/feed.rs`, `src/recommend.rs`, `src/import.rs` | Local 8-worker subscription feed aggregator, local "For you" recommender, Takeout/NewPipe/FreeTube/OPML/JSON import & export |
| `src/i18n.rs`, `src/i18n/locales/*.json`, `src/locale.rs` | 11 embedded UI languages (`en` + 10 JSON catalogs) and YouTube `hl`/`gl`/caption language tables |
| `src/tray.rs`, `src/media_controls.rs`, `src/links.rs`, `src/lan_cast.rs` | Windows notification tray (`Shell_NotifyIconW`), Windows SMTC (`SystemMediaTransportControls`), `streamtube://` URI scheme + loopback IPC, LAN Cast HTTP form |
| `src/display.rs`, `src/idle_inhibit.rs`, `src/mpris.rs`, `src/media_session.rs` | Linux Wayland/X11 selection, Wayland `zwp_idle_inhibit_manager_v1`, Linux MPRIS D-Bus controls (`Windows` uses `SetThreadExecutionState` inside `src/player/mpv.rs`) |
| `src/updater.rs`, `installer/streamtube.iss`, `assets/` | GitHub Releases SHA-256 verified auto-updater, Inno Setup 6 per-user + portable-update installer, accent `.ico`/`.png`/`.svg` icons & Win32 `.rc` resources |
| `vendor/gpui-pre-windows/`, `vendor/xim-ctext/` | Patched `gpui-pre-windows 0.3.12` (RTL DirectWrite glyph ordering + Windows touchscreen pan scrolling) and `xim-ctext 0.3.1` (Linux non-UTF-8 IME safety) |
| `third_party/ejs/`, `third_party/smarttube-subtitles/` | Bundled `yt.solver.*.min.js` (currently unused at runtime; `jsc.rs` downloads from GitHub into `data_dir()/ejs/`) and SmartTube/ExoPlayer subtitle licenses |
| `userscript/stream-tube.user.js` | Browser userscript adding "Open in Stream Tube" (`Alt+S`) via `streamtube://open?url=...` |
| `mobile/android/` | Separate Android Slint/RustFerry sibling subproject (out of scope for Windows desktop build) |

---

## 2. Core Desktop Architecture (As-Is)

### 2.1 Process Startup & Single-Instance Lifecycle (`src/main.rs`, `src/links.rs`)
1. `main()` clears proxy interference on loopback (`no_proxy` / `NO_PROXY = 127.0.0.1,localhost,::1`) and initializes performance counters (`STREAMTUBE_PERF`).
2. Unless relaunched by the Linux display fallback (`display::relaunched()`), `links::forward_to_running(&arg)` checks `data_dir()/instance` (`<port> <pid> <64-hex-token>`). If an instance is alive, it forwards `STREAMTUBE <token> <arg>` over `127.0.0.1:<port>` (calling `AllowSetForegroundWindow(pid)` on Windows) and exits.
3. `store::init()` opens `%APPDATA%\StreamTube\streamtube.db` (or `STREAMTUBE_DATA_DIR`, migrating `Ferrotube` if present), runs `PRAGMA quick_check(1)` (rebuilding rowid-by-rowid if corrupt), enables `WAL` + `synchronous=NORMAL`, and seeds protected `Watch later` and `Favorites` playlists. `settings.json` is loaded independently with field-level fault tolerance.
4. `links::listen()` binds `127.0.0.1:0` and feeds incoming URI activations into GPUI's event loop (`route_from_link`).
5. `gpui_kit::application()` runs with `assets::Assets` and `ui::UreqHttp` (routing GPUI `img()` loads through `crate::api::http::get_bytes` so proxy/IPv4 settings apply).
6. Window creation opens a single `Shell` root wrapping `AppView`, applies theme/accent icons (`app_icon::apply`), registers `streamtube://` in `HKCU\Software\Classes\streamtube`, and binds `media_controls::init(window, cx)` (Windows SMTC) to that window's `HWND`.
7. `cx.on_window_closed` exits the app when only `ui::pip::handle(cx)` remains open, flushing playback progress and pending YouTube watch-time reports (`flush_watch_history`).

### 2.2 GPUI View & Rendering Isolation (`Shell` / `AppView` / `SlotFollower`)
To sustain 60 fps video playback without re-laying out complex pages on every frame:
- **`Shell`** (`src/ui/app.rs:722-768`) is the GPUI root view. It wraps `AppView` in `.cached(...)` so `AppView` only re-renders when `AppView` or a child page notifies.
- **Out-of-tree Video Slots** (`src/ui/slot.rs`): Pages (`WatchPage`, `ShortsPage`, thumbnail `SlotMarker`, `AppView::render_mini_player`) place lightweight `canvas` markers (`PlayerSlot`, `PreviewSlot`, `MiniSlot`, `PageClip`) that record `Bounds<Pixels>` during GPUI prepaint.
- `Shell::render` mounts `SlotFollower` overlays in the same frame, laying out and painting `main_view` (`PlayerView`), `preview_view` (`PreviewView`), and `mini_view` (`PlayerView`) directly over the recorded bounds clipped to `PageClip`.
- On Windows, `CONTROL_RECTS` (`app.rs:668-716`) re-emits `WindowControlArea` (`Drag`, `Min`, `Max`, `Close`) rectangles from `Shell` every frame so cached `AppView` frames do not drop Win32 caption hit-testing.

### 2.3 Video Playback Pipeline (`src/player/`)
- **Dynamic `libmpv` + Software Render Context (`src/player/mpv.rs`)**:
  - `lib()` preloads `vulkan/vulkan-1.dll` if `System32\vulkan-1.dll` is missing (to satisfy `libmpv-2.dll`'s import table on older Intel/VM GPUs), then dynamically loads `libmpv-2.dll` / `mpv-2.dll` via `libloading`.
  - `Mpv::new` creates `mpv_handle` with `vo=libmpv`, `hwdec=auto-copy` (or `no`), `sws-allow-zimg=no`, `sws-fast=yes`, and initializes `mpv_render_context` with `api_type = "sw"` (CPU `bgr0` software buffer, alpha byte forced to `0xFF`). There is **no** DirectX11 / OpenGL texture sharing with GPUI; `hwdec=auto-copy` decodes on GPU and copies back to system memory.
  - Two OS threads per `Mpv` instance: `mpv-events` (also manages Windows `SetThreadExecutionState` display/system wake locks) and `mpv-render` (Condvar-driven frame renderer).
- **Stream Resolution & Local Proxy (`src/api/streams.rs`, `src/player/proxy.rs`)**:
  - `streams::get_streams` tries `visionOS` (HLS), signed-in `TV` (`rquickjs`/Deno/Node `jsc` challenge solver), `iOS`, `Android`, anonymous `TV`, and `Android VR` + `yt-dlp`.
  - `proxy.rs` runs a singleton token-authenticated loopback HTTP server (`127.0.0.1:0`) handling chunked range requests (`/s/`), HLS master variant selection & URI rewriting (`/h/`), segment pass-through with opening prefetch (`/p/`), and normalized WebVTT captions (`/c/`).
- **Multi-Tab Playback (`src/ui/app.rs`, `src/player/controller.rs`)**:
  - `PlayerHandle` global tracks `active: Entity<Player>` and `tabs: Vec<WeakEntity<Player>>`.
  - When `independent_tab_playback` is enabled, each tab lazily allocates a `Player`, backgrounded tabs set `vid=no` (audio continues, frames dropped), and `MAX_BACKGROUND_PLAYERS = 2` caps live engines per window (max 3 total).

### 2.4 Data Persistence & Security Boundaries (`src/store.rs`, `src/api/`)
- **Storage**: `%APPDATA%\StreamTube\settings.json` + `%APPDATA%\StreamTube\streamtube.db` (12 tables: `kv`, `subscriptions`, `profiles`, `profile_channels`, `history`, `history_sync`, `playlists`, `playlist_items`, `search_history`, `feed_cache`, `channel_speed`, `saved_playlists`).
- **Authentication**:
  - TV OAuth tokens (`auth` KV key) refreshed automatically via `youtube.com/o/oauth2/token`.
  - Optional browser cookie capture (`web.rs`) via isolated Chromium profile + pipe-only CDP (`--remote-debugging-io-pipes`) + `SAPISIDHASH` headers.
- **Privacy Services**: SponsorBlock hash-prefix queries (`sha256` 2-byte prefix), DeArrow branding, RYD votes, Archive Team `.xml.gz` annotations.

---

## 3. Architectural Gaps Identified for TiyaTube Full Edition

Auditing the codebase reveals specific architectural singletons that must be refactored cleanly (without rewriting the app) to support the four TiyaTube feature groups:

1. **Global Player & Slot Singletons (Blocks Multi-Window)**:
   - `PlayerHandle`, `PlayerSlot`, `MiniSlot`, `PageClip`, `PipWindow`, `PreviewHandle`/`PreviewSlot`, `AppHandle`, and `WatchPage::CHAPTERS_OPEN` are process-wide GPUI globals/statics.
   - `player(cx)` is called across `AppView`, `WatchPage`, `ShortsPage`, `MusicBar`, `PlayerView`, `media_controls.rs`, `widgets.rs` (`open_link` timestamps), and `cards.rs` (`enqueue`).
   - `proxy.rs::OPENING` and `shorts_preload.rs::STATE` are single process-wide buffers where a second window opening a video clears the first window's opening prefetch.
   - `media_controls.rs` binds Windows SMTC to one `HWND` at startup; `idle_inhibit.rs` tracks one `main` + `pip` surface.
2. **Remote-Only Media Model (Blocks Local Media Library)**:
   - `VideoItem` (`src/api/types.rs`) assumes a YouTube video ID (`11-char` string) passed to `streams::get_streams(&id)`, `innertube::watch_next`, SponsorBlock, and `i.ytimg.com` thumbnails.
   - `Player::play` unconditionally calls `streams::get_streams` and `store::history_add` without a local-file path branch (`file://` / direct filesystem path in `libmpv`), local media metadata extraction, or local library database tables.
3. **Hardcoded Keyboard Dispatch (Blocks Shortcut Manager)**:
   - No GPUI `actions!` or `KeyBinding` table exists; `AppView::on_key` (`app.rs:2374-2642`) and `PipView::on_key` (`pip.rs:189-238`) use hardcoded `match` arms.
   - Layout-aware Cyrillic remapping (`shortcut_key`) lives as a static function inside `app.rs` rather than a reusable key-normalization/matching layer.
4. **Fixed Theme Tokens & Static Accent Icons (Blocks Advanced Theme Customization)**:
   - `Pal::new(dark, accent)` hardcodes two static dark/light palettes (`src/ui/mod.rs:43-82`), and `settings.rs:391` restricts accents to 7 hardcoded colors tied to Win32 resource IDs `101..107`.
   - `gpui_kit::component::Theme` only receives `ThemeMode` + `caret`/`ring`/`selection`; font family, custom surface/bg/text/border colors, card corner styles, transparency/backdrop, and user theme presets/import-export do not exist yet.

---

## 4. Target TiyaTube Architecture Overview

TiyaTube preserves the `Shell` / `AppView` / `Player` / `libmpv` / `SQLite` core and extends it with four clean, modular subsystems:

1. **Per-Window Context & Window Registry (`src/ui/windows.rs` + scoped `WindowContext`)**:
   - Introduce a `WindowRegistry` global tracking main browser windows and independent `PlayerWindow` native windows (`AnyWindowHandle` -> `WindowId`, owned `Entity<Player>`, per-window `SlotBounds` struct stored per-window instead of process-wide `PlayerSlot`/`MiniSlot`/`PageClip` globals).
   - Keep `PlayerHandle` tracking the *focused/last-active* window's `Entity<Player>` so Windows SMTC (`media_controls.rs`) and `enqueue` naturally follow the focused window, while each `WatchPage`, `ShortsPage`, `PlayerView`, and `PlayerWindow` holds an explicit `Entity<Player>` handle directly.
   - Scope `proxy.rs` opening prefetch by key (`(url_hash, generation)`) rather than a single global slot so concurrent windows never evict each other's prefetched HLS segments.
2. **Local Media Library (`src/library/`)**:
   - New SQLite tables (`local_folders`, `local_media`, `local_playlists` integration) in `store.rs` + background filesystem scanner (`src/library/scanner.rs`) + metadata/thumbnail probe using existing `libmpv`/`ffmpeg`/`ffprobe` (or `mpv` file-loaded properties / `ffmpeg` thumbnailer, avoiding heavy new crate dependencies).
   - Extend `VideoItem` or introduce `MediaSource::YouTube(id)` / `MediaSource::Local(LocalMediaId / PathBuf)` so `Player::play_local` feeds local paths directly into `libmpv` (`loadfile` with no proxy/Innertube/SponsorBlock calls), while reusing `PlayerView`, `PlayerWindow`, subtitles, aspect ratio, screenshots, EQ, and speed controls.
3. **Configurable Keyboard Shortcut Manager (`src/shortcuts.rs`)**:
   - Declarative `ShortcutAction` enum covering navigation, tabs, windowing, playback, seek/speed, audio/captions, and player modes, with default bindings preserving 100% of Stream Tube's existing shortcuts (including Cyrillic layout fallback and PiP/PlayerWindow parity).
   - Persisted in `settings.json` (`shortcuts: HashMap<ShortcutAction, Vec<KeyChord>>`), conflict-checked in a dedicated Settings UI section (`KeyRecorder`), and dispatched identically across `AppView`, `PipView`, and standalone `PlayerWindow`.
4. **Advanced Theme Engine (`src/theme.rs`)**:
   - Expand `Pal` into a full `ThemeSpec` (customizable `bg`, `surface`, `surface2`, `hover`, `border`, `text`, `text2`, `text3`, `accent`, `link`, `chip`, player accent/controls/progress colors, custom UI font family, corner radius scale, glass/overlay opacity, built-in curated presets such as *TiyaTube Midnight*, *OLED Black*, *Nord*, *Catppuccin*, *YouTube Dark/Light*, plus JSON theme import/export).
   - Dynamically recolor in-app SVG logo (`logo_svg(accent)`) for arbitrary hex accents and fall back to the nearest embedded `.ico` resource (`101..107`) for Win32 taskbar/shortcut icons.
5. **Full Rebrand (`TiyaTube`)**:
   - Rebrand `Cargo.toml`, window titles, tray tooltip, `tiyatube://` URI scheme (with backwards-compatible parsing for `streamtube://` links and `StreamTube` data migration alongside `Ferrotube`), Inno Setup installer (`installer/tiyatube.iss`), Win32 `.rc`/`.ico`, `userscript/tiyatube.user.js`, and i18n strings while preserving all `Avaneesh Inamdar` / `Stream Tube` / `third_party` / `vendor` copyright and attribution notices.
