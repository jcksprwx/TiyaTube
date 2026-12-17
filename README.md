<p align="center">
  <img src="assets/logo.png" alt="TiyaTube logo" width="96" height="96">
</p>

<h1 align="center">TiyaTube</h1>

<p align="center">
  <strong>A fast, native YouTube &amp; local media desktop client for Windows, macOS &amp; Linux.</strong><br>
  Built in <strong>Rust + GPUI + libmpv</strong> by <strong>Rituraj</strong> — zero ads, zero Electron, SponsorBlock, DeArrow, Return YouTube Dislike, Local Media Library, Multi-Window Playback &amp; Theme Studio.
</p>

<p align="center">
  <a href="https://tiyatube.itsmadhav.in/">Website</a> ·
  <a href="https://github.com/jcksprwx/TiyaTube/releases/tag/v1.0.5">Latest Release (v1.0.5)</a> ·
  <a href="https://github.com/jcksprwx/TiyaTube/releases">All Releases</a> ·
  <a href="RELEASE_NOTES.md">Release Notes</a> ·
  <a href="https://github.com/jcksprwx/TiyaMusic">TiyaMusic</a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-0078D6?style=flat-square" alt="Windows, macOS, Linux">
  <a href="https://github.com/jcksprwx/TiyaTube/releases/tag/v1.0.5"><img src="https://img.shields.io/github/v/release/jcksprwx/TiyaTube?include_prereleases&sort=semver&label=release&style=flat-square&color=7a3cf5" alt="Latest release"></a>
  <a href="https://github.com/jcksprwx/TiyaTube/releases"><img src="https://img.shields.io/github/downloads/jcksprwx/TiyaTube/total?label=downloads&style=flat-square&color=FF0033&cacheSeconds=3600" alt="Total downloads"></a>
  <img src="https://img.shields.io/badge/built%20with-Rust%20%2B%20GPUI-B7410E?style=flat-square" alt="Rust + GPUI">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-10b981?style=flat-square" alt="MIT license"></a>
</p>

---

## Download — [TiyaTube v1.0.5](https://github.com/jcksprwx/TiyaTube/releases/tag/v1.0.5)

| Platform | Architecture | Downloads |
| :--- | :--- | :--- |
| **Windows 10/11** | x64 | [`TiyaTube-Setup.exe`](https://github.com/jcksprwx/TiyaTube/releases/download/v1.0.5/TiyaTube-Setup.exe) (Installer) · [`TiyaTube-Windows-x64.zip`](https://github.com/jcksprwx/TiyaTube/releases/download/v1.0.5/TiyaTube-Windows-x64.zip) (Portable) |
| **Windows 11** | ARM64 | [`TiyaTube-Setup-arm64.exe`](https://github.com/jcksprwx/TiyaTube/releases/download/v1.0.5/TiyaTube-Setup-arm64.exe) (Installer) · [`TiyaTube-Windows-arm64.zip`](https://github.com/jcksprwx/TiyaTube/releases/download/v1.0.5/TiyaTube-Windows-arm64.zip) (Portable) |
| **macOS** | Apple Silicon (`arm64`) | [`TiyaTube-1.0.5-macos-arm64.dmg`](https://github.com/jcksprwx/TiyaTube/releases/download/v1.0.5/TiyaTube-1.0.5-macos-arm64.dmg) (`TiyaTube.app` + bundled `libmpv.2.dylib`) |
| **Linux** | x86_64 | [`AppImage`](https://github.com/jcksprwx/TiyaTube/releases/download/v1.0.5/TiyaTube-1.0.5-x86_64.AppImage) · [`.deb`](https://github.com/jcksprwx/TiyaTube/releases/download/v1.0.5/tiyatube_1.0.5_amd64.deb) · [`.rpm`](https://github.com/jcksprwx/TiyaTube/releases/download/v1.0.5/tiyatube-1.0.5.x86_64.rpm) · [`.tar.gz`](https://github.com/jcksprwx/TiyaTube/releases/download/v1.0.5/TiyaTube-1.0.5-linux-x86_64.tar.gz) |
| **Linux** | ARM64 (`aarch64`) | [`AppImage`](https://github.com/jcksprwx/TiyaTube/releases/download/v1.0.5/TiyaTube-1.0.5-aarch64.AppImage) · [`.deb`](https://github.com/jcksprwx/TiyaTube/releases/download/v1.0.5/tiyatube_1.0.5_arm64.deb) · [`.rpm`](https://github.com/jcksprwx/TiyaTube/releases/download/v1.0.5/tiyatube-1.0.5.aarch64.rpm) · [`.tar.gz`](https://github.com/jcksprwx/TiyaTube/releases/download/v1.0.5/TiyaTube-1.0.5-linux-aarch64.tar.gz) |

> **Checksums & Channels:** [`SHA256SUMS.txt`](https://github.com/jcksprwx/TiyaTube/releases/download/v1.0.5/SHA256SUMS.txt) · Choose **Stable** or **Beta** updates anytime in **Settings → About** · Website: [tiyatube.itsmadhav.in](https://tiyatube.itsmadhav.in/) · Companion audio app: [TiyaMusic](https://github.com/jcksprwx/TiyaMusic)

---

## What's New in v1.0.5

- **Player & Captions**: Software-render **Video Rotation** (`0°`/`90°`/`180°`/`270°`) in `libmpv`, smooth **Playback Speed** slider, **A-B Repeat** (`Shift+A`/`Shift+B`/`Shift+X`), **8K / 60fps** quality options, **Fill window** & full-resolution rendering, **styled YouTube captions (`subrandr`)** with size & alignment controls, mouse-wheel volume, and keep-display-awake across Windows, macOS & Linux.
- **PiP & Mini Player**: Optional **Auto-PiP on minimize**, remembered PiP window size & position, **Expand** button (returns to the playing tab), and built-in volume controls.
- **UI & Feeds**: Edge-to-edge **watch progress bars** on thumbnails, **Interface Scale (50%–150%)** (`Ctrl` + `+`/`-`/`0`), quick hide (`×`) & **Not interested** with Undo, folded comments on narrow windows, scrollable live chat beside the player, smooth scrolling & middle-click autoscroll.
- **Downloads & Accounts**: **Estimated file sizes** beside each download quality, grouped **MP4 (720p / 480p / 360p)** options, live Download button progress, in-app **yt-dlp Update** button in **Settings → About**, and **multi-account switching**.
- **Languages & Branding**: Added **Polish (`pl`)** and **Portuguese (`pt`)** (15 languages total), **Incognito Mode**, **Stable/Beta** update channels, and `\TiyaApps\` Windows installer & Start Menu layout.

---

## Why TiyaTube?

Keeping a browser tab open for YouTube means ads, sluggish feeds, sponsored segments, and heavy RAM usage. Electron wrappers inherit the same browser overhead.

TiyaTube is a **single native GPU-accelerated application**: the interface renders on the GPU with [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui) and video decodes through `libmpv`, so startup is instant, scrolling stays smooth across huge feeds, and memory stays lean.

---

## Features

### Zero Ads & Noise Control
- **No Ads Anywhere**: Streams play directly without pre-roll, mid-roll, overlay, or feed banner ads.
- **SponsorBlock**: Per-category actions (auto-skip, ask, seek-bar markers, or ignore) plus optional private ID & contribution stats.
- **DeArrow & Return YouTube Dislike**: Community titles/thumbnails (with ranking & fallback) and restored dislike counts.
- **Feed Hygiene**: Hide Shorts, live streams, premieres, members-only videos, watched videos, comments, related videos, or the Home feed; block channels or keywords everywhere.

### Player & Media Experience
- **libmpv Engine**: Hardware decoding, codec preference (AV1, VP9, H.264), up to **8K / 60fps**, enhanced bitrate, volume normalization, and **Stats for nerds** (`Shift+I`).
- **Ultrawide & Rotation**: Auto black-bar cropping (`21:9`, `18:9`, `32:9`, Zoom to fill, Stretch; press `Z`), plus `0°`–`270°` video rotation.
- **A-B Repeat, Speed & Frame Stepping**: Loop sections (`Shift+A`/`Shift+B`/`Shift+X`), hold `Space` for `2x`, step frames with `,` / `.`, and save screenshots directly from the player bar.
- **Styled Captions & Annotations**: `subrandr` styled YouTube captions, custom caption styling with live preview, and classic YouTube annotations restored from Archive Team.
- **Chapters, Heatmap & Comments**: Side chapters panel, Most Replayed graph with Jump Ahead, ambient glow, and Top / Timed / Newest comments with animated GIFs & threaded replies.
- **Music Mode & Cast over LAN**: Bottom Music player bar & *Now playing* view for mixes, plus temporary LAN URL to send YouTube links from your phone.

### Privacy, Accounts & Sync
- **Works Without an Account**: Local subscriptions, local SQLite watch history, playlists, Watch Later, Favorites, and personalized local *For you* Home feed.
- **Incognito Mode**: Browse and watch privately without touching history or signing out.
- **Multi-Account Google Sign-In**: OAuth sign-in via `youtube.com/activate`, optional browser session / `cookies.txt` sync for watch history, and built-in QuickJS/Deno/Node.js solver for YouTube JS challenges.
- **Import & Export**: Import from YouTube Takeout, NewPipe, FreeTube, or OPML; export to NewPipe JSON, YouTube CSV, OPML, or full backup.

### Downloads, Local Library & Customization
- **Smart Downloader**: `yt-dlp` integration with SponsorBlock chapters, estimated file sizes per quality, MP4 presets, `.txt` transcripts, `.srt` subtitles, and built-in `yt-dlp` / `FFmpeg` in-app installer & updater.
- **Native Local Media Library**: Scan folders (`MP4`, `MKV`, `MOV`, `AVI`, `WebM`, `MP3`, `FLAC`, `WAV`, `AAC`, `M4A`) into SQLite with cached thumbnails, sidecar subtitles, playlists, and resume playback.
- **Multi-Window & Tabs**: Open background tabs (`Ctrl+Click` / middle-click), play up to 3 independent tabs simultaneously, or open multiple independent GPUI player windows (1–6).
- **Theme Studio & Shortcuts**: 4 theme modes (Dark, Light, System, Custom), 6 presets, 7 accent colors (matched to taskbar/shortcut icons), **Interface Scale (50%–150%)**, 15 UI languages, and **50 customizable keyboard shortcuts** with conflict detection.
- **Browser Integration**: [`userscript/tiyatube.user.js`](userscript/tiyatube.user.js) adds an *Open in TiyaTube* button (`Alt+S`) on `youtube.com` via `tiyatube://`.

---

## Installation

### Windows 10 / 11 (x64 & ARM64)
- **Installer (Recommended)**: Run `TiyaTube-Setup.exe` (or `TiyaTube-Setup-arm64.exe`). Installs per-user into `%LOCALAPPDATA%\Programs\TiyaApps\TiyaTube` with Start Menu shortcuts under `TiyaApps\TiyaTube` and registers `tiyatube://` — no admin prompt required.
- **Portable**: Extract `TiyaTube-Windows-x64.zip` (or `arm64.zip`) and launch `tiyatube.exe` (`libmpv-2.dll` is bundled; no VC++ Redistributable needed). Supports in-place portable updates via **Settings → About**.

### macOS (Apple Silicon)
- Open `TiyaTube-1.0.5-macos-arm64.dmg` and drag `TiyaTube.app` to **Applications** (`libmpv.2.dylib` is bundled inside `Contents/Frameworks`).

### Linux (x86_64 & ARM64)
- **Debian / Ubuntu / Mint**:
  ```sh
  sudo apt install ./tiyatube_1.0.5_amd64.deb   # or arm64.deb
  ```
- **Fedora / openSUSE**:
  ```sh
  sudo dnf install ./tiyatube-1.0.5.x86_64.rpm  # or aarch64.rpm
  ```
- **AppImage (no install)**:
  ```sh
  chmod +x TiyaTube-1.0.5-x86_64.AppImage
  ./TiyaTube-1.0.5-x86_64.AppImage
  ```
- **Tarball (`.tar.gz`)**: Extract and run `./install.sh` (installs to `~/.local/bin` + desktop entry). Requires `libmpv`:
  ```sh
  sudo apt install libmpv2   # Debian 12+ / Ubuntu 24.04+ (libmpv1 on 22.04)
  sudo dnf install mpv-libs  # Fedora
  sudo pacman -S mpv         # Arch
  ```

### Verifying Downloads
```powershell
# Windows SHA-256 check (compare with SHA256SUMS.txt)
Get-FileHash TiyaTube-Setup.exe -Algorithm SHA256
```
```sh
# GitHub build provenance attestation
gh attestation verify TiyaTube-Setup.exe --repo jcksprwx/TiyaTube
```

---

## Building from Source

**Prerequisites:**
- **Rust 1.85+** (2024 edition) via [rustup.rs](https://rustup.rs)
- **libmpv**: On Windows, grab `mpv-dev-x86_64` from [shinchiro/mpv-winbuild-cmake](https://github.com/shinchiro/mpv-winbuild-cmake/releases) and place `libmpv-2.dll` in `third_party/mpv/`. On Linux/macOS, see [`.github/workflows/linux.yml`](.github/workflows/linux.yml) and [`.github/workflows/macos.yml`](.github/workflows/macos.yml).

```powershell
git clone https://github.com/jcksprwx/TiyaTube.git
cd TiyaTube
cargo build --release
```

To build the Windows installer with [Inno Setup 6](https://jrsoftware.org/isinfo.php):
```powershell
ISCC.exe /DAppVersion=1.0.5 installer\tiyatube.iss
```

---

## Data Storage & Project Layout

- **Data directory**: `%APPDATA%\TiyaTube\` (Windows) · `~/.local/share/TiyaTube/` (Linux) · `~/Library/Application Support/TiyaTube/` (macOS). Override with `TIYATUBE_DATA_DIR`, or create `tiyatube.portable` beside the executable for portable mode.
- **Uninstalling**: Removes binaries, shortcuts, and `tiyatube://`, while preserving your `tiyatube.db`, `settings.json`, playlists, and custom themes.

```text
src/
  api/        Innertube client, stream extraction, sign-in, SponsorBlock / DeArrow / RYD
  player/     libmpv binding, playback controller, player UI, captions, local stream proxy
  ui/         GPUI app shell, pages (home, watch, shorts, library, settings...), cards, PiP
  downloads/  yt-dlp & built-in downloader, transcript/subtitle export
  feed.rs     Local subscription feed
  import.rs   Takeout / NewPipe / FreeTube / OPML import & export
  store.rs    SQLite storage
```

---

## Contributing, Credits & License

- **Contributing**: Pull requests are welcome — see [CONTRIBUTING.md](CONTRIBUTING.md).
- **Credits**: Developed and maintained by **Rituraj** ([jcksprwx/TiyaTube](https://github.com/jcksprwx/TiyaTube)), built upon Stream Tube Desktop by [Avaneesh Inamdar](https://github.com/Avaneesh-Inamdar), and powered by [mpv](https://mpv.io), [yt-dlp](https://github.com/yt-dlp/yt-dlp), [GPUI](https://www.gpui.rs), [FFmpeg](https://ffmpeg.org), [SponsorBlock](https://sponsor.ajay.app), [DeArrow](https://dearrow.ajay.app), [Return YouTube Dislike](https://returnyoutubedislike.com), and [Archive Team](https://wiki.archiveteam.org/index.php/YouTube/Annotations).
- Independent project, not affiliated with or endorsed by YouTube or Google.
- **License**: [MIT](LICENSE)
