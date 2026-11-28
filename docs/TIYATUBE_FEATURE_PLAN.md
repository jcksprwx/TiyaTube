# TiyaTube Feature & Implementation Plan

> **Guiding Principles**:
> 1. Preserve 100% of Stream Tube's existing YouTube integrations, libmpv playback, SQLite storage, GPUI UI, and original developer attribution (`Avaneesh Inamdar`).
> 2. Never rewrite from scratch or replace GPUI with Electron/Tauri/WebView.
> 3. Reuse existing crates (`gpui-kit`, `rusqlite`, `serde`/`serde_json`, `parking_lot`, `image`, `windows`, `dirs`, `libloading`) and existing `libmpv`/`ffmpeg` binaries wherever practical.

---

## Phase 0 — Rebrand, Build Parity & Baseline Fixes

### 0.1 Full Rebrand (`Stream Tube` -> `TiyaTube`)
- **Identity & Manifests**:
  - Update `Cargo.toml` (`name = "tiyatube"`, binary name `tiyatube.exe`, updated description; retain `MIT` license and attribution in `LICENSE` / `README.md`).
  - Update `assets/` (`logo.svg`, `logo.png`, `tiyatube.ico`, `tiyatube.rc`, `tools/accent_icons.py` + regenerated `assets/accent/*.ico` & `*.png`) and `build.rs`.
  - Update `src/ui/mod.rs` (`wordmark`), `src/ui/app.rs` (window titles `"{} - TiyaTube"`, `.key_context("TiyaTube")`, export filename `tiyatube-backup.json`), `src/ui/pages/settings.rs`, `src/tray.rs` (`"TiyaTube"`), `src/updater.rs` (configurable/updated release repo slug while keeping SHA-256 verification), `src/lan_cast.rs` HTML title, `src/player/controller.rs` (`"audio-client-name"`, screenshot folder `Pictures/TiyaTube`), `src/downloads.rs` (`tiyatube-play.m3u`), `src/i18n/locales/*.json`, `installer/tiyatube.iss`, and `userscript/tiyatube.user.js`.
- **Backward-Compatible Data & URI Migration**:
  - `src/store.rs`: Support `TIYATUBE_DATA_DIR` (falling back to `STREAMTUBE_DATA_DIR`), store data in `%APPDATA%\TiyaTube\tiyatube.db`, and automatically migrate existing `%APPDATA%\StreamTube\streamtube.db` (and legacy `Ferrotube`) on first run.
  - `src/links.rs`: Register `tiyatube://` in `HKCU\Software\Classes\tiyatube` and accept both `tiyatube://` and legacy `streamtube://` in `links::normalize` and IPC handoff.
  - `src/import.rs`: Accept `"tiyatube"`, `"streamtube"`, and `"ferrotube"` backup keys; export `"tiyatube": 1`.
- **Minor Existing Bug Cleanups (Non-invasive)**:
  - Remove dead `InputState` allocations for `region`/`language`/`captions_lang` and `Box::leak` in `src/ui/pages/settings.rs`.
  - Ensure `settings.rs` Privacy clear buttons call `refresh_all_pages(cx)`.
  - Fix `services::sponsor_viewed` URL encoding / non-JSON response handling.

---

## Feature Group 1 — Local Media Library (`src/library/`)

### Goal
Turn TiyaTube into both a premium YouTube client and a native local video/audio player & library manager powered by the existing `libmpv` engine and SQLite database.

### Architecture & Modules
- **`src/library/mod.rs` & `src/library/scanner.rs`**:
  - **Watched Folders**: Users add/remove local directories in Library or Settings (persisted in SQLite `local_folders(id, path, recursive, enabled, last_scanned_at)`).
  - **Scanner**: Background thread pool walking folders (`std::fs::read_dir`) for supported media extensions (`mp4`, `mkv`, `webm`, `mov`, `avi`, `m4v`, `flv`, `ts`, `mp3`, `m4a`, `flac`, `ogg`, `opus`, `wav`, `aac`). Computes file size, mtime, and canonical path hash (`sha2`) to detect additions, modifications, and deletions incrementally.
  - **Metadata & Thumbnail Extraction**:
    - Probe duration, resolution (`width x height`), video/audio codecs, and embedded tags (title, artist/album) using `ffprobe` when available (`downloads::ffmpeg_path()` sibling), or lightweight `libmpv` headless probe (`vo=null`, `ao=null`) as zero-dependency fallback.
    - Generate cached 16:9 JPEG/PNG thumbnails into `data_dir()/thumbs/<hash>.jpg` via `ffmpeg` (if present) or an offscreen `Mpv` render frame (`sw` `bgr0` -> `image` crate), displayed through the existing `LruImageCache` (`src/ui/image_cache.rs` extended to load `file://` or local `PathBuf` URIs).
  - **SQLite Schema Extensions (`src/store.rs`)**:
    - `local_folders (id INTEGER PRIMARY KEY, path TEXT UNIQUE NOT NULL, recursive INTEGER NOT NULL DEFAULT 1, last_scanned_at INTEGER NOT NULL DEFAULT 0)`
    - `local_media (id TEXT PRIMARY KEY, folder_id INTEGER, path TEXT UNIQUE NOT NULL, title TEXT NOT NULL, media_kind TEXT NOT NULL, duration REAL NOT NULL DEFAULT 0, width INTEGER NOT NULL DEFAULT 0, height INTEGER NOT NULL DEFAULT 0, vcodec TEXT, acodec TEXT, size_bytes INTEGER NOT NULL DEFAULT 0, mtime INTEGER NOT NULL DEFAULT 0, thumb_path TEXT, added_at INTEGER NOT NULL, last_played_at INTEGER, progress REAL NOT NULL DEFAULT 0)`
    - `local_media_playlist_items` (or unified `MediaRef` column on `playlist_items` supporting both YouTube IDs and `local:<media_id>` items).
- **Playback Integration (`src/player/controller.rs`, `src/player/view.rs`)**:
  - Add `MediaSource` (`YouTube(VideoItem)` | `Local(LocalMediaItem)`) or `VideoItem::local_path: Option<PathBuf>` (with `#[serde(default)]` so existing `history` / `playlist_items` JSON remains 100% compatible).
  - In `Player::play`: when `local_path` is `Some(path)`, skip `streams::get_streams`, SponsorBlock, YouTube `PlaybackReport`, and `proxy`; pass `path.to_string_lossy()` directly to `mpv.command(&["loadfile", ...])`, enable `sub-auto=fuzzy` for sidecar `.srt`/`.ass`/`.vtt` subtitles, populate tracks/chapters/stats from mpv properties (`track-list`, `chapter-list`), and persist resume progress in `local_media.progress`.
  - Support drag-and-drop or `"Open Local File…"` (`cx.prompt_for_paths`) and command-line local file arguments (`tiyatube.exe C:\path\video.mp4`).
- **UI (`src/ui/pages/local_library.rs` + integration in `src/ui/pages/library.rs` & sidebar)**:
  - Dedicated **Local Media** route (`Route::LocalLibrary`) accessible from the sidebar ("Local Library") and `LibraryPage`:
    - Folder management bar ("Add folder", "Open file", "Rescan", scan progress indicator).
    - Filter chips (`All`, `Videos`, `Audio`, `Recently played`, `Unwatched`), search bar, sort selector (`Title`, `Date added`, `Recently played`, `Duration`, `Size`), grid/list toggle.
    - Context menu on local items: Play, Open in new tab, **Open in new player window**, Add to queue, Add to local playlist, Reveal in Explorer, Remove from library.

---

## Feature Group 2 — Advanced Keyboard Shortcut Manager (`src/shortcuts.rs`)

### Goal
Replace hardcoded `match` tables in `AppView::on_key` and `PipView::on_key` with a unified, customizable, conflict-aware keyboard shortcut engine across all windows.

### Architecture & Design
- **`src/shortcuts.rs`**:
  - **`ShortcutAction` Enum** (serde-serializable string IDs, categorized into *Playback*, *Navigation*, *Tabs & Windows*, *Player View*, *Audio & Captions*):
    - *Playback*: `PlayPause`, `HoldSpeedBoost` (space-hold semantics preserved), `PlayPauseAlt` (`k`), `SeekBackSmall` (`left`), `SeekForwardSmall` (`right`), `SeekBackLarge` (`j`), `SeekForwardLarge` (`l`), `SeekStart` (`home`), `SeekEnd` (`end`), `SeekPercent0..9` (`0..9`), `FrameStepBack` (`,`), `FrameStepForward` (`.`), `SpeedDown` (`<` / `-`), `SpeedUp` (`>` / `+`), `ChapterPrev` (`Ctrl+left`), `ChapterNext` (`Ctrl+right`), `QueueNext` (`Shift+n`), `QueuePrev` (`Shift+p`).
    - *Audio & Captions*: `VolumeUp` (`up`), `VolumeDown` (`down`), `MuteToggle` (`m`), `CaptionsToggle` (`c`), `AudioOnlyToggle` (`a`).
    - *Player View*: `FullscreenToggle` (`f`), `WindowedFullscreenToggle` (`'`), `TheaterToggle` (`t`), `MiniPlayerToggle` (`i`), `PipToggle` (`p` or unbound/custom), `DetachPlayerWindow` (`Ctrl+Shift+P` or configurable), `AspectCycle` (`z`), `StatsToggle` (`Shift+i`), `Screenshot` (newly bindable!).
    - *Navigation & Tabs & Windows*: `SearchFocus` (`/` / `Ctrl+l` / `Ctrl+k`), `Refresh` (`f5` / `Ctrl+r`), `NavBack` (`Alt+left`), `NavForward` (`Alt+right`), `NewTab` (`Ctrl+t`), `CloseTab` (`Ctrl+w`), `NextTab` (`Ctrl+tab` / `Ctrl+pagedown`), `PrevTab` (`Ctrl+Shift+tab` / `Ctrl+pageup`), `SwitchTab1..9` (`Ctrl+1..9`), `NewPlayerWindow` (`Ctrl+Shift+N`), `ShortsNext` (`down`), `ShortsPrev` (`up`).
  - **`KeyChord` Struct**: `{ key: String, ctrl: bool, shift: bool, alt: bool, win: bool }` with canonical normalization (preserving `shortcut_key()` Cyrillic QWERTY layout mapping so non-Latin keyboards keep working out-of-the-box) and human-readable formatting (`Ctrl+Shift+N`).
  - **Persistence (`Settings::shortcuts` in `src/store.rs`)**:
    - `HashMap<String, Vec<KeyChord>>` storing only user overrides (or full table merged with `defaults()` on load so newly added actions automatically get defaults on upgrade).
  - **Dispatch & Context Scopes**:
    - Distinguish `Global/App`, `Watch/Player`, and `Shorts` scopes so e.g. `Up`/`Down` scrolls pages when not watching, steps Shorts on `Route::Shorts`, and adjusts volume when watching.
    - Reuse the exact same `ShortcutRegistry::resolve(ev, scope)` in `AppView`, `PipView`, and standalone `PlayerWindow`.
- **Settings UI (`src/ui/pages/settings.rs` — new `Shortcuts` section)**:
  - Searchable, category-grouped list of all actions.
  - Interactive **Key Recorder** modal/inline capture ("Press new key combination… Esc to cancel, Backspace to clear").
  - Live **Conflict Detection** badge + option to either cancel or reassign conflicting binding.
  - Per-action reset + "Reset all shortcuts to defaults" button + JSON export/import (bundled or standalone).

---

## Feature Group 3 — Multiple Independent Native Player Windows (`src/ui/player_window.rs`, `src/ui/windows.rs`)

### Goal
Allow users to open any number of independent native Windows desktop player windows (e.g., pop-out a video from a tab, open a video/local file in a dedicated native window, watch two streams or local files side-by-side) with full independent transport controls, playlists/queues, resizing, fullscreen, and clean lifecycle.

### Architecture & Refactoring of Existing Singletons
1. **Per-Window Slot & State Isolation**:
   - Move `PlayerSlot`, `MiniSlot`, and `PageClip` out of process-wide GPUI globals into per-window state (stored inside `AppView` / `Shell` for browser windows, and directly inside `PlayerWindow` for standalone player windows).
   - Keep `PlayerHandle` tracking the *currently active/focused* window's `Entity<Player>` (updated on `observe_window_activation` for both `AppView` windows and `PlayerWindow` windows) so Windows SMTC (`media_controls.rs`) dynamically follows whichever window the user last interacted with!
   - Update `Player::sync_idle` and `src/player/mpv.rs`: Windows `SetThreadExecutionState` works per-thread/process; track active playing count across all `Entity<Player>` instances so display sleep stays inhibited while *any* visible window is playing.
2. **Thread-Safe Multi-Window Proxy & Preload (`src/player/proxy.rs`)**:
   - Replace the single global `OPENING: Mutex<Option<Opening>>` with a small LRU map keyed by `(url_hash, stream_selection_key)` (bounded to 32 MiB total) so two native windows starting playback simultaneously do not evict each other's opening prefetch.
   - Update `PlayerView::render_controls` (`src/player/view.rs:1233, 1473`) to pass a window/host callback (or inspect `self.player` directly) instead of comparing `player(cx) == self.player` for `Next` / `Autoplay next` controls.
3. **`PlayerWindow` (`src/ui/player_window.rs`)**:
   - Opens a native GPUI window (`WindowOptions` with transparent/custom titlebar, `inactive_frame_interval: None` so background player windows still render at full 60 fps, `window_min_size: 420x240`, Win32 icon via `app_icon::set_window_icon`).
   - Owns its own `Entity<Player>` (or **adopts/detaches** an existing tab's `Entity<Player>` seamlessly with zero stream reload when popping out a video!), its own `Entity<PlayerView>`, `FocusHandle`, compact custom titlebar (video title, always-on-top pin toggle via Win32 `SetWindowPos(HWND_TOPMOST/HWND_NOTOPMOST)`, re-dock to main window button, minimize/maximize/close), and optional collapsible queue drawer.
   - Supports independent volume, mute, speed, quality, captions, SponsorBlock, aspect ratio, fullscreen (`F` / double-click), and shortcuts via `ShortcutRegistry`.
   - Clean teardown in `on_window_closed`: saves playback progress (`save_progress(true)`), releases `Arc<Mpv>` on a background thread (so closing a window never stalls the UI thread), and only quits the application when *all* main + player windows have closed (`cx.windows()` check in `main.rs` updated so standalone `PlayerWindow` keeps app alive if main window is closed, or closes cleanly).
4. **Entry Points**:
   - Player bar & right-click menu button: **"Open in new window"** (moves/detaches current `Player` or opens video in a new `PlayerWindow`).
   - Video card & Local Media card context menu: **"Open in new window"**.
   - Topbar / shortcut (`Ctrl+Shift+N`): **"New player window"** (can play local files via drag-drop/file picker or pasted YouTube URLs).

---

## Feature Group 4 — Advanced Theme Customization (`src/theme.rs`)

### Goal
Transform the basic `Dark`/`Light`/`System` + 7-swatch palette into a rich, live-previewed theme customization engine while preserving existing themes as first-class presets.

### Architecture & Design
- **`src/theme.rs`**:
  - **`ThemeSpec` Struct** (serialized in `Settings::custom_theme: ThemeSpec` and preset library):
    - `id: String`, `name: String`, `dark: bool`
    - **Core Surface & Text Tokens** (hex `u32` + optional alpha): `bg`, `surface`, `surface2`, `hover`, `border`, `text`, `text2`, `text3`, `accent`, `link`, `chip`, `chip_active_bg`, `chip_active_fg`, `overlay`
    - **Player Chrome Tokens**: `seekbar_played` (defaults to `accent`), `seekbar_buffered`, `controls_bg`, `controls_shade_strength` (`0.0..=1.0`)
    - **Typography & Geometry**: `font_family: String` (`".SystemUIFont"`, `"Segoe UI"`, `"Inter"`, `"Cascadia Mono"`, custom system font), `corner_radius_scale: f32` (`0.0..=2.0`, harmonizing cards, buttons, and panels), `surface_opacity: f32` (for subtle translucent overlays/menus)
  - **Built-in Curated Presets**:
    - *Stream Dark* (default classic `0x0F0F0F`), *Stream Light* (`0xFFFFFF`), *System* (follows Windows Dark/Light), *TiyaTube Midnight* (deep indigo-slate), *OLED True Black* (`0x000000`), *Nordic Frost*, *Catppuccin Mocha*, *Rose Pine*.
  - **Arbitrary Hex Accent & Color Picker UI**:
    - Support any hex `#RRGGBB` accent color in addition to the 7 quick swatches (`app_icon::logo_svg(accent)` already dynamically recolors the in-app SVG for any `u32` hex; Win32 `HWND`/`.lnk` icons automatically map to the closest of the 7 embedded `.ico` resources via `app_icon::icon_accent`).
    - Provide an interactive color editor (preset swatches + hex input + RGB/HSL sliders) for each token in `Settings -> Appearance / Themes`, with **live instant preview** across all open windows (`Pal` + `gpui_kit::component::Theme::global_mut(cx)` + `refresh_windows()`).
  - **Theme Import / Export**:
    - Export current theme as a clean `.tiyatube-theme.json` file and import community theme files with validation and contrast-safety fallback.
  - **Backward Compatibility**:
    - Existing `Settings.theme` (`"dark"`, `"light"`, `"system"`) and `Settings.accent` continue to work seamlessly; when `theme == "custom"` (or a preset ID), `Pal` builds from `ThemeSpec` + `accent`.
