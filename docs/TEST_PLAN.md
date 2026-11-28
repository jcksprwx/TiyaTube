# TiyaTube Test & Verification Plan

---

## 1. Existing Automated Test Baseline

All existing unit tests must continue to pass without relaxation under `cargo test --release --locked` (using isolated temporary profile directories via `#[cfg(test)]` in `store::data_dir()`):

| Module | Existing Test Coverage |
|---|---|
| `src/store.rs` | `theater_settings_round_trip_and_default_to_off`, `a_bad_field_keeps_the_others`, `damaged_database_is_rebuilt`, `a_check_that_could_not_run_is_not_damage`, `damaged_database_with_its_journal_is_rebuilt`, `queued_progress_writes_land_in_order`, history merge conflict resolution (`history_merge_tests`) |
| `src/player/mpv.rs` | `missing_dll_explains_how_to_open_the_portable_app`, `existing_dll_keeps_the_windows_loader_error` |
| `src/player/view.rs` | `explains_youtube_bot_check_errors`, `keeps_unrelated_playback_errors`, `keeps_the_premature_end_notice` |
| `src/player/aspect.rs`, `captions.rs`, `controller.rs`, `proxy.rs`, `shorts_preload.rs` | Aspect bar detection & layout math, WebVTT cue normalization & wrapping, proxy token/range/HLS handling, Shorts preload limits |
| `src/api/*` | Innertube URL/JSON/relative-time parsing, SponsorBlock/DeArrow/RYD parsing, annotations XML parser, EJS cache/runtime probes, stream selection |
| `src/ui/app.rs` | `accepts_russian_shortcut_keys`, `links_keep_time_and_playlist`, `account_favorites_prefers_legacy_ids_and_excludes_built_in_lists`, `tabs_keep_playing_and_pip_stays_with_its_tab` (`#[ignore]` live window smoke test) |
| `src/ui/pages/*`, `src/ui/widgets.rs` | `settings_search_accepts_dotted_and_dotless_i`, `youtube_and_caption_languages_follow_unless_chosen_separately`, `keeps_search_rank_when_pages_repeat_results`, `account_feed_survives_profile_switches_and_local_fallback`, `older_feed_stays_virtualized_by_rows_in_both_layouts`, `clamp_tests` |
| `src/i18n.rs`, `src/import.rs`, `src/links.rs`, `src/lan_cast.rs`, `src/updater.rs`, `src/downloads.rs` | Locale completeness & placeholder parity across all 11 languages, CSV/FreeTube/NewPipe import parsing, scheme normalization & token auth, LAN Cast validation, version comparison & GitHub asset validation, `yt-dlp` iOS retry |

---

## 2. Unit & Integration Tests to Add for TiyaTube

### Phase 0: Rebrand & Migration
- `store::data_dir` migration test: verify existing `StreamTube/streamtube.db` + `settings.json` migrate cleanly to `TiyaTube/tiyatube.db` without losing settings, subscriptions, playlists, or history.
- `links::normalize` & `route_from_link`: verify both `tiyatube://open?url=...` and legacy `streamtube://open?url=...` resolve identically.
- `import::import_file`: verify `"tiyatube"`, `"streamtube"`, and `"ferrotube"` backup payloads all import cleanly.

### Feature 1: Local Media Library (`src/library/`)
- **Scanner unit tests**:
  - Recursive directory traversal filters only supported video/audio extensions, ignores hidden/non-media files, and handles non-ASCII Windows paths.
  - Incremental rescan detects newly added files, skips unchanged `(size, mtime)` files, updates modified files, and prunes deleted files from `local_media`.
- **Persistence & Playback tests**:
  - SQLite CRUD for `local_folders`, `local_media`, and resume progress (`progress`, `last_played_at`).
  - `Player::play_local` unit/integration check verifying local file path bypasses Innertube/SponsorBlock/proxy and populates `VideoItem`/`LocalMediaItem` cleanly; local media smoke playback against a generated synthetic MP4/MKV test fixture using `libmpv-2.dll`.
- **Security**: Verify path canonicalization and safe display for local paths; ensure local files never trigger YouTube watch-time reporting (`PlaybackReport`).

### Feature 2: Advanced Keyboard Shortcut Manager (`src/shortcuts.rs`)
- **Serialization & Migration**: Verify old `settings.json` without `shortcuts` loads all default bindings; partial user overrides merge cleanly while keeping new default actions.
- **Matching & Layout Parity**:
  - Verify `KeyChord` matching across modifiers (`Ctrl`, `Shift`, `Alt`), Russian Cyrillic keys (`л` -> `k`, `а` -> `f`), and symbol keys (`<`, `>`, `-`, `+`, `/`, `'`).
  - Verify scope precedence (`Global` vs `Watch/Player` vs `Shorts` vs `TextInput` focus suppression).
  - Verify conflict detection identifies duplicate chords within overlapping scopes and supports clearing/rebinding.

### Feature 3: Multiple Independent Native Player Windows (`src/ui/player_window.rs`, `src/ui/windows.rs`)
- **State Isolation**:
  - Verify creating 2+ `Player` entities and `SlotBounds` instances keeps playback state, `PlayerSlot`, queue, speed, captions, and aspect mode independent per window.
  - Verify `proxy::prefetch_opening` handles concurrent keys from multiple windows without clearing another window's prefetch.
  - Verify active-window focus updates `PlayerHandle::active` for Windows SMTC without stopping playback in background player windows.
- **Window Lifecycle Smoke Test (`#[ignore]` GPU/native window test)**:
  - Open main window + 2 independent `PlayerWindow` instances, verify each renders frames independently, test detaching a tab player into a `PlayerWindow`, closing main window keeps `PlayerWindow` alive, closing last window flushes history and quits cleanly.

### Feature 4: Advanced Theme Customization (`src/theme.rs`)
- **Preset & Token Round-Trip**: Verify all built-in presets produce valid contrast-safe `Pal` values and serialize/deserialize cleanly with `settings_from_value`.
- **Import / Export Validation**: Verify invalid/malformed theme JSON falls back gracefully per-field without crashing; valid custom hex accents recolor `logo_svg` and map to nearest Win32 `.ico` resource via `app_icon::icon_accent`.

---

## 3. Manual Windows 10/11 QA Checklist

Run on a real Windows 10/11 x64 desktop with `libmpv-2.dll` staged:

1. **Original Feature Regression**:
   - Launch app -> Home feed, Search with filters, Watch 1080p/4K video, SponsorBlock skip + Unskip toast, DeArrow + RYD counts, Chapters panel, Storyboard hover thumbnails, Stats for nerds (`Shift+I`), Captions styling, Shorts scrolling, Live stream + Top/All chat, Music mode bar, Floating PiP + In-app miniplayer, Downloads (`yt-dlp` + `.srt` export), Minimize to tray, Windows SMTC media keys, `tiyatube://` & `streamtube://` link open.
2. **Local Media Library**:
   - Add a Windows folder with `.mp4`, `.mkv`, `.mp3`/`.flac`, and sidecar `.srt`; verify scan, thumbnails, search/filter/sort, playback inside TiyaTube with seek/speed/EQ/captions/aspect/stats, resume position saved on reopen, and deleted file pruning on rescan.
3. **Keyboard Shortcut Manager**:
   - Rebind `Play/Pause`, `Fullscreen`, `New Player Window`, test conflict warning, test Russian keyboard layout, restart app and confirm bindings persist, test Reset to Defaults.
4. **Multiple Independent Player Windows**:
   - Pop out a YouTube video from Watch page into a native `PlayerWindow`; open a second `PlayerWindow` playing a local `.mp4` simultaneously; verify independent audio/seek/speed/fullscreen/always-on-top, SMTC follows focused window, closing main window keeps player windows running, closing all exits cleanly without zombie processes.
5. **Advanced Theme Customization**:
   - Switch between Dark, Light, System, and new curated presets; customize accent hex + background/surface/font/corner radius live across all open windows (including `PlayerWindow`); export and re-import theme JSON.
6. **Installer & Portable Verification**:
   - Build `dist/TiyaTube-<version>-setup.exe` and portable ZIP; test fresh per-user install, `tiyatube://` protocol launch, and portable launch on clean directory.
