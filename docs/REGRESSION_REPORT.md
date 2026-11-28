# TiyaTube Feature Parity & Regression Report

**Stage**: Original Feature Parity Verification (vs. upstream `Avaneesh-Inamdar/Stream-Tube-Desktop` v1.0.2, commit `59fad98`)  
**Date**: 2026-11-28  

## Verification Scope & Build Environment Notice

- **Source-to-backend audit**: Every feature listed below was traced end-to-end across UI handlers, state/SQLite stores, API clients, `libmpv` bindings, proxy/downloader pipelines, and Win32/GPUI hooks in the current workspace.
- **Stage 2 diff audit**: All Rust (`src/`), build (`Cargo.toml`, `build.rs`), asset (`assets/`), installer (`installer/tiyatube.iss`), userscript (`userscript/tiyatube.user.js`), CI/packaging, and all 10 `src/i18n/locales/*.json` catalogs were audited against upstream `59fad98`.
- **i18n JSON parity check**: Verified via PowerShell `.NET JavaScriptSerializer` across all `916` keys × `10` non-English locales (`0` missing keys, `0` empty values, `0` `{0}/{1}/{2}/{3}` placeholder mismatches).
- **Compilation & unit tests (`cargo check` / `cargo test`)**: **Not executed on this workstation** because `rustc`, `cargo`, `rustup`, Visual Studio Build Tools, and Windows SDK are not installed on this Windows host (verified via `Get-Command`, `winget list`, and standard install paths). Runtime execution and `cargo check`/`cargo test` remain **Pending Toolchain** until built on Windows MSVC `1.85+` or GitHub Actions CI.

### Classification Legend
- **Preserved (Working in Source)**: End-to-end UI, backend/API/mpv/SQLite wiring, and persistence intact in source after TiyaTube rebranding.
- **Fixed in Parity Pass**: Pre-existing or rebrand-adjacent defect identified during end-to-end tracing and fixed directly in source.
- **Partial / Pre-existing Upstream Gap**: Core works, with a specific sub-control or edge case documented as partial in upstream v1.0.2 (not stripped or stubbed by TiyaTube).

---

## 1. YOUTUBE Features

| Feature | Status | Evidence (`file:line`) | Notes |
|---|---|---|---|
| **Home feed, chips, For you, Recently uploaded** | **Preserved** | `src/ui/pages/home.rs:40-142, 256-560`, `src/recommend.rs:19-105`, `src/api/web.rs:277-286`, `src/api/auth.rs:452-455` | Priority chain (`web::home` -> `auth::home` -> local `recommend::for_you` -> local `feed` -> `explore`), 3-day startup cache, 14-day `Recently uploaded` chip, infinite scroll continuations. |
| **Explore** | **Preserved** | `src/api/innertube.rs:1623-1636`, `src/ui/pages/home.rs:366-376, 519-535`, `src/ui/app.rs:3091-3101` | 7 category chips, sidebar routes (`Route::Explore(i)`), Music category mix + Music mode integration when signed in. |
| **Search, protobuf `sp` filters & live suggestions** | **Preserved** | `src/api/innertube.rs:550-719`, `src/ui/pages/search.rs:184-319`, `src/ui/app.rs:1990-2068, 2749-2803` | Encodes date/type/duration/features/sort protobuf `sp`, paginated results, local + suggestqueries autocomplete, direct YouTube / `@handle` / `tiyatube:` / `streamtube:` URL navigation. |
| **Shorts (vertical nav, preloading, comments)** | **Fixed / Partial** | `src/ui/pages/shorts.rs:53-251, 316-386, 538-553, 625-683`, `src/player/shorts_preload.rs:83-383` | Vertical wheel/keyboard stepping, 280ms slide transition, and `MAX_AHEAD = 5` stream preloader preserved. **Fixed**: Shorts comments now use `innertube::account_comments` and sort chips gate pointer/hover state on token availability. **Upstream partial**: Shorts comment thumbs-up (`shorts.rs:487`) is display-only with no compose/dislike UI. |
| **Subscriptions (local feed, refresh, profiles)** | **Preserved** | `src/ui/pages/subscriptions.rs:37-614`, `src/feed.rs:12-139`, `src/store.rs:712-822`, `src/api/auth.rs:489-686` | 8-worker parallel channel/RSS refresh, SQLite `feed_cache`, TV OAuth subscription sync + `Load older videos`, custom SQLite channel profiles. |
| **Channels** | **Preserved** | `src/ui/pages/channel.rs:11-436`, `src/api/innertube.rs:827-978` | Tabs, `Latest`/`Popular`/`Oldest` sort, inline search, Subscribe toggle, per-channel speed reset, channel blocking menu. |
| **Playlists (local + remote YouTube)** | **Preserved (Caveat)** | `src/ui/pages/playlist.rs:16-610`, `src/ui/pages/library.rs:380-513`, `src/store.rs:1202-1342`, `src/ui/app.rs:3578-3686` | Local reorder/rename/delete/`Remove watched` and remote `WL`/`LL`/user playlists preserved. *Upstream caveat*: `Dialog::SaveToPlaylist` pre-checks live remote membership for Favorites (`dlg-account-favorites`), while other YT playlists start unchecked per session. |
| **Authentication (TV OAuth, CDP browser capture, `cookies.txt`)** | **Preserved** | `src/api/auth.rs:134-255`, `src/api/web.rs:291-734`, `src/ui/app.rs:413-442, 1100-1556` | Device-code flow + refresh token renewal, isolated clean browser CDP pipe capture, and `cookies.txt` import all intact. |

---

## 2. CONTENT Features

| Feature | Status | Evidence (`file:line`) | Notes |
|---|---|---|---|
| **Comments & nested replies** | **Preserved (Partial Dislike)** | `src/ui/pages/watch.rs:567-671, 981-1381`, `src/api/innertube.rs:1451-1618` | Top/Newest sort, Timed mode (`500ms` ticker + clickable timestamps), depth-3 replies, compose/reply, and comment like/unlike work end-to-end. *Upstream partial*: comment dislike icon (`watch.rs:1170`) has no click handler/Innertube backend command. |
| **Live streams & Live chat** | **Preserved** | `src/ui/pages/watch.rs:17-31, 189-424`, `src/api/innertube.rs:1267-1276, 1878-1945`, `src/api/auth.rs:808-841`, `src/player/controller.rs:1156-1185` | Live edge jump, Top/All chat tokens, 1–10s polling, Owner/Mod/Member/SuperChat rendering, and TV-authenticated message sending. |
| **History (local SQLite, remote sync, Watch reporting)** | **Preserved** | `src/store.rs:826-1068`, `src/api/history.rs:37-309`, `src/api/web/reporting.rs:50-480`, `src/ui/pages/library.rs:19-378` | SQLite `tiyatube.db` `history` + `history_sync`, remote merge with 30s grace & tombstones, `videostatsPlaybackUrl`/`videostatsWatchtimeUrl` pings flushed on exit. |
| **Watch Later & Liked videos (`WL`, `LL`, `Favorites`)** | **Preserved** | `src/ui/app.rs:3019-3040`, `src/ui/cards.rs:198-218`, `src/ui/pages/watch.rs:809-850`, `src/store.rs:655-662` | Uses remote `WL` / `FL*` / `LL` when signed in, falls back to local SQLite protected playlists when signed out. |

---

## 3. PLAYER Features

| Feature | Status | Evidence (`file:line`) | Notes |
|---|---|---|---|
| **`libmpv` & hardware decoding (`hwdec=auto-copy`)** | **Preserved** | `src/player/mpv.rs:210-231, 382-465`, `src/player/controller.rs:345-408, 850-855, 1379-1381` | Preloads `vulkan-1.dll`, loads `libmpv-2.dll`, renders `sw` `bgr0` frames into GPUI `RenderImage`, supports `hwdec=auto-copy` + stall fallback to `no`. (`third_party/mpv` & `vulkan` remain CI/runtime-staged, not checked into git.) |
| **Video quality & codecs (`AV1` / `VP9` / `H.264`)** | **Preserved (Partial HLS)** | `src/api/streams.rs:1246-1294`, `src/player/proxy.rs:250-263`, `src/player/controller.rs:1502-1511`, `src/player/view.rs:1960-1980` | Multi-client stream resolution, quality picker, SDR preference, remember last quality, `avc=1` stall fallback. *Upstream partial*: `proxy::select_master` does not check `enhanced_bitrate`, and codec choice is global in Settings. |
| **Audio quality, tracks, EQ & audio-only** | **Preserved (Partial HLS)** | `src/player/controller.rs:184-198, 1243, 1486-1522, 1741-1748`, `src/player/view.rs:375-404, 1927-1935` | `opus` bitrate maximization, track language choice, Force original audio, 5-preset `af` equalizer, `vid=no` audio-only cover mode. *Upstream partial*: no manual audio bitrate selector; `hls_only` streams still disable video via `mpv` `vid=no`. |
| **Subtitles / Captions (VOD, live VTT, styling & preview)** | **Preserved (Partial Preview)** | `src/player/captions.rs:1-523`, `src/player/controller.rs:1342-1457`, `src/ui/pages/settings.rs:218-248, 768-798` | ExoPlayer/SmartTube dedup + wrapping via `/c/` proxy, live VTT passthrough, caption styling options. *Upstream partial*: `caption_preview` omits edge outline/shadow rendering when background is off. |
| **Chapters panel & seekbar markers** | **Preserved** | `src/api/innertube.rs:1280-1312`, `src/player/view.rs:1258-1371, 1544-1567`, `src/ui/pages/watch.rs:907-963, 1385-1492` | Chapter seekbar segmentation, `Ctrl+Left`/`Ctrl+Right` navigation, live active-chapter side panel. |
| **Seek storyboard previews & heatmap** | **Preserved** | `src/api/streams.rs:926-960`, `src/api/innertube.rs:1313-1329`, `src/player/view.rs:1230-1413, 1575-1600` | Cropped 192px storyboard hover thumbnails, 34px most-replayed heat curve, `Jump ahead` button. |
| **Playback speed, per-channel speed & 2x boost** | **Preserved** | `src/player/controller.rs:1757-1798`, `src/store.rs:1346-1367`, `src/player/view.rs:510-523`, `src/ui/app.rs:2370-2382` | `0.1x..5.0x`, SQLite `channel_speed`, 450ms hold or `Space` hold 2x boost. |
| **Queue & Music Mode** | **Preserved (No Reorder)** | `src/player/controller.rs:165-182, 675-744`, `src/ui/pages/watch.rs:1494-1786`, `src/ui/music.rs:1-342` | Enqueue, playlist load + paging, shuffle, clear, autoplay next, `MusicBar` + Now Playing. *Upstream missing*: no drag/button queue reorder on active playback queue (only local playlists have up/down reorder). |
| **Screenshots** | **Preserved** | `src/player/controller.rs:1810-1823`, `src/player/view.rs:1045` | Saves `<video_id>-<secs>.png` via `screenshot-to-file` into `Pictures\TiyaTube`. |
| **Fullscreen, Theater mode & Mini-player** | **Fixed / Preserved** | `src/ui/app.rs:230-275, 2358-2368, 3150-3272`, `src/player/view.rs:205, 1107-1215`, `src/ui/pages/watch.rs:1914-1982` | Fullscreen, windowed fullscreen, theater + full-height theater, draggable/resizable mini-player. **Fixed**: `capture_fullscreen_escape` now calls `main_view.close_menu(cx)` first so `Escape` closes an open player gear menu before exiting fullscreen. |

---

## 4. ADVANCED Features

| Feature | Status | Evidence (`file:line`) | Notes |
|---|---|---|---|
| **SponsorBlock** | **Fixed** | `src/api/services.rs:19-98, 264-330`, `src/player/controller.rs:878-950`, `src/player/view.rs:703-762`, `src/ui/pages/settings.rs:814-965` | 11 categories, skip/ask/show/off, mute action, voting, stats card. **Fixed**: `sponsor_viewed` now uses `http::post_json_status` + `http::urlencode(uuid)` instead of `post_json` so SponsorBlock's non-JSON HTTP 200 `"OK"` reply succeeds without JSON parse failure. |
| **DeArrow** | **Fixed** | `src/api/services.rs:102-157`, `src/ui/cards.rs:40-70`, `src/ui/pages/watch.rs:714-720` | Lazy branding cache & thumbnail replacement preserved. **Fixed**: Watch page title now calls `cards::branded(&video_item, cx).0` when `dearrow_titles` is enabled so DeArrow fetches automatically even on direct Watch navigation. |
| **Return YouTube Dislike** | **Preserved** | `src/api/services.rs:161-183`, `src/ui/pages/watch.rs:705-713`, `src/ui/pages/shorts.rs:192-204` | Dislike counts & ratio bar preserved cleanly. |
| **Proxy settings** | **Preserved** | `src/api/http.rs:33-57`, `src/ui/mod.rs:129-159`, `src/player/controller.rs:403-405`, `src/downloads.rs:390-392`, `src/main.rs:102-105` | HTTP/HTTPS/SOCKS4/SOCKS5 via `NetworkAgent`, GPUI `UreqHttp`, local proxy `local_pass`/`local_hls`, `mpv` `http-proxy`, `yt-dlp --proxy`, `NO_PROXY` for loopback. |
| **Content filtering** | **Preserved (No Mixes Toggle)** | `src/store.rs:1372-1397`, `src/ui/pages/settings.rs:967-1063` | `hide_shorts`, `hide_live`, `hide_upcoming`, `hide_watched_in_feed`, `blocked_keywords`, `hidden_videos` applied across feeds/search/watch/shorts. *Upstream missing*: no dedicated `hide_mixes` filter. |
| **Channel blocking** | **Preserved** | `src/store.rs:1372-1397`, `src/ui/cards.rs:264-273`, `src/ui/pages/channel.rs:341-400`, `src/ui/pages/settings.rs:994-1010` | Block/unblock from cards, channel page, and settings (`blocked_channels`). |

---

## 5. DOWNLOADS Features

| Feature | Status | Evidence (`file:line`) | Notes |
|---|---|---|---|
| **Video, audio & subtitle/transcript downloads** | **Fixed / Preserved** | `src/downloads.rs:56-484`, `src/downloads/transcript.rs:1-319`, `src/ui/transcript_menu.rs:14-195` | Multi-quality `yt-dlp` + native 360p/m4a fallback + `.txt`/`.srt` searchable transcript export. **Fixed**: manually entering `download_dir` in Settings (`settings.rs:88-95`) now sets `download_dir_chosen = true`. |
| **Queue, concurrency, persistence & cancellation** | **Fixed / Preserved** | `src/downloads.rs:199-263, 732-778`, `src/ui/pages/downloads.rs:18-130`, `src/ui/app.rs:2081-2354` | Max 3 running jobs, SQLite `download_history`, child process kill on cancel. **Fixed**: topbar downloads dropdown (`app.rs:2192`) now shows `j.detail` directly (speed/ETA or native MB progress) instead of splitting on missing `"at"`. |
| **FFmpeg / `yt-dlp` SHA-256 auto-fetch & external player** | **Preserved** | `src/downloads.rs:492-1025`, `src/ui/app.rs:4186-4238` | SHA-256 verified GitHub downloads, VLC/mpv/`tiyatube-play.m3u` external launch, Win32 `SHOpenFolderAndSelectItems` file reveal. |

---

## 6. WINDOWS Integration Features

| Feature | Status | Evidence (`file:line`) | Notes |
|---|---|---|---|
| **System tray (`Minimize to tray`)** | **Preserved** | `src/tray.rs:1-155`, `src/ui/app.rs:958-964, 4139-4150` | Subclassed `Shell_NotifyIconW` with resource icon `1` (`assets/tiyatube.ico`), `"TiyaTube"` tooltip, `TaskbarCreated` recovery, Open/Quit menu. |
| **SMTC media controls & display wake lock** | **Preserved** | `src/media_controls.rs:1-128`, `src/player/mpv.rs:446-465, 606-628` | Win32 `ISystemMediaTransportControlsInterop` (follows active `PlayerHandle` tab) and `SetThreadExecutionState` wake lock. |
| **Notifications (in-app toasts)** | **Preserved** | `src/ui/mod.rs:164-225`, `src/ui/app.rs:3778-3837` | 4-slot action-capable in-app GPUI toast overlay preserved (OS-level Windows notification API in vendored GPUI is not used upstream either). |
| **Background playback & independent tab engines** | **Fixed / Preserved** | `src/ui/app.rs:929-952, 1638-1773`, `src/player/controller.rs:131-160, 295-335` | Minimize pause/restore and up to 3 concurrent tab `Mpv` engines preserved. **Fixed**: `AppView::tab_label` (`app.rs:1764-1769`) now searches `tab_players(cx)` so background Watch tabs show their actual video title. |
| **Browser tabs & Floating PiP** | **Preserved** | `src/ui/app.rs:543-575, 1601-1953`, `src/ui/pip.rs:1-295` | 12-tab limit, persisted pinned tabs, middle-click/Ctrl+click open, `WindowKind::PopUp` always-on-top PiP with Win32 `WM_NCLBUTTONDOWN` drag. |
| **URL handling (`tiyatube://`, legacy `streamtube://`, IPC)** | **Preserved** | `src/links.rs:7-185`, `src/main.rs:109-118, 163-186`, `installer/tiyatube.iss:67-70` | Registers `HKCU\Software\Classes\tiyatube`, token-authenticated loopback TCP handoff (`TIYATUBE`), backward-compatible `streamtube://` normalization. |
| **Startup splash, accent icons & Application settings** | **Fixed / Preserved** | `src/ui/app.rs:2385-2392, 3976-4022`, `src/ui/app_icon.rs:106-205`, `src/ui/pages/settings.rs:1-1502`, `src/store.rs:428-505` | All 12 settings sections, live search, atomic settings + SQLite `tiyatube.db` persistence, and non-destructive `StreamTube` -> `TiyaTube` profile copy migration preserved. **Fixed**: pressing any key during the 750ms startup splash dismisses it immediately, and `app_icon::update_menu_icon` matches `0xF0307E` explicitly with `0xFF0033` default. |

---

## Summary of Fixes Applied in This Parity Pass

1. **SponsorBlock viewed ping** ([services.rs](file:///d:/Project-Code/TiyaTube/src/api/services.rs#L94-L98)): Switched `sponsor_viewed` from `http::post_json` to `http::post_json_status` with `http::urlencode(uuid)`.
2. **Fullscreen Escape precedence** ([app.rs](file:///d:/Project-Code/TiyaTube/src/ui/app.rs#L2358-L2371)): Close open `PlayerView::menu` before exiting fullscreen on `Escape`.
3. **DeArrow on direct Watch navigation** ([watch.rs](file:///d:/Project-Code/TiyaTube/src/ui/pages/watch.rs#L716)): Reused `cards::branded(&video_item, cx).0` so uncached DeArrow titles still load asynchronously.
4. **Topbar downloads progress speed/ETA** ([app.rs](file:///d:/Project-Code/TiyaTube/src/ui/app.rs#L2192-L2196)): Rendered `j.detail` directly instead of splitting on a nonexistent `"at"` substring.
5. **Background tab titles** ([app.rs](file:///d:/Project-Code/TiyaTube/src/ui/app.rs#L1764-L1769)): Looked up titles across `tab_players(cx)` for `independent_tab_playback`.
6. **Settings download folder flag** ([settings.rs](file:///d:/Project-Code/TiyaTube/src/ui/pages/settings.rs#L88-L96)): Set `download_dir_chosen = true` when updating `download_dir` in Settings.
7. **Shorts comments account parity & sort chip affordance** ([shorts.rs](file:///d:/Project-Code/TiyaTube/src/ui/pages/shorts.rs#L316-L386)): Switched to `innertube::account_comments` and gated sort-chip cursor/hover on `tok.is_some()`.
8. **Splash key dismissal & accent fallback** ([app.rs](file:///d:/Project-Code/TiyaTube/src/ui/app.rs#L2385-L2392), [app_icon.rs](file:///d:/Project-Code/TiyaTube/src/ui/app_icon.rs#L192-L200)): Key press dismisses splash immediately; `update_menu_icon` defaults to `#FF0033`.
