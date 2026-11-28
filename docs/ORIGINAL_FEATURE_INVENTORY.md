# Original Feature Inventory & Classification

Audit of upstream **Stream Tube v1.0.2** (`Avaneesh-Inamdar/Stream-Tube-Desktop`, commit `59fad98`) prior to any TiyaTube code changes.

Classification legend:
- **Fully implemented**: Complete end-to-end UI, backend logic, and persistence/error handling observed in source.
- **Partially implemented**: Working core with missing UI wiring, incomplete platform/edge coverage, or static/stubbed sub-controls.
- **Not implemented**: Absent from the codebase (either planned for TiyaTube or only referenced conceptually).
- **Broken or unverified**: Code contains a known defect, dead path, or relies on external runtime behavior not yet verified by live execution in this environment.

---

## 1. Application Shell, Navigation & Windows Integration

| Feature | Classification | Implementation Location | Notes |
|---|---|---|---|
| Single-instance lock & URI handoff (`streamtube://`) | **Fully implemented** | `src/links.rs:10-217`, `src/main.rs:109-112, 165-186` | Loopback TCP with 256-bit secret token + `AllowSetForegroundWindow` on Windows; auto-registers `HKCU\Software\Classes\streamtube`. |
| Window bounds save/restore & display validation | **Fully implemented** | `src/main.rs:32-78`, `src/ui/app.rs:908-914` | Persists `x`, `y`, `w`, `h`, `maximized` in SQLite `kv("window")`; ignores off-screen bounds. |
| Custom frameless topbar, Win32 snap layouts & caption controls | **Fully implemented** | `src/ui/app.rs:668-716, 2646-2810, 4040-4107` | `Shell` re-emits `WindowControlArea` hitboxes over cached `AppView` so dragging & Snap Layouts work during 60fps video. |
| Multi-tab browsing & pinned tabs | **Fully implemented** | `src/ui/app.rs:542-575, 1024-1039, 1591-1943` | Up to `MAX_TABS = 12`; middle-click/Ctrl+click opens background tabs; pinned tabs persisted in `kv("pinned_tabs")`. |
| Independent tab playback (multi-engine) | **Fully implemented** | `src/ui/app.rs:1628-1743`, `src/player/controller.rs:131-160, 295-335` | Up to 3 live `Mpv` engines (`MAX_BACKGROUND_PLAYERS = 2`); background tabs set `vid=no` (audio continues). |
| Windows system tray ("Minimize to tray") | **Fully implemented** | `src/tray.rs:1-155`, `src/ui/app.rs:957-963, 4008-4020` | `Shell_NotifyIconW`, `TaskbarCreated` recovery, localized Open/Quit context menu. |
| Windows System Media Transport Controls (SMTC) | **Fully implemented** | `src/media_controls.rs:1-128`, `src/main.rs:153-154` | Publishes title/channel/status, responds to Play/Pause/Next/Previous; bound to initial main `HWND`. |
| Windows display/sleep wake lock during video playback | **Fully implemented** | `src/player/mpv.rs:446-465, 606-627` | Uses `SetThreadExecutionState(ES_CONTINUOUS \| ES_SYSTEM_REQUIRED \| ES_DISPLAY_REQUIRED)` from `mpv-events`. |
| Windows Reveal in Explorer | **Fully implemented** | `src/ui/app.rs:4131-4183` | `SHOpenFolderAndSelectItems` on dedicated COM STA thread. |
| Windows auto-updater + portable ZIP update | **Fully implemented** | `src/updater.rs:1-375`, `src/ui/app.rs:3322-3513` | Checks GitHub Releases (pre-releases included), enforces `sha256` digest match, invokes Inno Setup silently with `/PORTABLEUPDATE=1`. |
| LAN Cast receiver | **Fully implemented** | `src/lan_cast.rs:1-241`, `src/ui/pages/settings.rs:668-696` | Private-IPv4 token-authenticated HTTP form accepting YouTube watch links. |
| Linux display fallback (Wayland/X11), MPRIS, Wayland idle inhibit | **Fully implemented** | `src/display.rs`, `src/mpris.rs`, `src/media_session.rs`, `src/idle_inhibit.rs`, `src/ui/topbar_drag.rs` | Guarded under `#[cfg(target_os = "linux")]` (except `media_session.rs` also compiled on Linux only). |
| Browser userscript (`stream-tube.user.js`) | **Fully implemented** | `userscript/stream-tube.user.js:1-168` | Floating "Open in Stream Tube" button + `Alt+S` + auto-open toggle on `youtube.com` / `m.youtube.com` / `music.youtube.com`. |
| Multiple independent native player windows | **Not implemented** | — | Only 1 main window + 1 `PipWindow` global (`src/ui/pip.rs`) exist. |

---

## 2. YouTube Integrations & Browsing

| Feature | Classification | Implementation Location | Notes |
|---|---|---|---|
| Innertube anonymous browsing (Home, Explore, Search, Channel, Playlist, Watch, Shorts) | **Fully implemented** | `src/api/innertube.rs:1-2060`, `src/api/json.rs:1-534` | Recursive renderer/ViewModel parser pruning `AD_RENDERERS` and `AD_MARKERS`. |
| Search filters (`sp` protobuf) & live suggestions | **Fully implemented** | `src/api/innertube.rs:548-735`, `src/ui/pages/search.rs`, `src/ui/app.rs:1980-2017` | Date, Type, Duration, Features (Live, 4K, HD, CC, CC-license, HDR), Sort; local search history + YouTube/Google suggest. |
| TV OAuth device-code sign-in & token refresh | **Fully implemented** | `src/api/auth.rs:1-841`, `src/ui/app.rs:1106-1209, 1370-1449` | Powers personal Home, Subscriptions feed, Music mixes, Like/Subscribe, Playlists edit, Live chat send, Search history sync. |
| Browser session cookie capture (CDP over pipes) & `cookies.txt` import | **Fully implemented** | `src/api/web.rs:1-794`, `src/ui/app.rs:413-442, 1211-1368` | Clean temp browser profile; pipe-only CDP; `cookies.txt` import (`import_cookies_txt`, `L713-734`) leaves `page_id` as `None` (no brand-channel selection). |
| Cross-device YouTube watch history sync & playback reporting | **Fully implemented** | `src/api/history.rs:1-309`, `src/api/web/reporting.rs:1-480`, `src/ui/history.rs:1-123`, `src/store.rs:915-1028` | Merges Web/TV history with local grace window; sends `videostatsPlaybackUrl` / `videostatsWatchtimeUrl` pings. |
| Multi-client stream extraction (`visionos`, `tv`, `ios`, `android`, `android_vr`, `yt-dlp`) | **Fully implemented** | `src/api/streams.rs:1-1346` | 4h in-memory cache, hover prefetch, Kids/age-restricted/bot-check fallbacks, `yt-dlp` signed-in retry. |
| EJS stream URL JavaScript challenge solver | **Partially implemented** | `src/api/jsc.rs:1-439`, `third_party/ejs/` | Deno/Node/embedded QuickJS (`rquickjs`) solver works, but `third_party/ejs/*.min.js` in repo is **unused**; `jsc::scripts()` downloads from GitHub on first use (fails if completely offline on cold profile). |
| Local subscription feed + Channel profiles | **Fully implemented** | `src/feed.rs:1-139`, `src/ui/pages/subscriptions.rs:1-614`, `src/store.rs:672-758` | 8-worker parallel Innertube/RSS refresh; profile chips (`ChannelsPage` lacks profile rename/custom color UI). |
| Local "For you" recommendations (no account) | **Fully implemented** | `src/recommend.rs:1-105`, `src/ui/pages/home.rs:300-319` | Uses local watch/search history seeds + `watch_next` / `search`, 20-min cache. |
| Home "Recently uploaded" chip & startup feed cache | **Fully implemented** | `src/ui/pages/home.rs:50-142, 265-322` | 14-day recent uploads filter; 3-day startup feed cache. |
| Live streams & Live chat (Top / All + send message) | **Fully implemented** | `src/ui/pages/watch.rs:17-31, 189-424`, `src/api/innertube.rs:1623-1636`, `src/api/auth.rs:808-841` | Polled live chat with Owner/Mod/Member/SuperChat styling; sending requires TV OAuth sign-in. |
| Watch comments (Top/Newest, Timed mode, nested replies, compose, like) | **Partially implemented** | `src/ui/pages/watch.rs:566-671, 981-1381`, `src/api/innertube.rs:1423-1618` | Comment **dislike** button (`watch.rs:1170`) is a static icon with no click handler; posting/liking requires browser `web` session. |
| Shorts vertical player & comments drawer | **Partially implemented** | `src/ui/pages/shorts.rs:1-1009`, `src/player/shorts_preload.rs:1-383` | Vertical wheel/touchpad/keyboard stepping, preloading (up to 5 ahead), YT layout tweaks; Shorts comments lack like/reply/compose/Timed controls (`thumbs-up` at `L487` is display-only). |
| Local playlists (`Watch later`, `Favorites`, custom) & YouTube playlists | **Fully implemented** | `src/store.rs:1151-1302`, `src/ui/pages/library.rs`, `src/ui/pages/playlist.rs`, `src/ui/app.rs:3523-3682` | Local reorder/rename/delete/Remove watched + remote account playlist viewing/editing. |
| Import / Export (Takeout, NewPipe, FreeTube, OPML, JSON backup) | **Fully implemented** | `src/import.rs:1-379`, `src/ui/pages/settings.rs:1209-1250` | OPML/CSV silently succeed on 0 matches unlike JSON; minor no-op branch at `import.rs:266`. |

---

## 3. Player, Audio, Subtitles & Third-Party Enhancements

| Feature | Classification | Implementation Location | Notes |
|---|---|---|---|
| `libmpv` playback engine & software frame upload | **Fully implemented** | `src/player/mpv.rs:1-869`, `src/player/controller.rs:337-458, 483-527` | Dynamic DLL loading + Khronos `vulkan-1.dll` preload; `sw` `bgr0` render context; `hwdec=auto-copy`; `RenderImage` upload + explicit GPU drop. |
| Local HTTP stream proxy (`/s/`, `/h/`, `/p/`, `/c/`) | **Fully implemented** | `src/player/proxy.rs:1-1168` | Token-authenticated loopback server; chunked range prefetch, HLS variant selection, opening segment prefetch, VTT normalization cache. |
| Quality, codec (`AV1`/`VP9`/`H.264`), SDR pref & Enhanced bitrate | **Fully implemented** | `src/api/streams.rs:1222-1329`, `src/player/controller.rs:1238-1281`, `src/player/view.rs:1960-1981` | Remembers last quality when enabled; `avc=1` decoder stall fallback. |
| Speed control, 0.25x/0.05x steps, per-channel speed, 2x hold boost | **Fully implemented** | `src/player/controller.rs:1758-1798`, `src/player/view.rs:496-525, 1982-2005`, `src/store.rs:1306-1327` | Long-press mouse (450 ms) or hold `Space` boosts 2x; per-channel speed saved in SQLite `channel_speed`. |
| Audio track selector, Force original audio, 5-preset Equalizer, Audio-only | **Fully implemented** | `src/player/controller.rs:184-198, 1243, 1486-1522`, `src/player/view.rs:375-404, 1927-1935, 2031-2059` | Uses mpv `af` ffmpeg `equalizer` filter chains. |
| Captions (VOD normalization, live VTT, style options + live preview) | **Fully implemented** | `src/player/captions.rs:1-523`, `src/player/controller.rs:1342-1457, 1910-2291`, `src/ui/pages/settings.rs:218-248, 768-798` | SmartTube/ExoPlayer line deduplication, 40-grapheme wrapping, font/color/opacity/bg/edge customization. |
| SponsorBlock (11 categories, auto-skip/ask/show/off, vote, stats) | **Partially implemented** | `src/api/services.rs:17-98, 263-351`, `src/player/controller.rs:877-950`, `src/player/view.rs:703-762` | Segment skip, unskip, upvote/downvote, mute, and stats card work; minor bug in `sponsor_viewed` (`services.rs:95-98`) calling `http::post_json` on non-JSON response without URL-encoding `uuid`. |
| DeArrow titles/thumbnails & Return YouTube Dislike | **Fully implemented** | `src/api/services.rs:100-183`, `src/ui/cards.rs:39-70`, `src/ui/pages/watch.rs:703-747` | Lazy DeArrow lookup with 4000-entry cache; RYD zero-all filtering. |
| Archived YouTube Annotations overlay | **Partially implemented** | `src/api/annotations.rs:1-387`, `src/player/view.rs:805-938` | Fetches `.xml.gz` from Archive Team bucket and renders clickable notes/highlights; `movingRegion` keyframes with >2 points use static first-rect bounds (`annotations.rs:312-315`). |
| Seekbar chapters, storyboard hover thumbnails, heatmap & Jump ahead | **Fully implemented** | `src/player/view.rs:1225-1600`, `src/ui/pages/watch.rs:1385-1492` | Chapter side panel, 192px cropped storyboard previews, most-replayed heat curve + Jump ahead pill. |
| Hover video previews on thumbnail cards | **Fully implemented** | `src/player/preview.rs:1-437`, `src/ui/cards.rs:415-423` | Dedicated muted `640x360` `Mpv` instance (`360p`) with interactive scrub bar. |
| Ultrawide aspect modes & Auto black-bar crop | **Fully implemented** | `src/player/aspect.rs:1-345`, `src/player/view.rs:285-360` | `Original`, `Auto` (48-point bar sampler), `Zoom to fill`, `Stretch`, `21:9`, `18:9`, `32:9` (`Z` shortcut). |
| Stats for nerds, frame stepping, loop, screenshots, external player | **Fully implemented** | `src/player/controller.rs:1532-1594, 1800-1823`, `src/player/view.rs:945-1093, 1774-1838`, `src/downloads.rs:492-632` | `Shift+I`, `,`/`.`, `screenshot-to-file`, VLC/mpv/default `.m3u` external launch. |
| In-app miniplayer & Floating Picture-in-Picture (PiP) | **Fully implemented** | `src/ui/app.rs:3140-3262`, `src/ui/pip.rs:1-295` | Draggable/resizable in-app miniplayer + `WindowKind::PopUp` PiP window with Win32 `WM_NCLBUTTONDOWN` move. |
| Music Mode (`MusicBar` + Now Playing) | **Fully implemented** | `src/ui/music.rs:1-342`, `src/ui/pages/watch.rs:1624-1786` | Persistent 72px bottom bar + cover art/video toggle + queue view. |
| **In-app local media playback & Local media library** | **Not implemented** | — | `downloads::open_file` (`src/downloads.rs:693-716`) only launches external OS apps; no local folder scanning, metadata indexing, or `libmpv` local-file playback inside TiyaTube. |

---

## 4. Downloads, Settings, Themes, Shortcuts & i18n

| Feature | Classification | Implementation Location | Notes |
|---|---|---|---|
| Download manager (`yt-dlp` + `FFmpeg` + native 360p/audio fallback) | **Partially implemented** | `src/downloads.rs:1-1025`, `src/ui/pages/downloads.rs:1-131`, `src/ui/app.rs:2071-2344` | Full queue, progress, cancel, SponsorBlock chapters, tool auto-fetch (`yt-dlp` / `ffmpeg` SHA-256 verified) work on Windows & Linux; `FFMPEG_ASSET`/`YTDLP_ASSET` (`downloads.rs:787, 977`) omit macOS asset names. |
| Transcript / Subtitles export (`.txt`, `.srt`) | **Fully implemented** | `src/downloads/transcript.rs:1-319`, `src/ui/transcript_menu.rs:1-195` | Searchable track picker, paragraph segmentation, overlapping ASR cue clamping. |
| Settings UI (12 sections + live cross-section search) | **Fully implemented** | `src/ui/pages/settings.rs:1-1493`, `src/store.rs:16-396` | Minor dead code: unused `InputState` entries for `region`/`language`/`captions_lang` (`L66-67, 74`); `Box::leak` per SponsorBlock category row (`L869`); Privacy clear buttons don't call `refresh_all_pages`. |
| Content filters (hide toggles, blocked keywords/channels, hidden videos) | **Fully implemented** | `src/store.rs:1332-1357`, `src/ui/pages/settings.rs:967-1063`, `src/ui/cards.rs:250-274` | Applied across Home, Subscriptions, Search, Channel, Shorts. |
| Theme mode (`Dark`, `Light`, `System`) + 7 accents + dynamic icons | **Fully implemented (Basic)** | `src/ui/mod.rs:21-108`, `src/ui/app_icon.rs:1-213`, `src/ui/pages/settings.rs:388-411, 665-666` | Preserves basic Dark/Light/System + 7 accents; **lacks** custom color editing, preset gallery, custom fonts, surface/opacity controls, and theme import/export. |
| **Advanced theme customization** | **Not implemented** | — | Target new feature group #4. |
| Keyboard shortcuts (playback, tabs, nav, Cyrillic layout mapping) | **Fully implemented (Hardcoded)** | `src/ui/app.rs:70-107, 2348-2642`, `src/ui/pip.rs:189-238`, `src/ui/widgets.rs:131-166` | Only `seek_step` is configurable; no GPUI `actions!` registry, key remapping UI, conflict detection, or persistence. |
| **Advanced keyboard shortcut manager** | **Not implemented** | — | Target new feature group #2. |
| Interface localization (11 languages) & YouTube content locales | **Fully implemented** | `src/i18n.rs:1-257`, `src/i18n/locales/*.json`, `src/locale.rs:1-238` | Embedded JSON catalogs validated by unit tests (`every_language_has_the_same_messages_and_arguments`). |

---

## 5. Build & Packaging Verification Status in Current Workspace

| Component | Classification | Location | Notes |
|---|---|---|---|
| Desktop compilation & tests (`cargo build` / `cargo test`) | **Broken or unverified** (on this host right now) | `Cargo.toml`, `.cargo/config.toml` | `rustc` / `cargo` are not installed on `PATH` on this Windows host at audit time (verified via `Get-Command`), though `D:\Project-Code\tools\mpv-dev\libmpv-2.dll` and `cmake` are present locally and CI passes via `.github/workflows/windows.yml`. |
| Windows Inno Setup installer & portable ZIP | **Fully implemented** (source/CI) | `installer/streamtube.iss`, `.github/workflows/windows.yml`, `.github/workflows/release.yml` | Needs rebranding from `Stream Tube` / `streamtube` to `TiyaTube` / `tiyatube`. |
