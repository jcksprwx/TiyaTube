<p align="center">
  A native YouTube &amp; local media client for <strong>Windows, macOS &amp; Linux</strong> written in Rust + GPUI by <strong>Rituraj</strong>.<br>
  No browser, no ads, no tracking — SponsorBlock, DeArrow, Return YouTube Dislike, Local Media Library, Multi-Window Player &amp; Theme Studio built in.<br>
  <a href="https://tiyatube.pages.dev/">Website</a> · <a href="https://github.com/jcksprwx/TiyaTube/releases">Releases</a> · <a href="RELEASE_NOTES.md">Release Notes</a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-0078D6" alt="Windows, macOS, Linux">
  <img src="https://img.shields.io/github/v/release/jcksprwx/TiyaTube?include_prereleases&sort=semver&label=release" alt="Latest release">
  <a href="https://github.com/jcksprwx/TiyaTube/releases"><img src="https://img.shields.io/github/downloads/jcksprwx/TiyaTube/total?label=downloads&color=FF0033&cacheSeconds=3600" alt="Total downloads"></a>
  <img src="https://img.shields.io/badge/built%20with-Rust-B7410E" alt="Rust">
  <img src="https://img.shields.io/badge/license-MIT-green" alt="MIT license">
</p>

## Latest Update — [TiyaTube v1.0.3](https://github.com/jcksprwx/TiyaTube/releases/tag/v1.0.3)

- **Windows x64**: [`TiyaTube-Setup.exe`](https://github.com/jcksprwx/TiyaTube/releases/download/v1.0.3/TiyaTube-Setup.exe) (per-user Inno Setup 6 installer, registers `tiyatube://`) · [`TiyaTube-Windows-x64.zip`](https://github.com/jcksprwx/TiyaTube/releases/download/v1.0.3/TiyaTube-Windows-x64.zip) (portable)
- **Windows ARM64**: [`TiyaTube-Setup-arm64.exe`](https://github.com/jcksprwx/TiyaTube/releases/download/v1.0.3/TiyaTube-Setup-arm64.exe) · [`TiyaTube-Windows-arm64.zip`](https://github.com/jcksprwx/TiyaTube/releases/download/v1.0.3/TiyaTube-Windows-arm64.zip) (portable)
- **macOS (Apple Silicon)**: [`TiyaTube-1.0.3-macos-arm64.dmg`](https://github.com/jcksprwx/TiyaTube/releases/download/v1.0.3/TiyaTube-1.0.3-macos-arm64.dmg) (`TiyaTube.app` with bundled `libmpv.2.dylib`)
- **Linux x86_64**: [`TiyaTube-1.0.3-x86_64.AppImage`](https://github.com/jcksprwx/TiyaTube/releases/download/v1.0.3/TiyaTube-1.0.3-x86_64.AppImage) · [`.deb`](https://github.com/jcksprwx/TiyaTube/releases/download/v1.0.3/tiyatube_1.0.3_amd64.deb) · [`.rpm`](https://github.com/jcksprwx/TiyaTube/releases/download/v1.0.3/tiyatube-1.0.3.x86_64.rpm) · [`.tar.gz`](https://github.com/jcksprwx/TiyaTube/releases/download/v1.0.3/TiyaTube-1.0.3-linux-x86_64.tar.gz)
- **Checksums & Release Notes**: [`SHA256SUMS.txt`](https://github.com/jcksprwx/TiyaTube/releases/download/v1.0.3/SHA256SUMS.txt) · [`RELEASE_NOTES.md`](RELEASE_NOTES.md) · **Website**: [tiyatube.pages.dev](https://tiyatube.pages.dev/)
- **Companion Project**: [TiyaMusic](https://github.com/jcksprwx/TiyaMusic) (also linked in *Settings → About*)

**What's new in v1.0.2 – v1.0.3:**
- **Updated Windows App & Shortcut Icons**: Regenerated all 7 accent `.png` and `.ico` variants (`assets/accent/`, including resource `101`) from the new TiyaTube logo so titlebars, taskbars, and Start Menu/Desktop shortcuts match.
- **Cross-Platform Auto-Builds & Updater**: Automated GitHub Actions releases for **Windows x64**, **Windows ARM64**, **macOS ARM64 (`.dmg`)**, and **Linux x86_64**, with architecture-aware Windows updater matching (`x64` vs `arm64`).
- **Playback & Network Reliability**: Retries bot-checked videos over the alternate IP family (`IPv4`/`IPv6`), keeps `302` CDN fallback with 10s idle read timeout, and fixes autoplay, SponsorBlock mute, and playback CPU/GPU load.
- **Watch History & UI Polish**: Echo-safe remote history sync, live client version watch-history pings, Linux RTL title fix (`gpui-pre-wgpu`), `ui_scale` `rem_size` sync, mini player EOF hiding, and multi-DPI window placement restoration.

## Why

I wanted YouTube on my desktop without keeping a browser tab open, and without the
ads, autoplaying junk and sponsor reads. The existing options were either Electron
apps or web frontends that break every other week.
TiyaTube is a single native app: the UI is drawn on the GPU with
[GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui), and video
goes through libmpv, so it starts fast and scrolls smoothly even with big feeds.

## What it does

**No ads, anywhere**
- No pre-roll, mid-roll or overlay ads: the app plays the video stream directly, so YouTube's ads are never loaded
- No promoted videos, banners or sponsored cards in Home, search or Shorts
- Sponsor reads inside videos are skipped too, with SponsorBlock (below)
- Nothing to install or keep updated: it isn't an ad blocker that YouTube can break, ads simply aren't part of how the app plays video

**Watching**
- Home, Shorts, Subscriptions, Explore categories, channels (including their courses and shows), and playlists
- Search with filters, suggestions, recent searches and more results as you scroll
- A personal Home without an account: "For you" recommends videos related to what you've watched and searched in the app, mixed with new uploads from your subscriptions. Signed in, Home is your own YouTube Home feed
- A *Recently uploaded* chip on Home, like youtube.com's: videos from your Home feed and subscriptions uploaded in the last two weeks, newest first
- Hover a video title in a grid or list to read the full title
- Ctrl+click a link or middle-click a video to open it in a background tab. A video's menu also has *Open in new tab*. Switch with Ctrl+Tab, Ctrl+1…9 or a click. Ctrl+T opens a new tab. Ctrl+W or a middle click on the tab closes it.
- Videos made for kids (YouTube Kids) play and download like any other video
- Old video annotations are back: notes, speech bubbles and clickable links from YouTube's annotation archive, drawn over the video where they used to be (turn them off in *Settings → Player* or from the player's gear menu)
- Arabic, Hebrew and other right-to-left text is shown in the right order
- Shorts follow your account's recommendations when you're signed in, or start from the Shorts you watched last
- Download the current Short from the vertical player's download button
- libmpv player with hardware decoding, codec preference (AV1, VP9 or H.264), 360p up to 4K, enhanced bitrate, speed control (remembered per channel if you want), captions you can style (font, colour, opacity, background and edge, with a live preview), chapters and seek-bar preview thumbnails
- A chapters panel beside the player, like youtube.com: click the chapter name in the player bar (or *View all* under the description) to list every chapter with its thumbnail, follow the one playing, and jump to any of them
- Timestamps in descriptions and comments seek the video and bring the player back into view
- Resumes where you left off, remembers your last quality, autoplays the next video or loops, and plays whole playlists as a queue
- Turn on *Original video titles* in Settings to show the creator's title when opening a video.
- Hover over the video to step through available resolutions or adjust playback speed in 0.5× increments. Click the speed to reset it to 1×.
- The picture-in-picture button opens the draggable in-app miniplayer or a floating window above other apps. Choose the mode in *Settings → Player*. Theater mode and fullscreen are also available, and the app remembers your theater setting.
- Keeps playing when minimized, or pauses and resumes when you come back. On Windows, active video playback keeps the display awake.
- Windows media controls can pause playback, resume it and move through the video queue.
- Music: signed in, *Explore → Music* shows YouTube's music picks for your account, and each song plays on as its mix. Music mode, offered when a mix starts or from the player's note button, works like YouTube Music: a player bar along the bottom of every page and a *Now playing* view with the cover art or the video beside what plays next.
- On Windows, *Settings → General → Minimize to tray* keeps TiyaTube in the notification area when you minimize or close the window. Use the tray icon to reopen or quit the app.
- Start *Cast over LAN* in Settings and open the temporary link on a phone on the same trusted network. If the desktop has more than one local address, choose the one on your phone's network. Paste a YouTube video link to play it on the desktop.
- Turn on *Independent tab playback* and restart TiyaTube to play up to three tabs at once. Each tab keeps its own queue. Background tabs play audio, and a tab with a floating picture-in-picture window keeps showing video there.
- Live streams with live chat (Top chat or every message), and chatting when signed in
- Shorts in a vertical player that moves to the next one by itself, or open them in the regular player. Shorts comments open their replies as threads too
- Hold Space or press and hold the main video to play at 2x
- Press `+` / `-` or `>` / `<` to move to the next or previous 0.25x playback speed step
- Hover previews: rest the pointer on a thumbnail and it plays inside it, muted, with a seek bar to skip around
- Most replayed graph with "jump ahead", ambient glow around the player (on or off from the player's gear menu), force original audio instead of auto-dubbing
- Aspect ratio controls for ultrawide screens, like the Ultrawidify extension: *Auto* finds a film's black bars and crops them away so it fills a 21:9 or 32:9 monitor, or pick 21:9, 18:9 or 32:9, *Zoom to fill* or *Stretch*. Choose it from the player's gear menu or *Settings → Player*, or press *Z* to cycle
- A screenshot button in the player bar
- Step one frame at a time with `,` or `.` while paused, or with Previous frame and Next frame in the player's right-click menu
- Comments sorted by Top, Timed or Newest. *Timed* works like youtube.com: comments that mention a moment of the video appear as playback reaches it
- Comments show animated GIFs, stickers and channel emojis, and replies are drawn as threads, with answers to a reply nested under it. Long comments and channel descriptions are shortened with *Read more* / *Show more*
- Keyboard shortcuts for playback, seek, volume, captions, fullscreen, theater, picture-in-picture and the queue. Z changes the aspect ratio and Ctrl+←/→ changes chapters. Playback letter keys also work with the Russian layout.
- Arrow keys briefly show the volume or the number of seconds skipped over the video
- "Open in external player" with no setup: it uses VLC or mpv if one is installed, otherwise your default video player, and continues from where you were
- Right-click the video for loop, copy link (optionally at the current time), screenshot and **Stats for nerds**: resolution, codecs, dropped frames, hardware decoding, bitrate, buffer health and connection speed, updated live (also *Shift+I*)

**Saves data**
- Audio only mode fetches just the audio stream, so podcasts, music and talks use a fraction of the data
- Pick a lower default quality, and turn off hover previews or seek-bar thumbnails if you're on a metered connection

**Premium features, free**
- No ads, background play, picture-in-picture, downloads, jump ahead and enhanced bitrate all work without YouTube Premium and without signing in

**Less noise**
- SponsorBlock with per-category behaviour: skip automatically, ask, only mark it on the seek bar, or ignore
- Use your own SponsorBlock private ID and see your contribution stats (segments, skips by others, time saved)
- DeArrow titles and thumbnails, so you see what a video is actually about
- Return YouTube Dislike counts
- Hide Shorts, live streams, premieres, watched videos, comments, related videos, description, chapters, channel avatars, view counts and Explore
- Block channels or keywords from every feed

**Your data stays yours**
- Subscriptions can live locally. The feed is built by fetching each channel directly, no account needed
- Sign in with your Google account to get your own Home feed, subscriptions, playlists, likes and subscribe button. TiyaTube opens youtube.com/activate in your default browser with the sign-in code already filled in, so you only pick your account and allow access. TiyaTube imports your YouTube watch history and recent searches automatically after sign-in
- Sign in to YouTube to open Watch later, Liked videos and any account Favorites playlist from the sidebar. The local playlists are available in Library.
- Signed in, a video that asks to confirm you're not a bot, or an age-restricted one, plays through YouTube's TV client as your account. Other videos start through the faster default client, and your views still reach the account. The JavaScript puzzles in YouTube's stream URLs are solved with the scripts from [yt-dlp/ejs](https://github.com/yt-dlp/ejs) in a built-in QuickJS engine, or in [Deno](https://deno.com) or [Node.js](https://nodejs.org) when one is installed, which is a few times faster
- Videos you watch in TiyaTube and the positions you stop at go back to your YouTube account through the same sign-in, so other devices resume where you left off. If you prefer, connect a browser session instead under *Settings → General → YouTube watch history*: sign in with a fresh browser profile (Chrome, Edge, Brave or Chromium) that is deleted afterwards, or load a `cookies.txt` file
- Your YouTube watch history refreshes in the background and when you return to TiyaTube
- History, watch later, favourites and playlists are stored in a local SQLite database, and you can pause or clear history at any time
- Import from YouTube Takeout, NewPipe, FreeTube or OPML. Export to NewPipe JSON, YouTube CSV, OPML or a full backup

**Downloads**
- Download video or audio in any quality through yt-dlp, with SponsorBlock chapters, from a download manager with progress
- Save a transcript as plain text (.txt) or timestamped subtitles (.srt) from the Download menu. A single caption track downloads immediately. If several tracks are available, choose the language; automatically generated tracks are labeled in the picker.
- Without yt-dlp it falls back to the built-in downloader (360p/720p or audio)
- yt-dlp and FFmpeg can be fetched from inside the app, on Windows and Linux (*Settings → Downloads*), with a progress bar, so nothing has to be installed by hand

**Open from the browser**
- The [TiyaTube userscript](userscript/tiyatube.user.js) adds an *Open in TiyaTube* button to youtube.com (or press Alt+S). The video continues in the app from where you were. Install it with Tampermonkey or Violentmonkey; it can also send every video to the app by itself
- `tiyatube://open?url=<YouTube link>` links open the app, which is set up when you install it (or the first time the portable build runs)

**Network**
- A proxy setting (HTTP or SOCKS) that covers browsing, playback, thumbnails, downloads and sign-in
- On Linux, a choice of Wayland or X11, with an automatic switch to X11 if a Wayland window never shows up (ChromeOS)
- IPv4-only mode applies to new requests as soon as you change it. You can also choose a playback client (TV, visionOS, Android VR or yt-dlp).

**Looks the way you like**
- Dark, light or follow Windows
- Seven accent colours used across the app, and the app icon changes colour to match, on the taskbar and on your desktop shortcuts too
- Interface scaling, density, thumbnail corner style, grid columns, start page, language and region
- English, Azerbaijani, French, German, Japanese, Kazakh, Russian, Turkish, Ukrainian, Simplified Chinese and Traditional Chinese in *Settings → General → App language*. YouTube has a separate language setting.
- Smooth page, dialog and menu transitions, and mouse-wheel scrolling that glides instead of jumping
- Scrollbars you can drag (shown on hover, or always), and pages scroll from the keyboard too: Page Up/Down, Home/End, the arrow keys and Space

**TiyaTube Additions (v1.0.0)**
- **Native Local Media Library**: Import individual files or recursively scan folders (MP4, MKV, MOV, AVI, WebM, MP3, FLAC, WAV, AAC, M4A) into SQLite with cached thumbnails, sidecar subtitles, playlists, favourites, resume playback, search/sort, grid/list views, and missing-file detection.
- **Advanced Keyboard Shortcut Manager**: Customize 50 actions across General, Player, Local Library, and Multi-Window under *Settings → Keyboard Shortcuts* with Default/Media/Custom profiles, conflict detection, and JSON import/export.
- **Multiple Independent Native Player Windows**: Open concurrent GPUI player windows (default max 3, configurable 1–6), each with an isolated `libmpv` instance, queue, position, speed, volume, subtitles, audio track, always-on-top pin, and fullscreen.
- **Theme Studio & Enhanced Sidebar**: 4 theme modes (Dark, Light, Windows system, Custom), 6 presets (TiyaTube Red, Midnight, Violet, Ocean, Light, Windows Native), 9 customizable color tokens, layout density, sidebar width, card/thumbnail radii, JSON import/export, and 12-item sidebar navigation.

**Keeps itself up to date**
- Automatically checks GitHub Releases (`https://api.github.com/repos/jcksprwx/TiyaTube/releases/latest`, with pre-release fallback) at startup or via *Settings → About*, verifies SHA-256 checksums, and supports one-click updates on Windows (plus `yt-dlp` updates).

## Install

Get the latest build (`v1.0.3`) from the [Releases page](https://github.com/jcksprwx/TiyaTube/releases) or [tiyatube.pages.dev](https://tiyatube.pages.dev/):

**Windows 10/11 (x64 & ARM64)**: run [`TiyaTube-Setup.exe`](https://github.com/jcksprwx/TiyaTube/releases/download/v1.0.3/TiyaTube-Setup.exe) (x64) or [`TiyaTube-Setup-arm64.exe`](https://github.com/jcksprwx/TiyaTube/releases/download/v1.0.3/TiyaTube-Setup-arm64.exe) (ARM64). It installs for
your user only, so no administrator prompt, and the app updates itself when a new
release comes out (*Settings → About*).
To run it without installing, choose *Extract All* on
[`TiyaTube-Windows-x64.zip`](https://github.com/jcksprwx/TiyaTube/releases/download/v1.0.3/TiyaTube-Windows-x64.zip) (or [`TiyaTube-Windows-arm64.zip`](https://github.com/jcksprwx/TiyaTube/releases/download/v1.0.3/TiyaTube-Windows-arm64.zip)), then open `tiyatube.exe` in the extracted
folder with `libmpv-2.dll` beside it. It doesn't need the Visual C++ runtime.
After you extract a build with portable update support, use *Settings → About*
for future updates. TiyaTube replaces the app files in that folder and
restarts with the same settings and history.
Older PCs whose graphics driver has no Vulkan support (for example Intel HD 4000)
work too: the app carries its own Vulkan loader for libmpv and uses it only when
Windows doesn't have one.

**macOS (Apple Silicon)**: open [`TiyaTube-1.0.3-macos-arm64.dmg`](https://github.com/jcksprwx/TiyaTube/releases/download/v1.0.3/TiyaTube-1.0.3-macos-arm64.dmg) and drag `TiyaTube.app` to Applications. `libmpv.2.dylib` and its dependencies are bundled inside `TiyaTube.app/Contents/Frameworks`.

**Debian, Ubuntu, Mint**: install the `.deb`. This also installs libmpv:

```sh
sudo apt install ./tiyatube_1.0.3_amd64.deb
```

**Fedora, openSUSE**: install the `.rpm`:

```sh
sudo dnf install ./tiyatube-1.0.3.x86_64.rpm
```

**Any Linux (x86_64), nothing to install**: download the AppImage, make it executable
and run it. libmpv is inside, so video plays without installing anything else:

```sh
chmod +x TiyaTube-1.0.3-x86_64.AppImage
./TiyaTube-1.0.3-x86_64.AppImage
```

**Other Linux (x86_64), installed for your user**: unpack `TiyaTube-<version>-linux-x86_64.tar.gz` and run
`./install.sh`. It puts the app in `~/.local/bin` and adds a menu entry.
Video plays through libmpv, so install it if you don't have it:

```sh
sudo apt install libmpv2      # Debian 12+, Ubuntu 24.04+ (Ubuntu 22.04: libmpv1)
sudo dnf install mpv-libs     # Fedora
sudo pacman -S mpv            # Arch
```

Downloads above 360p need yt-dlp and FFmpeg. The app offers to fetch both the first
time you need them, on Windows and Linux, or get them any time from *Settings → Downloads*.
You can also install them with your package manager instead.

### Verifying a download

Each release provides SHA-256 checksums in [`SHA256SUMS.txt`](https://github.com/jcksprwx/TiyaTube/releases/download/v1.0.3/SHA256SUMS.txt) alongside GitHub asset SHA-256 digests. On Windows:

```powershell
Get-FileHash TiyaTube-Setup.exe -Algorithm SHA256
```

Builds created via GitHub Actions [Release workflow](.github/workflows/release.yml) also include signed build provenance attestations verifiable with the [GitHub CLI](https://cli.github.com):

```sh
gh attestation verify TiyaTube-Setup.exe --repo jcksprwx/TiyaTube
```

The in-app updater also checks the installer's SHA-256 automatically before running it.

## Building

You need:

- **Rust 1.85 or newer** (the crate uses the 2024 edition). Get it from [rustup.rs](https://rustup.rs).
- **libmpv** — download a `mpv-dev-x86_64` archive from
  [shinchiro's mpv builds](https://github.com/shinchiro/mpv-winbuild-cmake/releases)
  and put `libmpv-2.dll` in `third_party/mpv/`. It isn't in the repo because it's over 100 MB.
- **yt-dlp** (optional, recommended) — on your `PATH`, or point to it in
  *Settings → Backend & network*. It's used for downloads and as a fallback when
  the built-in extractor can't get a stream.

Then:

```powershell
git clone https://github.com/jcksprwx/TiyaTube.git
cd TiyaTube
cargo build --release
```

The executable ends up at `target\release\tiyatube.exe`. To run it somewhere
else, copy `libmpv-2.dll` next to it.

To build the installer, install [Inno Setup 6](https://jrsoftware.org/isinfo.php) and run:

```powershell
ISCC.exe /DAppVersion=1.0.3 installer\tiyatube.iss
```

It lands in `dist\`. On Linux, install the packages listed in
[`.github/workflows/linux.yml`](.github/workflows/linux.yml) and run `cargo build --release`. On macOS, see [`.github/workflows/macos.yml`](.github/workflows/macos.yml).

## Where things are stored

History and subscriptions go in `%APPDATA%\TiyaTube\tiyatube.db` on
Windows and `~/.local/share/TiyaTube/tiyatube.db` on Linux. Settings (content
filters, SponsorBlock choices and everything else) are kept in `settings.json` in the
same folder, so they survive updates and signing out. If the database is ever
damaged, it is rebuilt from what can still be read at the next start, and the
damaged file is kept beside it. Set `TIYATUBE_DATA_DIR` to keep everything
somewhere else (for example a portable copy).
If you used Stream Tube (`%APPDATA%\StreamTube`) or Ferrotube before, your data
is safely copied to TiyaTube on first launch without deleting the original files.

## Project layout

```
src/
  api/       Innertube client, stream extraction, sign-in, SponsorBlock/DeArrow/RYD
  player/    libmpv binding, playback controller, player UI, local stream proxy
  ui/        app shell, pages (home, watch, shorts, settings, ...), cards, PiP window
  feed.rs    local subscription feed
  import.rs  Takeout / NewPipe / FreeTube / OPML import
  store.rs   SQLite storage
```

## Known issues

- YouTube sometimes answers with "Sign in to confirm you're not a bot". Signing in
  inside the app avoids it; otherwise updating yt-dlp usually fixes it.
- Windows is the main platform. The Linux build is new and less tested; macOS isn't built yet.

## Contributing

Pull requests are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md) for how to build,
what makes a PR easy to merge, and what won't be accepted.

## Credits

TiyaTube is developed and maintained by **Rituraj** ([jcksprwx/TiyaTube](https://github.com/jcksprwx/TiyaTube)), built upon Stream Tube Desktop by [Avaneesh Inamdar](https://github.com/Avaneesh-Inamdar) and leaning on a lot of other people's work:
[mpv](https://mpv.io), [yt-dlp](https://github.com/yt-dlp/yt-dlp),
[SponsorBlock](https://sponsor.ajay.app), [DeArrow](https://dearrow.ajay.app),
[Return YouTube Dislike](https://returnyoutubedislike.com),
[GPUI](https://www.gpui.rs), [FFmpeg](https://ffmpeg.org) and the annotation archive saved by
[Archive Team](https://wiki.archiveteam.org/index.php/YouTube/Annotations).

Thanks also to everyone who has sent fixes and features; each release's notes name
who did what, and the full list is on the [contributors page](https://github.com/jcksprwx/TiyaTube/graphs/contributors).

It's an independent project and isn't affiliated with or endorsed by YouTube or Google.

## License

[MIT](LICENSE)
