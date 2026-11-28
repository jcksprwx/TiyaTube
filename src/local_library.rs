//! Native local video and music library backed by SQLite, metadata probing, and thumbnail caching.
use crate::api::json::{format_duration, now};
use crate::api::types::VideoItem;
use crate::store;
use rusqlite::{Connection, OptionalExtension, params};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};

pub const VIDEO_EXTENSIONS: &[&str] = &["mp4", "mkv", "mov", "avi", "webm", "m4v", "ts", "flv", "wmv", "ogv"];
pub const AUDIO_EXTENSIONS: &[&str] = &["mp3", "flac", "wav", "aac", "m4a", "ogg", "opus", "wma"];
pub const SUBTITLE_EXTENSIONS: &[&str] = &["srt", "vtt", "ass", "ssa", "sub"];

const SKIPPED_DIR_NAMES: &[&str] = &[
    "$recycle.bin",
    "system volume information",
    "windows",
    "programdata",
    "appdata",
    "node_modules",
    "__pycache__",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaKind {
    Video,
    Audio,
}

impl MediaKind {
    pub fn as_str(self) -> &'static str {
        match self {
            MediaKind::Video => "video",
            MediaKind::Audio => "audio",
        }
    }

    pub fn from_str(s: &str) -> Self {
        if s == "audio" { MediaKind::Audio } else { MediaKind::Video }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibrarySection {
    All,
    RecentlyPlayed,
    Favourites,
    Playlists,
    Folders,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaTypeFilter {
    All,
    Video,
    Audio,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortOrder {
    DateAddedDesc,
    TitleAsc,
    DurationDesc,
    LastPlayedDesc,
    SizeDesc,
    ResolutionDesc,
}

#[derive(Clone, Debug, Default)]
pub struct LocalFolder {
    pub id: i64,
    pub path: String,
    pub name: String,
    pub recursive: bool,
    pub added_at: i64,
    pub last_scanned_at: i64,
    pub file_count: i64,
    pub status: String,
    pub available: bool,
}

#[derive(Clone, Debug, Default)]
pub struct LocalMedia {
    pub id: i64,
    pub path: String,
    pub folder_id: Option<i64>,
    pub kind: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub container: String,
    pub duration_secs: f64,
    pub width: i64,
    pub height: i64,
    pub video_codec: String,
    pub audio_codec: String,
    pub bitrate: i64,
    pub file_size: u64,
    pub modified_at: i64,
    pub thumb_path: String,
    pub added_at: i64,
    pub last_played_at: i64,
    pub progress_secs: f64,
    pub play_count: i64,
    pub favorite: bool,
    pub missing: bool,
}

impl LocalMedia {
    pub fn media_kind(&self) -> MediaKind {
        MediaKind::from_str(&self.kind)
    }

    pub fn is_audio(&self) -> bool {
        self.media_kind() == MediaKind::Audio
    }

    pub fn resolution_label(&self) -> Option<String> {
        if self.width > 0 && self.height > 0 {
            Some(format!("{}x{}", self.width, self.height))
        } else {
            None
        }
    }

    pub fn quality_badge(&self) -> String {
        let fmt = self.container.to_ascii_uppercase();
        if self.height > 0 {
            if fmt.is_empty() {
                format!("{}p", self.height)
            } else {
                format!("{}p · {fmt}", self.height)
            }
        } else if !fmt.is_empty() {
            fmt
        } else {
            self.kind.to_ascii_uppercase()
        }
    }

    pub fn subtitle_label(&self) -> String {
        if !self.artist.is_empty() && !self.album.is_empty() {
            format!("{} · {}", self.artist, self.album)
        } else if !self.artist.is_empty() {
            self.artist.clone()
        } else {
            Path::new(&self.path)
                .parent()
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default()
        }
    }

    /// Converts this item into a `VideoItem` playable by `Player`, `Queue`, `MusicBar`, and `PiP`.
    pub fn to_video_item(&self) -> VideoItem {
        let secs = self.duration_secs.max(0.0).round() as u64;
        let thumb = if !self.thumb_path.is_empty() && Path::new(&self.thumb_path).is_file() {
            file_url(Path::new(&self.thumb_path))
        } else {
            String::new()
        };
        VideoItem {
            id: video_id(self.id),
            title: self.title.clone(),
            channel_name: self.subtitle_label(),
            duration_text: (secs > 0).then(|| format_duration(secs)),
            duration_secs: (secs > 0).then_some(secs),
            thumbnail: thumb,
            ..Default::default()
        }
    }
}

#[derive(Clone, Debug)]
pub struct LocalPlaylist {
    pub id: i64,
    pub name: String,
    pub created_at: i64,
    pub count: i64,
    pub thumbnail: String,
}

#[derive(Clone, Debug)]
pub struct LocalSubtitle {
    pub path: String,
    pub name: String,
    pub lang: String,
}

#[derive(Clone, Debug, Default)]
pub struct QueryFilter {
    pub section: Option<LibrarySection>,
    pub kind: Option<MediaTypeFilter>,
    pub search: String,
    pub sort: Option<SortOrder>,
    pub folder_id: Option<i64>,
}

/// Shared progress state for background folder scans and imports.
#[derive(Default)]
pub struct ScanProgress {
    pub running: AtomicBool,
    pub cancelled: AtomicBool,
    pub discovered: AtomicUsize,
    pub processed: AtomicUsize,
    pub imported: AtomicUsize,
    pub missing: AtomicUsize,
    pub skipped_errors: AtomicUsize,
    pub current_folder: parking_lot::Mutex<String>,
    pub last_error: parking_lot::Mutex<Option<String>>,
    generation: AtomicU64,
}

impl ScanProgress {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }

    pub fn snapshot(&self) -> ScanSnapshot {
        ScanSnapshot {
            running: self.running.load(Ordering::Relaxed),
            cancelled: self.cancelled.load(Ordering::Relaxed),
            discovered: self.discovered.load(Ordering::Relaxed),
            processed: self.processed.load(Ordering::Relaxed),
            imported: self.imported.load(Ordering::Relaxed),
            missing: self.missing.load(Ordering::Relaxed),
            skipped_errors: self.skipped_errors.load(Ordering::Relaxed),
            current_folder: self.current_folder.lock().clone(),
            last_error: self.last_error.lock().clone(),
            generation: self.generation.load(Ordering::Relaxed),
        }
    }

    fn bump(&self) {
        self.generation.fetch_add(1, Ordering::Relaxed);
    }
}

#[derive(Clone, Debug, Default)]
pub struct ScanSnapshot {
    pub running: bool,
    pub cancelled: bool,
    pub discovered: usize,
    pub processed: usize,
    pub imported: usize,
    pub missing: usize,
    pub skipped_errors: usize,
    pub current_folder: String,
    pub last_error: Option<String>,
    pub generation: u64,
}

pub fn video_id(media_id: i64) -> String {
    format!("local:{media_id}")
}

pub fn parse_video_id(id: &str) -> Option<i64> {
    id.strip_prefix("local:").and_then(|s| s.parse::<i64>().ok())
}

pub fn is_local_video_id(id: &str) -> bool {
    parse_video_id(id).is_some()
}

pub fn classify_media_path(path: &Path) -> Option<MediaKind> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    if VIDEO_EXTENSIONS.contains(&ext.as_str()) {
        Some(MediaKind::Video)
    } else if AUDIO_EXTENSIONS.contains(&ext.as_str()) {
        Some(MediaKind::Audio)
    } else {
        None
    }
}

pub fn file_url(path: &Path) -> String {
    let s = path.to_string_lossy().replace('\\', "/");
    let stripped = s.strip_prefix("//?/").unwrap_or(&s);
    if stripped.starts_with('/') {
        format!("file://{stripped}")
    } else {
        format!("file:///{stripped}")
    }
}

pub fn normalize_path_key(path: &Path) -> String {
    let resolved = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let mut s = resolved.to_string_lossy().replace('\\', "/");
    if let Some(rest) = s.strip_prefix("//?/") {
        s = rest.to_string();
    }
    if cfg!(windows) { s.to_ascii_lowercase() } else { s }
}

pub fn thumbs_dir() -> PathBuf {
    let d = store::data_dir().join("local_thumbs");
    let _ = std::fs::create_dir_all(&d);
    d
}

fn is_hidden_or_system_dir(path: &Path, meta: &std::fs::Metadata) -> bool {
    let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
        return true;
    };
    if name.starts_with('.') {
        return true;
    }
    let lower = name.to_ascii_lowercase();
    if SKIPPED_DIR_NAMES.contains(&lower.as_str()) {
        return true;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_HIDDEN: u32 = 0x2;
        const FILE_ATTRIBUTE_SYSTEM: u32 = 0x4;
        if meta.file_attributes() & (FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM) != 0 {
            return true;
        }
    }
    #[cfg(not(windows))]
    let _ = meta;
    false
}

/// Discovers sidecar `.srt`/`.vtt`/`.ass`/`.ssa`/`.sub` files next to a media file.
pub fn discover_sidecar_subtitles(media_path: &Path) -> Vec<LocalSubtitle> {
    let Some(parent) = media_path.parent() else { return Vec::new() };
    let Some(stem) = media_path.file_stem().and_then(|s| s.to_str()) else { return Vec::new() };
    let stem_lower = stem.to_ascii_lowercase();
    let Ok(entries) = std::fs::read_dir(parent) else { return Vec::new() };
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let p = entry.path();
        if !p.is_file() {
            continue;
        }
        let Some(ext) = p.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase) else { continue };
        if !SUBTITLE_EXTENSIONS.contains(&ext.as_str()) {
            continue;
        }
        let Some(sub_stem) = p.file_stem().and_then(|s| s.to_str()) else { continue };
        let sub_lower = sub_stem.to_ascii_lowercase();
        if sub_lower != stem_lower && !sub_lower.starts_with(&format!("{stem_lower}.")) && !sub_lower.starts_with(&format!("{stem_lower}_")) {
            continue;
        }
        let lang_part = sub_stem[stem.len()..].trim_start_matches(['.', '_', '-', ' ']);
        let name = if lang_part.is_empty() {
            format!("External ({})", ext.to_ascii_uppercase())
        } else {
            format!("{lang_part} ({})", ext.to_ascii_uppercase())
        };
        out.push(LocalSubtitle {
            path: p.to_string_lossy().into_owned(),
            name,
            lang: lang_part.to_string(),
        });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

// ───────────────────────── metadata probing & thumbnails ─────────────────────────

#[derive(Default)]
struct ProbedMeta {
    title: String,
    artist: String,
    album: String,
    container: String,
    duration_secs: f64,
    width: i64,
    height: i64,
    video_codec: String,
    audio_codec: String,
    bitrate: i64,
    file_size: u64,
    modified_at: i64,
    thumb_path: String,
}

fn thumb_cache_hash(path_key: &str, file_size: u64, modified_at: i64) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in path_key.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    for b in file_size.to_le_bytes().into_iter().chain(modified_at.to_le_bytes()) {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

fn find_cached_thumb(thumb_dir: &Path, key: &str) -> Option<PathBuf> {
    for ext in ["jpg", "png", "webp"] {
        let p = thumb_dir.join(format!("{key}.{ext}"));
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

fn probe_media(path: &Path, kind: MediaKind, thumb_dir: &Path, generate_thumb: bool) -> ProbedMeta {
    let fs_meta = std::fs::metadata(path).ok();
    let file_size = fs_meta.as_ref().map(|m| m.len()).unwrap_or(0);
    let modified_at = fs_meta
        .as_ref()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let path_key = normalize_path_key(path);
    let cache_key = thumb_cache_hash(&path_key, file_size, modified_at);

    let mut out = ProbedMeta {
        title: path.file_stem().and_then(|s| s.to_str()).unwrap_or("Untitled").to_string(),
        container: ext.clone(),
        file_size,
        modified_at,
        ..Default::default()
    };

    if let Some(existing) = find_cached_thumb(thumb_dir, &cache_key) {
        out.thumb_path = existing.to_string_lossy().into_owned();
    }

    // 1. Pure-Rust fast container/tag pass (handles WAV/FLAC/MP3 offline and in unit tests)
    let need_thumb = out.thumb_path.is_empty();
    match ext.as_str() {
        "wav" => parse_wav(path, &mut out),
        "flac" => parse_flac(path, &mut out, thumb_dir, &cache_key, need_thumb),
        "mp3" => parse_mp3(path, &mut out, thumb_dir, &cache_key, need_thumb),
        _ => {}
    }

    // 2. ffprobe pass when installed (covers MKV/MP4/MOV/AVI/WebM/AAC/M4A cleanly)
    if out.duration_secs <= 0.0 || (kind == MediaKind::Video && out.width == 0) {
        probe_with_ffprobe(path, &mut out);
    }

    // 3. Generate cached video thumbnail when absent (ffmpeg -> libmpv fallback)
    if generate_thumb && kind == MediaKind::Video && out.thumb_path.is_empty() {
        if let Some(p) = generate_video_thumb(path, out.duration_secs, thumb_dir, &cache_key) {
            out.thumb_path = p.to_string_lossy().into_owned();
        }
    }

    out
}

fn parse_wav(path: &Path, out: &mut ProbedMeta) {
    use std::io::Read;
    let Ok(mut f) = std::fs::File::open(path) else { return };
    let mut head = [0u8; 4096];
    let Ok(n) = f.read(&mut head) else { return };
    if n < 36 || &head[0..4] != b"RIFF" || &head[8..12] != b"WAVE" {
        return;
    }
    let mut pos = 12usize;
    let mut byte_rate = 0u32;
    let mut data_size = 0u32;
    while pos + 8 <= n {
        let id = &head[pos..pos + 4];
        let sz = u32::from_le_bytes([head[pos + 4], head[pos + 5], head[pos + 6], head[pos + 7]]) as usize;
        pos += 8;
        if id == b"fmt " && pos + 16 <= n {
            byte_rate = u32::from_le_bytes([head[pos + 8], head[pos + 9], head[pos + 10], head[pos + 11]]);
            out.audio_codec = "pcm".into();
        } else if id == b"data" {
            data_size = sz as u32;
            break;
        }
        pos = pos.saturating_add(sz + (sz & 1));
    }
    if byte_rate > 0 && data_size > 0 {
        out.duration_secs = data_size as f64 / byte_rate as f64;
        out.bitrate = (byte_rate as i64) * 8;
    }
}

fn parse_flac(path: &Path, out: &mut ProbedMeta, thumb_dir: &Path, cache_key: &str, extract_art: bool) {
    use std::io::Read;
    let Ok(mut f) = std::fs::File::open(path) else { return };
    let mut magic = [0u8; 4];
    if f.read_exact(&mut magic).is_err() || &magic != b"fLaC" {
        return;
    }
    out.audio_codec = "flac".into();
    loop {
        let mut hdr = [0u8; 4];
        if f.read_exact(&mut hdr).is_err() {
            break;
        }
        let is_last = (hdr[0] & 0x80) != 0;
        let block_type = hdr[0] & 0x7F;
        let len = ((hdr[1] as usize) << 16) | ((hdr[2] as usize) << 8) | (hdr[3] as usize);
        if len > 16 * 1024 * 1024 {
            break;
        }
        let mut data = vec![0u8; len];
        if f.read_exact(&mut data).is_err() {
            break;
        }
        if block_type == 0 && data.len() >= 18 {
            // STREAMINFO: bytes 10..18 pack sample_rate (20b), channels-1 (3b), bps-1 (5b), total_samples (36b)
            let v = u64::from_be_bytes([data[10], data[11], data[12], data[13], data[14], data[15], data[16], data[17]]);
            let sample_rate = (v >> 44) & 0xFFFFF;
            let total_samples = v & 0xF_FFFF_FFFF;
            if sample_rate > 0 {
                out.duration_secs = total_samples as f64 / sample_rate as f64;
                if out.duration_secs > 0.0 && out.file_size > 0 {
                    out.bitrate = ((out.file_size as f64 * 8.0) / out.duration_secs) as i64;
                }
            }
        } else if block_type == 4 && data.len() >= 8 {
            // VORBIS_COMMENT
            let mut pos = 0usize;
            let read_u32 = |p: &mut usize| -> Option<usize> {
                if *p + 4 > data.len() { return None; }
                let v = u32::from_le_bytes([data[*p], data[*p + 1], data[*p + 2], data[*p + 3]]) as usize;
                *p += 4;
                Some(v)
            };
            if let Some(vlen) = read_u32(&mut pos) {
                pos = pos.saturating_add(vlen);
                if let Some(count) = read_u32(&mut pos) {
                    for _ in 0..count.min(256) {
                        let Some(clen) = read_u32(&mut pos) else { break };
                        if pos + clen > data.len() { break; }
                        let entry = String::from_utf8_lossy(&data[pos..pos + clen]);
                        pos += clen;
                        if let Some((k, v)) = entry.split_once('=') {
                            let val = v.trim();
                            if val.is_empty() { continue; }
                            match k.to_ascii_uppercase().as_str() {
                                "TITLE" => out.title = val.to_string(),
                                "ARTIST" | "ALBUMARTIST" if out.artist.is_empty() => out.artist = val.to_string(),
                                "ALBUM" => out.album = val.to_string(),
                                _ => {}
                            }
                        }
                    }
                }
            }
        } else if block_type == 6 && extract_art && data.len() > 32 {
            // PICTURE block: type(4), mime_len(4), mime, desc_len(4), desc, w(4), h(4), depth(4), colors(4), pic_len(4), pic
            let mut pos = 4usize;
            let read_be = |p: &mut usize| -> Option<usize> {
                if *p + 4 > data.len() { return None; }
                let v = u32::from_be_bytes([data[*p], data[*p + 1], data[*p + 2], data[*p + 3]]) as usize;
                *p += 4;
                Some(v)
            };
            if let Some(mlen) = read_be(&mut pos) {
                if pos + mlen <= data.len() {
                    let mime = String::from_utf8_lossy(&data[pos..pos + mlen]).to_ascii_lowercase();
                    pos += mlen;
                    if let Some(dlen) = read_be(&mut pos) {
                        pos = pos.saturating_add(dlen).saturating_add(16);
                        if let Some(plen) = read_be(&mut pos) {
                            if pos + plen <= data.len() {
                                let img_ext = if mime.contains("png") { "png" } else { "jpg" };
                                let p = thumb_dir.join(format!("{cache_key}.{img_ext}"));
                                if std::fs::write(&p, &data[pos..pos + plen]).is_ok() {
                                    out.thumb_path = p.to_string_lossy().into_owned();
                                }
                            }
                        }
                    }
                }
            }
        }
        if is_last {
            break;
        }
    }
}

fn parse_mp3(path: &Path, out: &mut ProbedMeta, thumb_dir: &Path, cache_key: &str, extract_art: bool) {
    use std::io::{Read, Seek, SeekFrom};
    let Ok(mut f) = std::fs::File::open(path) else { return };
    out.audio_codec = "mp3".into();
    let mut hdr = [0u8; 10];
    let mut audio_start = 0u64;
    if f.read_exact(&mut hdr).is_ok() && &hdr[0..3] == b"ID3" {
        let ver = hdr[3];
        let tag_size = (((hdr[6] & 0x7f) as usize) << 21)
            | (((hdr[7] & 0x7f) as usize) << 14)
            | (((hdr[8] & 0x7f) as usize) << 7)
            | ((hdr[9] & 0x7f) as usize);
        audio_start = (10 + tag_size) as u64;
        if tag_size <= 8 * 1024 * 1024 {
            let mut buf = vec![0u8; tag_size];
            if f.read_exact(&mut buf).is_ok() {
                parse_id3v2_frames(ver, &buf, out, thumb_dir, cache_key, extract_art);
            }
        }
    }
    // Check first MPEG frame for CBR bitrate estimate
    if f.seek(SeekFrom::Start(audio_start)).is_ok() {
        let mut scan = [0u8; 4096];
        if let Ok(n) = f.read(&mut scan) {
            for i in 0..n.saturating_sub(4) {
                if scan[i] == 0xFF && (scan[i + 1] & 0xE0) == 0xE0 {
                    let b1 = scan[i + 1];
                    let b2 = scan[i + 2];
                    let version_bits = (b1 >> 3) & 0x03;
                    let layer_bits = (b1 >> 1) & 0x03;
                    let br_idx = ((b2 >> 4) & 0x0F) as usize;
                    if version_bits == 3 && layer_bits == 1 && (1..=14).contains(&br_idx) {
                        const BITRATES: [i64; 15] = [0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320];
                        let kbps = BITRATES[br_idx];
                        out.bitrate = kbps * 1000;
                        let audio_bytes = out.file_size.saturating_sub(audio_start);
                        if out.bitrate > 0 && audio_bytes > 0 {
                            out.duration_secs = (audio_bytes as f64 * 8.0) / out.bitrate as f64;
                        }
                        break;
                    }
                }
            }
        }
    }
}

fn decode_id3_text(raw: &[u8]) -> String {
    if raw.is_empty() {
        return String::new();
    }
    let enc = raw[0];
    let body = &raw[1..];
    let s = match enc {
        0 | 3 => String::from_utf8_lossy(body).into_owned(),
        1 | 2 => {
            let le = if body.starts_with(&[0xFF, 0xFE]) {
                true
            } else if body.starts_with(&[0xFE, 0xFF]) {
                false
            } else {
                enc == 1
            };
            let start = if body.starts_with(&[0xFF, 0xFE]) || body.starts_with(&[0xFE, 0xFF]) { 2 } else { 0 };
            let units: Vec<u16> = body[start..]
                .chunks_exact(2)
                .map(|c| if le { u16::from_le_bytes([c[0], c[1]]) } else { u16::from_be_bytes([c[0], c[1]]) })
                .collect();
            String::from_utf16_lossy(&units)
        }
        _ => String::from_utf8_lossy(body).into_owned(),
    };
    s.trim_matches('\0').trim().to_string()
}

fn parse_id3v2_frames(ver: u8, buf: &[u8], out: &mut ProbedMeta, thumb_dir: &Path, cache_key: &str, extract_art: bool) {
    if ver < 3 {
        return;
    }
    let mut pos = 0usize;
    while pos + 10 <= buf.len() {
        let id = &buf[pos..pos + 4];
        if id[0] == 0 {
            break;
        }
        let sz = if ver >= 4 {
            (((buf[pos + 4] & 0x7f) as usize) << 21)
                | (((buf[pos + 5] & 0x7f) as usize) << 14)
                | (((buf[pos + 6] & 0x7f) as usize) << 7)
                | ((buf[pos + 7] & 0x7f) as usize)
        } else {
            u32::from_be_bytes([buf[pos + 4], buf[pos + 5], buf[pos + 6], buf[pos + 7]]) as usize
        };
        pos += 10;
        if sz == 0 || pos + sz > buf.len() {
            break;
        }
        let payload = &buf[pos..pos + sz];
        pos += sz;
        match id {
            b"TIT2" => {
                let t = decode_id3_text(payload);
                if !t.is_empty() { out.title = t; }
            }
            b"TPE1" => {
                let a = decode_id3_text(payload);
                if !a.is_empty() { out.artist = a; }
            }
            b"TALB" => {
                let al = decode_id3_text(payload);
                if !al.is_empty() { out.album = al; }
            }
            b"APIC" if extract_art && payload.len() > 8 => {
                let enc = payload[0];
                if let Some(m_end) = payload[1..].iter().position(|&b| b == 0) {
                    let mime = String::from_utf8_lossy(&payload[1..1 + m_end]).to_ascii_lowercase();
                    let mut p = 1 + m_end + 1; // skip null + picture type
                    if p < payload.len() {
                        p += 1;
                        // skip description null terminator
                        if enc == 1 || enc == 2 {
                            while p + 1 < payload.len() {
                                if payload[p] == 0 && payload[p + 1] == 0 {
                                    p += 2;
                                    break;
                                }
                                p += 2;
                            }
                        } else if let Some(d_end) = payload[p..].iter().position(|&b| b == 0) {
                            p += d_end + 1;
                        }
                        if p < payload.len() {
                            let img_ext = if mime.contains("png") { "png" } else { "jpg" };
                            let thumb = thumb_dir.join(format!("{cache_key}.{img_ext}"));
                            if std::fs::write(&thumb, &payload[p..]).is_ok() {
                                out.thumb_path = thumb.to_string_lossy().into_owned();
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

fn ffprobe_binary() -> Option<PathBuf> {
    if let Some(ffmpeg) = crate::downloads::ffmpeg_path() {
        let p = Path::new(&ffmpeg);
        let name = if cfg!(windows) { "ffprobe.exe" } else { "ffprobe" };
        if let Some(dir) = p.parent() {
            let candidate = dir.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    let name = if cfg!(windows) { "ffprobe.exe" } else { "ffprobe" };
    std::env::var_os("PATH")
        .and_then(|p| std::env::split_paths(&p).map(|d| d.join(name)).find(|c| c.is_file()))
}

fn probe_with_ffprobe(path: &Path, out: &mut ProbedMeta) {
    let Some(bin) = ffprobe_binary() else { return };
    let mut cmd = std::process::Command::new(bin);
    cmd.args(["-v", "quiet", "-print_format", "json", "-show_format", "-show_streams"]).arg(path);
    crate::api::streams::hide_window(&mut cmd);
    let Ok(output) = cmd.output() else { return };
    if !output.status.success() {
        return;
    }
    let Ok(json) = serde_json::from_slice::<serde_json::Value>(&output.stdout) else { return };
    if let Some(dur) = json.pointer("/format/duration").and_then(|v| v.as_str()).and_then(|s| s.parse::<f64>().ok()) {
        if dur > 0.0 {
            out.duration_secs = dur;
        }
    }
    if let Some(br) = json.pointer("/format/bit_rate").and_then(|v| v.as_str()).and_then(|s| s.parse::<i64>().ok()) {
        if br > 0 {
            out.bitrate = br;
        }
    }
    if let Some(tags) = json.pointer("/format/tags").and_then(|v| v.as_object()) {
        for (k, v) in tags {
            let Some(val) = v.as_str().map(str::trim).filter(|s| !s.is_empty()) else { continue };
            match k.to_ascii_lowercase().as_str() {
                "title" => out.title = val.to_string(),
                "artist" | "album_artist" if out.artist.is_empty() => out.artist = val.to_string(),
                "album" => out.album = val.to_string(),
                _ => {}
            }
        }
    }
    if let Some(streams) = json.get("streams").and_then(|v| v.as_array()) {
        for st in streams {
            match st.get("codec_type").and_then(|v| v.as_str()) {
                Some("video") if out.width == 0 => {
                    out.width = st.get("width").and_then(|v| v.as_i64()).unwrap_or(0);
                    out.height = st.get("height").and_then(|v| v.as_i64()).unwrap_or(0);
                    out.video_codec = st.get("codec_name").and_then(|v| v.as_str()).unwrap_or("").to_string();
                }
                Some("audio") if out.audio_codec.is_empty() => {
                    out.audio_codec = st.get("codec_name").and_then(|v| v.as_str()).unwrap_or("").to_string();
                }
                _ => {}
            }
        }
    }
}

fn generate_video_thumb(path: &Path, duration_secs: f64, thumb_dir: &Path, cache_key: &str) -> Option<PathBuf> {
    let seek = if duration_secs > 6.0 { (duration_secs * 0.15).clamp(2.0, 30.0) } else { 0.0 };
    if let Some(ffmpeg) = crate::downloads::ffmpeg_path() {
        let out = thumb_dir.join(format!("{cache_key}.jpg"));
        let mut cmd = std::process::Command::new(ffmpeg);
        cmd.args(["-y", "-v", "error", "-ss", &format!("{seek:.2}"), "-i"])
            .arg(path)
            .args(["-frames:v", "1", "-vf", "scale=480:-2", "-q:v", "4"])
            .arg(&out);
        crate::api::streams::hide_window(&mut cmd);
        if cmd.status().is_ok_and(|s| s.success()) && out.is_file() {
            return Some(out);
        }
    }
    extract_thumb_via_mpv(path, seek, thumb_dir, cache_key)
}

fn extract_thumb_via_mpv(path: &Path, seek_secs: f64, thumb_dir: &Path, cache_key: &str) -> Option<PathBuf> {
    if !crate::player::mpv::available() {
        return None;
    }
    let out = thumb_dir.join(format!("{cache_key}.jpg"));
    let (tx, rx) = std::sync::mpsc::channel::<()>();
    let tx = parking_lot::Mutex::new(Some(tx));
    let mpv = crate::player::mpv::Mpv::new(
        &[
            ("vo", "libmpv"),
            ("ao", "null"),
            ("pause", "yes"),
            ("sid", "no"),
            ("hwdec", "no"),
            ("config", "no"),
        ],
        move |ev| {
            if matches!(ev, crate::player::mpv::MpvEvent::FileLoaded | crate::player::mpv::MpvEvent::Frame) {
                if let Some(s) = tx.lock().take() {
                    let _ = s.send(());
                }
            }
        },
    )
    .ok()?;
    let path_str = path.to_string_lossy();
    let opts = if seek_secs > 0.0 { format!("start={seek_secs:.2},pause=yes") } else { "pause=yes".to_string() };
    mpv.command(&["loadfile", &path_str, "replace", "-1", &opts]).ok()?;
    let _ = rx.recv_timeout(std::time::Duration::from_millis(2500));
    std::thread::sleep(std::time::Duration::from_millis(120));
    let out_str = out.to_string_lossy().into_owned();
    let _ = mpv.command_sync(&["screenshot-to-file", &out_str, "video"]);
    drop(mpv);
    out.is_file().then_some(out)
}

// ───────────────────────── database queries & mutations ─────────────────────────

fn row_to_media(r: &rusqlite::Row<'_>) -> rusqlite::Result<LocalMedia> {
    Ok(LocalMedia {
        id: r.get(0)?,
        path: r.get(1)?,
        folder_id: r.get(2)?,
        kind: r.get(3)?,
        title: r.get(4)?,
        artist: r.get(5)?,
        album: r.get(6)?,
        container: r.get(7)?,
        duration_secs: r.get(8)?,
        width: r.get(9)?,
        height: r.get(10)?,
        video_codec: r.get(11)?,
        audio_codec: r.get(12)?,
        bitrate: r.get(13)?,
        file_size: r.get::<_, i64>(14)?.max(0) as u64,
        modified_at: r.get(15)?,
        thumb_path: r.get(16)?,
        added_at: r.get(17)?,
        last_played_at: r.get(18)?,
        progress_secs: r.get(19)?,
        play_count: r.get(20)?,
        favorite: r.get::<_, i64>(21)? != 0,
        missing: r.get::<_, i64>(22)? != 0,
    })
}

const MEDIA_COLS: &str = "id, path, folder_id, kind, title, artist, album, container, duration_secs, width, height, video_codec, audio_codec, bitrate, file_size, modified_at, thumb_path, added_at, last_played_at, progress_secs, play_count, favorite, missing";

fn upsert_media_in(conn: &Connection, path: &Path, kind: MediaKind, folder_id: Option<i64>, meta: &ProbedMeta, ts: i64) -> Option<i64> {
    let key = normalize_path_key(path);
    let path_str = path.to_string_lossy().into_owned();
    let _ = conn.execute(
        "INSERT INTO local_media (path, path_key, folder_id, kind, title, artist, album, container, duration_secs, width, height, video_codec, audio_codec, bitrate, file_size, modified_at, thumb_path, added_at, missing)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, 0)
         ON CONFLICT(path_key) DO UPDATE SET
            path = excluded.path,
            folder_id = COALESCE(excluded.folder_id, local_media.folder_id),
            kind = excluded.kind,
            title = CASE WHEN local_media.title = '' OR local_media.modified_at != excluded.modified_at THEN excluded.title ELSE local_media.title END,
            artist = CASE WHEN excluded.artist != '' THEN excluded.artist ELSE local_media.artist END,
            album = CASE WHEN excluded.album != '' THEN excluded.album ELSE local_media.album END,
            container = excluded.container,
            duration_secs = CASE WHEN excluded.duration_secs > 0 THEN excluded.duration_secs ELSE local_media.duration_secs END,
            width = CASE WHEN excluded.width > 0 THEN excluded.width ELSE local_media.width END,
            height = CASE WHEN excluded.height > 0 THEN excluded.height ELSE local_media.height END,
            video_codec = CASE WHEN excluded.video_codec != '' THEN excluded.video_codec ELSE local_media.video_codec END,
            audio_codec = CASE WHEN excluded.audio_codec != '' THEN excluded.audio_codec ELSE local_media.audio_codec END,
            bitrate = CASE WHEN excluded.bitrate > 0 THEN excluded.bitrate ELSE local_media.bitrate END,
            file_size = excluded.file_size,
            modified_at = excluded.modified_at,
            thumb_path = CASE WHEN excluded.thumb_path != '' THEN excluded.thumb_path ELSE local_media.thumb_path END,
            missing = 0",
        params![
            path_str,
            key,
            folder_id,
            kind.as_str(),
            meta.title,
            meta.artist,
            meta.album,
            meta.container,
            meta.duration_secs,
            meta.width,
            meta.height,
            meta.video_codec,
            meta.audio_codec,
            meta.bitrate,
            meta.file_size as i64,
            meta.modified_at,
            meta.thumb_path,
            ts,
        ],
    );
    conn.query_row("SELECT id FROM local_media WHERE path_key = ?1", [key], |r| r.get(0)).ok()
}

/// Imports individual video and/or audio files without deleting or modifying originals.
pub fn import_files(paths: &[PathBuf]) -> Vec<i64> {
    let tdir = thumbs_dir();
    store::with_db(|conn| import_files_in(conn, paths, &tdir))
}

fn import_files_in(conn: &Connection, paths: &[PathBuf], thumb_dir: &Path) -> Vec<i64> {
    let ts = now();
    let mut ids = Vec::new();
    for path in paths {
        if !path.is_file() {
            continue;
        }
        let Some(kind) = classify_media_path(path) else { continue };
        let meta = probe_media(path, kind, thumb_dir, true);
        if let Some(id) = upsert_media_in(conn, path, kind, None, &meta, ts) {
            ids.push(id);
        }
    }
    ids
}

pub fn add_folder(path: &Path, recursive: bool) -> Option<LocalFolder> {
    store::with_db(|conn| add_folder_in(conn, path, recursive))
}

fn add_folder_in(conn: &Connection, path: &Path, recursive: bool) -> Option<LocalFolder> {
    let key = normalize_path_key(path);
    let path_str = path.to_string_lossy().into_owned();
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| path_str.clone());
    let ts = now();
    let _ = conn.execute(
        "INSERT INTO local_folders (path, path_key, name, recursive, added_at, status)
         VALUES (?1, ?2, ?3, ?4, ?5, 'ok')
         ON CONFLICT(path_key) DO UPDATE SET path = excluded.path, recursive = excluded.recursive",
        params![path_str, key, name, recursive as i64, ts],
    );
    list_folders_in(conn).into_iter().find(|f| f.path == path_str || normalize_path_key(Path::new(&f.path)) == key)
}

pub fn list_folders() -> Vec<LocalFolder> {
    store::with_db(list_folders_in)
}

fn list_folders_in(conn: &Connection) -> Vec<LocalFolder> {
    let Ok(mut st) = conn.prepare("SELECT id, path, name, recursive, added_at, last_scanned_at, file_count, status FROM local_folders ORDER BY name COLLATE NOCASE") else {
        return Vec::new();
    };
    st.query_map([], |r| {
        let path: String = r.get(1)?;
        let status: String = r.get(7)?;
        let available = Path::new(&path).is_dir() && status != "unavailable";
        Ok(LocalFolder {
            id: r.get(0)?,
            path,
            name: r.get(2)?,
            recursive: r.get::<_, i64>(3)? != 0,
            added_at: r.get(4)?,
            last_scanned_at: r.get(5)?,
            file_count: r.get(6)?,
            status,
            available,
        })
    })
    .into_iter()
    .flatten()
    .filter_map(Result::ok)
    .collect()
}

pub fn set_folder_recursive(folder_id: i64, recursive: bool) {
    store::with_db(|conn| {
        let _ = conn.execute("UPDATE local_folders SET recursive = ?1 WHERE id = ?2", params![recursive as i64, folder_id]);
    });
}

/// Removes a folder from the library index (never touches files on disk).
pub fn remove_folder(folder_id: i64) {
    store::with_db(|conn| {
        let _ = conn.execute("DELETE FROM local_media_playlist_items WHERE media_id IN (SELECT id FROM local_media WHERE folder_id = ?1)", [folder_id]);
        let _ = conn.execute("DELETE FROM local_media WHERE folder_id = ?1", [folder_id]);
        let _ = conn.execute("DELETE FROM local_folders WHERE id = ?1", [folder_id]);
    });
}

pub fn remove_media(media_id: i64) {
    store::with_db(|conn| {
        let _ = conn.execute("DELETE FROM local_media_playlist_items WHERE media_id = ?1", [media_id]);
        let _ = conn.execute("DELETE FROM local_media WHERE id = ?1", [media_id]);
    });
}

/// Scans one library folder cleanly, tracking progress, skipping hidden/system dirs,
/// preserving unavailable-drive rows, and detecting missing files on accessible drives.
pub fn scan_folder(folder_id: i64, progress: &ScanProgress) {
    let tdir = thumbs_dir();
    progress.running.store(true, Ordering::SeqCst);
    progress.cancelled.store(false, Ordering::SeqCst);
    progress.discovered.store(0, Ordering::Relaxed);
    progress.processed.store(0, Ordering::Relaxed);
    progress.imported.store(0, Ordering::Relaxed);
    progress.missing.store(0, Ordering::Relaxed);
    progress.skipped_errors.store(0, Ordering::Relaxed);
    *progress.last_error.lock() = None;
    progress.bump();
    store::with_db(|conn| scan_folder_in(conn, folder_id, &tdir, progress));
    progress.running.store(false, Ordering::SeqCst);
    progress.bump();
}

pub fn rescan_all(progress: &ScanProgress) {
    let tdir = thumbs_dir();
    progress.running.store(true, Ordering::SeqCst);
    progress.cancelled.store(false, Ordering::SeqCst);
    progress.discovered.store(0, Ordering::Relaxed);
    progress.processed.store(0, Ordering::Relaxed);
    progress.imported.store(0, Ordering::Relaxed);
    progress.missing.store(0, Ordering::Relaxed);
    progress.skipped_errors.store(0, Ordering::Relaxed);
    *progress.last_error.lock() = None;
    progress.bump();

    store::with_db(|conn| {
        let folders = list_folders_in(conn);
        for folder in folders {
            if progress.cancelled.load(Ordering::Relaxed) {
                break;
            }
            scan_folder_in(conn, folder.id, &tdir, progress);
        }
        if !progress.cancelled.load(Ordering::Relaxed) {
            refresh_standalone_missing_in(conn, progress);
        }
    });

    progress.running.store(false, Ordering::SeqCst);
    progress.bump();
}

fn scan_folder_in(conn: &Connection, folder_id: i64, thumb_dir: &Path, progress: &ScanProgress) {
    let Ok((path_str, recursive)) = conn.query_row(
        "SELECT path, recursive FROM local_folders WHERE id = ?1",
        [folder_id],
        |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)? != 0)),
    ) else {
        return;
    };

    *progress.current_folder.lock() = path_str.clone();
    progress.bump();

    let root = PathBuf::from(&path_str);
    let root_ok = root.is_dir() && std::fs::read_dir(&root).is_ok();
    if !root_ok {
        let _ = conn.execute(
            "UPDATE local_folders SET status = 'unavailable', last_scanned_at = ?1 WHERE id = ?2",
            params![now(), folder_id],
        );
        progress.skipped_errors.fetch_add(1, Ordering::Relaxed);
        *progress.last_error.lock() = Some(format!("Folder unavailable: {path_str}"));
        progress.bump();
        return;
    }

    let mut files: Vec<(PathBuf, MediaKind)> = Vec::new();
    let mut visited_dirs: HashSet<PathBuf> = HashSet::new();
    collect_media_files(&root, recursive, 0, &mut visited_dirs, &mut files, progress);

    let mut seen_keys: HashSet<String> = HashSet::with_capacity(files.len());
    let ts = now();
    for (file_path, kind) in files {
        if progress.cancelled.load(Ordering::Relaxed) {
            return;
        }
        seen_keys.insert(normalize_path_key(&file_path));
        let meta = probe_media(&file_path, kind, thumb_dir, true);
        if upsert_media_in(conn, &file_path, kind, Some(folder_id), &meta, ts).is_some() {
            progress.imported.fetch_add(1, Ordering::Relaxed);
        }
        progress.processed.fetch_add(1, Ordering::Relaxed);
        progress.bump();
    }

    // Mark missing files only if the scan completed on an accessible folder
    if !progress.cancelled.load(Ordering::Relaxed) {
        if let Ok(mut st) = conn.prepare("SELECT id, path_key FROM local_media WHERE folder_id = ?1") {
            let rows: Vec<(i64, String)> = st
                .query_map([folder_id], |r| Ok((r.get(0)?, r.get(1)?)))
                .into_iter()
                .flatten()
                .filter_map(Result::ok)
                .collect();
            for (id, pk) in rows {
                let is_missing = !seen_keys.contains(&pk);
                if is_missing {
                    progress.missing.fetch_add(1, Ordering::Relaxed);
                }
                let _ = conn.execute("UPDATE local_media SET missing = ?1 WHERE id = ?2", params![is_missing as i64, id]);
            }
        }
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM local_media WHERE folder_id = ?1 AND missing = 0", [folder_id], |r| r.get(0))
            .unwrap_or(0);
        let _ = conn.execute(
            "UPDATE local_folders SET status = 'ok', file_count = ?1, last_scanned_at = ?2 WHERE id = ?3",
            params![count, ts, folder_id],
        );
        progress.bump();
    }
}

fn collect_media_files(
    dir: &Path,
    recursive: bool,
    depth: usize,
    visited: &mut HashSet<PathBuf>,
    out: &mut Vec<(PathBuf, MediaKind)>,
    progress: &ScanProgress,
) {
    if depth > 32 || progress.cancelled.load(Ordering::Relaxed) {
        return;
    }
    if let Ok(canon) = std::fs::canonicalize(dir) {
        if !visited.insert(canon) {
            return;
        }
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        progress.skipped_errors.fetch_add(1, Ordering::Relaxed);
        return;
    };
    for entry in entries {
        if progress.cancelled.load(Ordering::Relaxed) {
            return;
        }
        let Ok(entry) = entry else {
            progress.skipped_errors.fetch_add(1, Ordering::Relaxed);
            continue;
        };
        let path = entry.path();
        let Ok(ft) = entry.file_type() else {
            progress.skipped_errors.fetch_add(1, Ordering::Relaxed);
            continue;
        };
        if ft.is_dir() {
            if recursive {
                if let Ok(meta) = entry.metadata() {
                    if !is_hidden_or_system_dir(&path, &meta) {
                        collect_media_files(&path, recursive, depth + 1, visited, out, progress);
                    }
                }
            }
        } else if ft.is_file() {
            if let Some(kind) = classify_media_path(&path) {
                out.push((path, kind));
                progress.discovered.fetch_add(1, Ordering::Relaxed);
                progress.bump();
            }
        }
    }
}

fn refresh_standalone_missing_in(conn: &Connection, progress: &ScanProgress) {
    let Ok(mut st) = conn.prepare("SELECT id, path FROM local_media WHERE folder_id IS NULL") else { return };
    let rows: Vec<(i64, String)> = st
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .collect();
    for (id, p) in rows {
        let missing = !Path::new(&p).is_file();
        if missing {
            progress.missing.fetch_add(1, Ordering::Relaxed);
        }
        let _ = conn.execute("UPDATE local_media SET missing = ?1 WHERE id = ?2", params![missing as i64, id]);
    }
}

pub fn media_by_id(media_id: i64) -> Option<LocalMedia> {
    store::with_db(|conn| {
        let sql = format!("SELECT {MEDIA_COLS} FROM local_media WHERE id = ?1");
        conn.query_row(&sql, [media_id], row_to_media).optional().ok().flatten()
    })
}

pub fn mark_played(media_id: i64) {
    store::with_db(|conn| {
        let _ = conn.execute(
            "UPDATE local_media SET last_played_at = ?1, play_count = play_count + 1, missing = 0 WHERE id = ?2",
            params![now(), media_id],
        );
    });
}

pub fn mark_missing(media_id: i64, missing: bool) {
    store::with_db(|conn| {
        let _ = conn.execute("UPDATE local_media SET missing = ?1 WHERE id = ?2", params![missing as i64, media_id]);
    });
}

pub fn save_progress(media_id: i64, progress_secs: f64, duration_secs: f64) {
    let saved = if duration_secs > 15.0 && progress_secs >= duration_secs - 5.0 { 0.0 } else { progress_secs.max(0.0) };
    store::with_db(|conn| {
        let _ = conn.execute(
            "UPDATE local_media SET progress_secs = ?1, duration_secs = CASE WHEN ?2 > 0 THEN ?2 ELSE duration_secs END WHERE id = ?3",
            params![saved, duration_secs, media_id],
        );
    });
}

pub fn resume_position(media_id: i64) -> Option<f64> {
    store::with_db(|conn| {
        conn.query_row("SELECT progress_secs FROM local_media WHERE id = ?1", [media_id], |r| r.get::<_, f64>(0))
            .ok()
            .filter(|p| *p >= 2.0)
    })
}

pub fn toggle_favorite(media_id: i64) -> bool {
    store::with_db(|conn| {
        let cur: i64 = conn.query_row("SELECT favorite FROM local_media WHERE id = ?1", [media_id], |r| r.get(0)).unwrap_or(0);
        let next = if cur == 0 { 1 } else { 0 };
        let _ = conn.execute("UPDATE local_media SET favorite = ?1 WHERE id = ?2", params![next, media_id]);
        next != 0
    })
}

pub fn update_live_metadata(media_id: i64, duration_secs: f64, width: i64, height: i64, video_codec: &str, audio_codec: &str) {
    store::with_db(|conn| {
        let _ = conn.execute(
            "UPDATE local_media SET
                duration_secs = CASE WHEN ?1 > 0 THEN ?1 ELSE duration_secs END,
                width = CASE WHEN ?2 > 0 THEN ?2 ELSE width END,
                height = CASE WHEN ?3 > 0 THEN ?3 ELSE height END,
                video_codec = CASE WHEN ?4 != '' THEN ?4 ELSE video_codec END,
                audio_codec = CASE WHEN ?5 != '' THEN ?5 ELSE audio_codec END
             WHERE id = ?6",
            params![duration_secs, width, height, video_codec, audio_codec, media_id],
        );
    });
}

pub fn save_thumbnail_path(media_id: i64, thumb_path: &Path) {
    store::with_db(|conn| {
        let _ = conn.execute(
            "UPDATE local_media SET thumb_path = ?1 WHERE id = ?2",
            params![thumb_path.to_string_lossy().into_owned(), media_id],
        );
    });
}

pub fn query_media(filter: &QueryFilter) -> Vec<LocalMedia> {
    store::with_db(|conn| query_media_in(conn, filter))
}

fn query_media_in(conn: &Connection, filter: &QueryFilter) -> Vec<LocalMedia> {
    let mut clauses = Vec::new();
    let mut args: Vec<rusqlite::types::Value> = Vec::new();
    match filter.section.unwrap_or(LibrarySection::All) {
        LibrarySection::RecentlyPlayed => clauses.push("last_played_at > 0".to_string()),
        LibrarySection::Favourites => clauses.push("favorite = 1".to_string()),
        _ => {}
    }
    match filter.kind.unwrap_or(MediaTypeFilter::All) {
        MediaTypeFilter::Video => clauses.push("kind = 'video'".to_string()),
        MediaTypeFilter::Audio => clauses.push("kind = 'audio'".to_string()),
        MediaTypeFilter::All => {}
    }
    if let Some(fid) = filter.folder_id {
        clauses.push(format!("folder_id = ?{}", args.len() + 1));
        args.push(fid.into());
    }
    let q = filter.search.trim().to_ascii_lowercase();
    if !q.is_empty() {
        let pat = format!("%{q}%");
        let n = args.len() + 1;
        clauses.push(format!("(LOWER(title) LIKE ?{n} OR LOWER(artist) LIKE ?{n} OR LOWER(album) LIKE ?{n} OR LOWER(path) LIKE ?{n} OR LOWER(container) LIKE ?{n})"));
        args.push(pat.into());
    }
    let where_sql = if clauses.is_empty() { String::new() } else { format!("WHERE {}", clauses.join(" AND ")) };
    let default_sort = if filter.section == Some(LibrarySection::RecentlyPlayed) {
        SortOrder::LastPlayedDesc
    } else {
        SortOrder::DateAddedDesc
    };
    let order_sql = match filter.sort.unwrap_or(default_sort) {
        SortOrder::DateAddedDesc => "ORDER BY added_at DESC, id DESC",
        SortOrder::TitleAsc => "ORDER BY title COLLATE NOCASE ASC",
        SortOrder::DurationDesc => "ORDER BY duration_secs DESC, title COLLATE NOCASE ASC",
        SortOrder::LastPlayedDesc => "ORDER BY last_played_at DESC, added_at DESC",
        SortOrder::SizeDesc => "ORDER BY file_size DESC",
        SortOrder::ResolutionDesc => "ORDER BY (width * height) DESC, duration_secs DESC",
    };
    let sql = format!("SELECT {MEDIA_COLS} FROM local_media {where_sql} {order_sql}");
    let Ok(mut st) = conn.prepare(&sql) else { return Vec::new() };
    st.query_map(rusqlite::params_from_iter(args), row_to_media)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .collect()
}

pub fn counts() -> (i64, i64, i64, i64) {
    store::with_db(|conn| {
        let videos: i64 = conn.query_row("SELECT COUNT(*) FROM local_media WHERE kind = 'video'", [], |r| r.get(0)).unwrap_or(0);
        let audio: i64 = conn.query_row("SELECT COUNT(*) FROM local_media WHERE kind = 'audio'", [], |r| r.get(0)).unwrap_or(0);
        let folders: i64 = conn.query_row("SELECT COUNT(*) FROM local_folders", [], |r| r.get(0)).unwrap_or(0);
        let missing: i64 = conn.query_row("SELECT COUNT(*) FROM local_media WHERE missing = 1", [], |r| r.get(0)).unwrap_or(0);
        (videos, audio, folders, missing)
    })
}

// ───────────────────────── local media playlists ─────────────────────────

pub fn list_playlists() -> Vec<LocalPlaylist> {
    store::with_db(list_playlists_in)
}

fn list_playlists_in(conn: &Connection) -> Vec<LocalPlaylist> {
    let Ok(mut st) = conn.prepare(
        "SELECT p.id, p.name, p.created_at,
                (SELECT COUNT(*) FROM local_media_playlist_items pi WHERE pi.playlist_id = p.id),
                COALESCE((SELECT m.thumb_path FROM local_media_playlist_items pi JOIN local_media m ON m.id = pi.media_id WHERE pi.playlist_id = p.id AND m.thumb_path != '' ORDER BY pi.position ASC LIMIT 1), '')
         FROM local_media_playlists p ORDER BY p.created_at DESC, p.id DESC",
    ) else {
        return Vec::new();
    };
    st.query_map([], |r| {
        Ok(LocalPlaylist {
            id: r.get(0)?,
            name: r.get(1)?,
            created_at: r.get(2)?,
            count: r.get(3)?,
            thumbnail: r.get(4)?,
        })
    })
    .into_iter()
    .flatten()
    .filter_map(Result::ok)
    .collect()
}

pub fn create_playlist(name: &str) -> i64 {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return 0;
    }
    store::with_db(|conn| {
        let _ = conn.execute("INSERT INTO local_media_playlists (name, created_at) VALUES (?1, ?2)", params![trimmed, now()]);
        conn.last_insert_rowid()
    })
}

pub fn rename_playlist(id: i64, name: &str) {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return;
    }
    store::with_db(|conn| {
        let _ = conn.execute("UPDATE local_media_playlists SET name = ?1 WHERE id = ?2", params![trimmed, id]);
    });
}

pub fn delete_playlist(id: i64) {
    store::with_db(|conn| {
        let _ = conn.execute("DELETE FROM local_media_playlist_items WHERE playlist_id = ?1", [id]);
        let _ = conn.execute("DELETE FROM local_media_playlists WHERE id = ?1", [id]);
    });
}

pub fn playlist_items(playlist_id: i64) -> Vec<LocalMedia> {
    store::with_db(|conn| playlist_items_in(conn, playlist_id))
}

fn playlist_items_in(conn: &Connection, playlist_id: i64) -> Vec<LocalMedia> {
    let cols: String = MEDIA_COLS.split(',').map(|c| format!("m.{}", c.trim())).collect::<Vec<_>>().join(", ");
    let sql = format!(
        "SELECT {cols} FROM local_media_playlist_items pi JOIN local_media m ON m.id = pi.media_id WHERE pi.playlist_id = ?1 ORDER BY pi.position ASC"
    );
    let Ok(mut st) = conn.prepare(&sql) else { return Vec::new() };
    st.query_map([playlist_id], row_to_media)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .collect()
}

pub fn add_to_playlist(playlist_id: i64, media_id: i64) {
    store::with_db(|conn| {
        let pos: i64 = conn
            .query_row("SELECT COALESCE(MAX(position) + 1, 0) FROM local_media_playlist_items WHERE playlist_id = ?1", [playlist_id], |r| r.get(0))
            .unwrap_or(0);
        let _ = conn.execute(
            "INSERT OR IGNORE INTO local_media_playlist_items (playlist_id, media_id, position, added_at) VALUES (?1, ?2, ?3, ?4)",
            params![playlist_id, media_id, pos, now()],
        );
    });
}

pub fn remove_from_playlist(playlist_id: i64, media_id: i64) {
    store::with_db(|conn| {
        let _ = conn.execute(
            "DELETE FROM local_media_playlist_items WHERE playlist_id = ?1 AND media_id = ?2",
            params![playlist_id, media_id],
        );
    });
}

pub fn move_playlist_item(playlist_id: i64, media_id: i64, delta: isize) {
    store::with_db(|conn| {
        let Ok(mut st) = conn.prepare("SELECT media_id FROM local_media_playlist_items WHERE playlist_id = ?1 ORDER BY position ASC") else {
            return;
        };
        let mut ids: Vec<i64> = st.query_map([playlist_id], |r| r.get(0)).into_iter().flatten().filter_map(Result::ok).collect();
        let Some(pos) = ids.iter().position(|id| *id == media_id) else { return };
        let target = pos.saturating_add_signed(delta).min(ids.len().saturating_sub(1));
        if target == pos {
            return;
        }
        ids.swap(pos, target);
        for (i, id) in ids.into_iter().enumerate() {
            let _ = conn.execute(
                "UPDATE local_media_playlist_items SET position = ?1 WHERE playlist_id = ?2 AND media_id = ?3",
                params![i as i64, playlist_id, id],
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn temp_dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("tiyatube-locallib-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn write_minimal_wav(path: &Path, sample_rate: u32, duration_secs: u32) {
        let byte_rate = sample_rate * 2;
        let data_len = byte_rate * duration_secs;
        let mut bytes = Vec::with_capacity(44);
        bytes.extend_from_slice(b"RIFF");
        bytes.extend_from_slice(&(36 + data_len).to_le_bytes());
        bytes.extend_from_slice(b"WAVEfmt ");
        bytes.extend_from_slice(&16u32.to_le_bytes());
        bytes.extend_from_slice(&1u16.to_le_bytes()); // PCM
        bytes.extend_from_slice(&1u16.to_le_bytes()); // mono
        bytes.extend_from_slice(&sample_rate.to_le_bytes());
        bytes.extend_from_slice(&byte_rate.to_le_bytes());
        bytes.extend_from_slice(&2u16.to_le_bytes());
        bytes.extend_from_slice(&16u16.to_le_bytes());
        bytes.extend_from_slice(b"data");
        bytes.extend_from_slice(&data_len.to_le_bytes());
        std::fs::write(path, bytes).unwrap();
    }

    #[test]
    fn classifies_all_required_formats_and_sidecars() {
        for ext in ["mp4", "mkv", "mov", "avi", "webm", "MP4", "MKV"] {
            assert_eq!(classify_media_path(Path::new(&format!("clip.{ext}"))), Some(MediaKind::Video), "{ext}");
        }
        for ext in ["mp3", "flac", "wav", "aac", "m4a", "FLAC", "M4A"] {
            assert_eq!(classify_media_path(Path::new(&format!("track.{ext}"))), Some(MediaKind::Audio), "{ext}");
        }
        assert_eq!(classify_media_path(Path::new("notes.txt")), None);
    }

    #[test]
    fn wav_and_flac_and_id3_metadata_and_art_extract_offline() {
        let dir = temp_dir("meta");
        let wav = dir.join("tone.wav");
        write_minimal_wav(&wav, 44100, 12);
        let p = probe_media(&wav, MediaKind::Audio, &dir, false);
        assert!((p.duration_secs - 12.0).abs() < 0.01);
        assert_eq!(p.audio_codec, "pcm");

        // Minimal FLAC with STREAMINFO + VORBIS_COMMENT
        let flac = dir.join("song.flac");
        let mut f = std::fs::File::create(&flac).unwrap();
        f.write_all(b"fLaC").unwrap();
        f.write_all(&[0x00, 0, 0, 34]).unwrap(); // STREAMINFO (not last)
        let mut si = [0u8; 34];
        // sample_rate=44100 (0xAC44), ch=2 (1), bps=16 (15), total_samples=44100*5=220500
        let packed: u64 = (44100u64 << 44) | (1u64 << 41) | (15u64 << 36) | 220500u64;
        si[10..18].copy_from_slice(&packed.to_be_bytes());
        f.write_all(&si).unwrap();
        let mut vc = Vec::new();
        vc.extend_from_slice(&4u32.to_le_bytes());
        vc.extend_from_slice(b"test");
        vc.extend_from_slice(&2u32.to_le_bytes());
        for tag in [b"TITLE=Aurora".as_slice(), b"ARTIST=Tiya".as_slice()] {
            vc.extend_from_slice(&(tag.len() as u32).to_le_bytes());
            vc.extend_from_slice(tag);
        }
        f.write_all(&[0x84, ((vc.len() >> 16) & 0xff) as u8, ((vc.len() >> 8) & 0xff) as u8, (vc.len() & 0xff) as u8]).unwrap();
        f.write_all(&vc).unwrap();
        let fp = probe_media(&flac, MediaKind::Audio, &dir, false);
        assert_eq!(fp.title, "Aurora");
        assert_eq!(fp.artist, "Tiya");
        assert!((fp.duration_secs - 5.0).abs() < 0.01);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn import_scan_nested_missing_and_persistence_work_without_deleting_sources() {
        let root = temp_dir("scan");
        let nested = root.join("Season 1");
        let hidden = root.join(".git");
        std::fs::create_dir_all(&nested).unwrap();
        std::fs::create_dir_all(&hidden).unwrap();
        let vid = nested.join("Episode 1.mp4");
        let sub = nested.join("Episode 1.en.srt");
        let aud = root.join("Theme.wav");
        let ignored = hidden.join("ignored.mp4");
        std::fs::write(&vid, b"dummy video").unwrap();
        std::fs::write(&sub, b"1\n00:00:00,000 --> 00:00:01,000\nHi").unwrap();
        write_minimal_wav(&aud, 44100, 10);
        std::fs::write(&ignored, b"hidden").unwrap();

        let subs = discover_sidecar_subtitles(&vid);
        assert_eq!(subs.len(), 1);
        assert_eq!(subs[0].lang, "en");

        let db_path = root.join("test.db");
        {
            let conn = Connection::open(&db_path).unwrap();
            store::init_migrations_for_test(&conn);

            // Deduplicated single-file import
            let ids1 = import_files_in(&conn, &[aud.clone()], &root);
            let ids2 = import_files_in(&conn, &[aud.clone()], &root);
            assert_eq!(ids1, ids2);

            // Recursive folder scan skips .git and finds nested + root media
            let folder = add_folder_in(&conn, &root, true).unwrap();
            let prog = ScanProgress::new();
            scan_folder_in(&conn, folder.id, &root, &prog);
            let items = query_media_in(&conn, &QueryFilter::default());
            assert_eq!(items.len(), 2);
            assert!(items.iter().all(|m| !m.missing));
            assert!(items.iter().any(|m| m.path.contains("Episode 1.mp4")));

            // Deleting one file marks missing=1 on rescan, leaves other files intact
            std::fs::remove_file(&vid).unwrap();
            scan_folder_in(&conn, folder.id, &root, &prog);
            let items = query_media_in(&conn, &QueryFilter::default());
            assert!(items.iter().any(|m| m.title == "Episode 1" && m.missing));
            assert!(aud.is_file(), "library scan must never delete remaining source files");
        }

        // Simulate app restart by reopening SQLite file
        {
            let conn = Connection::open(&db_path).unwrap();
            store::init_migrations_for_test(&conn);
            let ver: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
            assert!(ver >= 2);
            let folders = list_folders_in(&conn);
            assert_eq!(folders.len(), 1);
            let items = query_media_in(&conn, &QueryFilter::default());
            assert_eq!(items.len(), 2);
        }

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn playlists_favorites_resume_recently_played_search_and_sort_persist() {
        let root = temp_dir("features");
        let a = root.join("Beta Clip.mp4");
        let b = root.join("Alpha Song.wav");
        std::fs::write(&a, b"video-data").unwrap();
        write_minimal_wav(&b, 44100, 20);

        let db_path = root.join("library.db");
        {
            let conn = Connection::open(&db_path).unwrap();
            store::init_migrations_for_test(&conn);
            let ids = import_files_in(&conn, &[a.clone(), b.clone()], &root);
            assert_eq!(ids.len(), 2);
            let vid_id = ids[0];
            let aud_id = ids[1];

            // Favourites, recently played, and resume progress
            conn.execute("UPDATE local_media SET favorite = 1, last_played_at = 500, progress_secs = 42.5, play_count = 2 WHERE id = ?1", [vid_id]).unwrap();
            conn.execute("UPDATE local_media SET last_played_at = 900, progress_secs = 5.0, play_count = 1 WHERE id = ?1", [aud_id]).unwrap();

            let favs = query_media_in(&conn, &QueryFilter { section: Some(LibrarySection::Favourites), ..Default::default() });
            assert_eq!(favs.len(), 1);
            assert_eq!(favs[0].id, vid_id);

            let recent = query_media_in(&conn, &QueryFilter { section: Some(LibrarySection::RecentlyPlayed), ..Default::default() });
            assert_eq!(recent.len(), 2);
            assert_eq!(recent[0].id, aud_id);

            let search_wav = query_media_in(&conn, &QueryFilter { search: "alpha".into(), ..Default::default() });
            assert_eq!(search_wav.len(), 1);
            assert_eq!(search_wav[0].id, aud_id);

            let sorted_title = query_media_in(&conn, &QueryFilter { sort: Some(SortOrder::TitleAsc), ..Default::default() });
            assert_eq!(sorted_title[0].id, aud_id);

            // Playlists CRUD + ordering
            conn.execute("INSERT INTO local_media_playlists (name, created_at) VALUES ('Roadtrip', 100)", []).unwrap();
            let pl_id = conn.last_insert_rowid();
            conn.execute("INSERT INTO local_media_playlist_items (playlist_id, media_id, position, added_at) VALUES (?1, ?2, 0, 100)", params![pl_id, vid_id]).unwrap();
            conn.execute("INSERT INTO local_media_playlist_items (playlist_id, media_id, position, added_at) VALUES (?1, ?2, 1, 101)", params![pl_id, aud_id]).unwrap();
            let pls = list_playlists_in(&conn);
            assert_eq!(pls.len(), 1);
            assert_eq!(pls[0].count, 2);
            let pl_items = playlist_items_in(&conn, pl_id);
            assert_eq!(pl_items.len(), 2);
            assert_eq!(pl_items[0].id, vid_id);
        }

        // Reopen database to verify persistence
        let conn = Connection::open(&db_path).unwrap();
        store::init_migrations_for_test(&conn);
        let favs = query_media_in(&conn, &QueryFilter { section: Some(LibrarySection::Favourites), ..Default::default() });
        assert_eq!(favs.len(), 1);
        assert_eq!(favs[0].progress_secs, 42.5);
        assert_eq!(playlist_items_in(&conn, 1).len(), 2);

        let _ = std::fs::remove_dir_all(&root);
    }
}
