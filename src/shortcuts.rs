//! Customizable keyboard shortcut manager with profiles, conflict detection, and SQLite persistence.
use crate::store;
use anyhow::{Result, anyhow};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::OnceLock;

const KV_KEY: &str = "keyboard_shortcuts";

static CAPTURING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn set_capturing(on: bool) {
    CAPTURING.store(on, std::sync::atomic::Ordering::SeqCst);
}

pub fn is_capturing() -> bool {
    CAPTURING.load(std::sync::atomic::Ordering::SeqCst)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ShortcutCategory {
    General,
    Player,
    LocalLibrary,
    MultiWindow,
}

impl ShortcutCategory {
    pub const ALL: [Self; 4] = [Self::General, Self::Player, Self::LocalLibrary, Self::MultiWindow];

    pub fn label(self) -> &'static str {
        match self {
            Self::General => "General",
            Self::Player => "Player",
            Self::LocalLibrary => "Local Library",
            Self::MultiWindow => "Multi-Window",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShortcutAction {
    // General
    Refresh,
    NewTab,
    CloseTab,
    NextTab,
    PrevTab,
    FocusSearch,
    NavBack,
    NavForward,
    OpenHome,
    OpenSettings,
    OpenDownloads,
    OpenLocalLibrary,
    ToggleFullscreen,
    ToggleWindowedFullscreen,
    ToggleTheater,
    // Player
    PlayPause,
    SeekBack,
    SeekForward,
    SeekBack10,
    SeekForward10,
    SeekStart,
    SeekEnd,
    VolumeUp,
    VolumeDown,
    Mute,
    NextVideo,
    PrevVideo,
    SpeedDown,
    SpeedUp,
    FrameBack,
    FrameForward,
    PrevChapter,
    NextChapter,
    ToggleCaptions,
    ToggleAudioOnly,
    CycleAspect,
    ToggleStats,
    Screenshot,
    ToggleMiniplayer,
    TogglePip,
    // Local Library
    LocalPlay,
    LocalFavourite,
    LocalSearch,
    LocalNext,
    LocalPrev,
    LocalPlayAll,
    // Multi-Window
    NewPlayerWindow,
    ClosePlayerWindow,
    SwitchWindowFocus,
    ToggleAlwaysOnTop,
}

pub struct ShortcutMeta {
    pub action: ShortcutAction,
    pub category: ShortcutCategory,
    pub label: &'static str,
    pub description: &'static str,
    pub default_binding: &'static str,
    pub media_binding: &'static str,
}

pub const ACTIONS: &[ShortcutMeta] = &[
    // General
    ShortcutMeta { action: ShortcutAction::Refresh, category: ShortcutCategory::General, label: "Refresh page", description: "Reload the current page", default_binding: "F5", media_binding: "F5" },
    ShortcutMeta { action: ShortcutAction::NewTab, category: ShortcutCategory::General, label: "New tab", description: "Open a new browser tab", default_binding: "Ctrl+T", media_binding: "Ctrl+T" },
    ShortcutMeta { action: ShortcutAction::CloseTab, category: ShortcutCategory::General, label: "Close tab", description: "Close the active unpinned tab", default_binding: "Ctrl+W", media_binding: "Ctrl+W" },
    ShortcutMeta { action: ShortcutAction::NextTab, category: ShortcutCategory::General, label: "Next tab", description: "Switch to the next open tab", default_binding: "Ctrl+Tab", media_binding: "Ctrl+Tab" },
    ShortcutMeta { action: ShortcutAction::PrevTab, category: ShortcutCategory::General, label: "Previous tab", description: "Switch to the previous open tab", default_binding: "Ctrl+Shift+Tab", media_binding: "Ctrl+Shift+Tab" },
    ShortcutMeta { action: ShortcutAction::FocusSearch, category: ShortcutCategory::General, label: "Focus search bar", description: "Move focus to the top search input", default_binding: "/", media_binding: "/" },
    ShortcutMeta { action: ShortcutAction::NavBack, category: ShortcutCategory::General, label: "Navigate back", description: "Go back in browsing history", default_binding: "Alt+Left", media_binding: "Alt+Left" },
    ShortcutMeta { action: ShortcutAction::NavForward, category: ShortcutCategory::General, label: "Navigate forward", description: "Go forward in browsing history", default_binding: "Alt+Right", media_binding: "Alt+Right" },
    ShortcutMeta { action: ShortcutAction::OpenHome, category: ShortcutCategory::General, label: "Go to Home", description: "Navigate to Home feed", default_binding: "Alt+H", media_binding: "Alt+H" },
    ShortcutMeta { action: ShortcutAction::OpenSettings, category: ShortcutCategory::General, label: "Open Settings", description: "Open application settings", default_binding: "Ctrl+,", media_binding: "Ctrl+," },
    ShortcutMeta { action: ShortcutAction::OpenDownloads, category: ShortcutCategory::General, label: "Open Downloads", description: "Open the Downloads page", default_binding: "Ctrl+J", media_binding: "Ctrl+J" },
    ShortcutMeta { action: ShortcutAction::OpenLocalLibrary, category: ShortcutCategory::General, label: "Open Local Media Library", description: "Open local videos and music library", default_binding: "Ctrl+Shift+M", media_binding: "Ctrl+Shift+M" },
    ShortcutMeta { action: ShortcutAction::ToggleFullscreen, category: ShortcutCategory::General, label: "Toggle fullscreen", description: "Enter or exit OS fullscreen mode", default_binding: "F", media_binding: "Enter" },
    ShortcutMeta { action: ShortcutAction::ToggleWindowedFullscreen, category: ShortcutCategory::General, label: "Windowed fullscreen", description: "Expand player to fill the window", default_binding: "'", media_binding: "'" },
    ShortcutMeta { action: ShortcutAction::ToggleTheater, category: ShortcutCategory::General, label: "Theater mode", description: "Toggle wide theater player layout", default_binding: "T", media_binding: "T" },
    // Player
    ShortcutMeta { action: ShortcutAction::PlayPause, category: ShortcutCategory::Player, label: "Play / Pause", description: "Toggle playback (hold Space for 2x boost)", default_binding: "Space", media_binding: "Space" },
    ShortcutMeta { action: ShortcutAction::SeekBack, category: ShortcutCategory::Player, label: "Seek backward", description: "Seek backward by configured seek step", default_binding: "Left", media_binding: "Left" },
    ShortcutMeta { action: ShortcutAction::SeekForward, category: ShortcutCategory::Player, label: "Seek forward", description: "Seek forward by configured seek step", default_binding: "Right", media_binding: "Right" },
    ShortcutMeta { action: ShortcutAction::SeekBack10, category: ShortcutCategory::Player, label: "Seek backward 10s", description: "Jump back 10 seconds", default_binding: "J", media_binding: "J" },
    ShortcutMeta { action: ShortcutAction::SeekForward10, category: ShortcutCategory::Player, label: "Seek forward 10s", description: "Jump forward 10 seconds", default_binding: "L", media_binding: "L" },
    ShortcutMeta { action: ShortcutAction::SeekStart, category: ShortcutCategory::Player, label: "Jump to start", description: "Seek to 0:00", default_binding: "Home", media_binding: "Home" },
    ShortcutMeta { action: ShortcutAction::SeekEnd, category: ShortcutCategory::Player, label: "Jump to end", description: "Seek near the end of the video", default_binding: "End", media_binding: "End" },
    ShortcutMeta { action: ShortcutAction::VolumeUp, category: ShortcutCategory::Player, label: "Volume up", description: "Increase playback volume by 5%", default_binding: "Up", media_binding: "Up" },
    ShortcutMeta { action: ShortcutAction::VolumeDown, category: ShortcutCategory::Player, label: "Volume down", description: "Decrease playback volume by 5%", default_binding: "Down", media_binding: "Down" },
    ShortcutMeta { action: ShortcutAction::Mute, category: ShortcutCategory::Player, label: "Mute / Unmute", description: "Toggle audio mute", default_binding: "M", media_binding: "M" },
    ShortcutMeta { action: ShortcutAction::NextVideo, category: ShortcutCategory::Player, label: "Next item", description: "Play the next item in the queue", default_binding: "Shift+N", media_binding: "PageDown" },
    ShortcutMeta { action: ShortcutAction::PrevVideo, category: ShortcutCategory::Player, label: "Previous item", description: "Return to the previous item", default_binding: "Shift+P", media_binding: "PageUp" },
    ShortcutMeta { action: ShortcutAction::SpeedDown, category: ShortcutCategory::Player, label: "Decrease speed", description: "Slow down playback speed", default_binding: "Shift+,", media_binding: "[" },
    ShortcutMeta { action: ShortcutAction::SpeedUp, category: ShortcutCategory::Player, label: "Increase speed", description: "Speed up playback speed", default_binding: "Shift+.", media_binding: "]" },
    ShortcutMeta { action: ShortcutAction::FrameBack, category: ShortcutCategory::Player, label: "Previous frame", description: "Step backward one frame while paused", default_binding: ",", media_binding: "," },
    ShortcutMeta { action: ShortcutAction::FrameForward, category: ShortcutCategory::Player, label: "Next frame", description: "Step forward one frame while paused", default_binding: ".", media_binding: "." },
    ShortcutMeta { action: ShortcutAction::PrevChapter, category: ShortcutCategory::Player, label: "Previous chapter", description: "Jump to the previous chapter", default_binding: "Ctrl+Left", media_binding: "Ctrl+Left" },
    ShortcutMeta { action: ShortcutAction::NextChapter, category: ShortcutCategory::Player, label: "Next chapter", description: "Jump to the next chapter", default_binding: "Ctrl+Right", media_binding: "Ctrl+Right" },
    ShortcutMeta { action: ShortcutAction::ToggleCaptions, category: ShortcutCategory::Player, label: "Subtitles / CC", description: "Toggle subtitles on or off", default_binding: "C", media_binding: "V" },
    ShortcutMeta { action: ShortcutAction::ToggleAudioOnly, category: ShortcutCategory::Player, label: "Audio-only mode", description: "Disable video rendering and play audio only", default_binding: "A", media_binding: "B" },
    ShortcutMeta { action: ShortcutAction::CycleAspect, category: ShortcutCategory::Player, label: "Cycle aspect ratio", description: "Cycle Original, Auto, Zoom, Stretch, and ultrawide modes", default_binding: "Z", media_binding: "Z" },
    ShortcutMeta { action: ShortcutAction::ToggleStats, category: ShortcutCategory::Player, label: "Stats for nerds", description: "Toggle technical playback diagnostics overlay", default_binding: "Shift+I", media_binding: "Shift+I" },
    ShortcutMeta { action: ShortcutAction::Screenshot, category: ShortcutCategory::Player, label: "Take screenshot", description: "Save a PNG screenshot to Pictures\\TiyaTube", default_binding: "Ctrl+Shift+S", media_binding: "S" },
    ShortcutMeta { action: ShortcutAction::ToggleMiniplayer, category: ShortcutCategory::Player, label: "In-app miniplayer", description: "Minimize player into the corner miniplayer", default_binding: "I", media_binding: "I" },
    ShortcutMeta { action: ShortcutAction::TogglePip, category: ShortcutCategory::Player, label: "Picture-in-Picture", description: "Open or close floating always-on-top PiP window", default_binding: "Alt+P", media_binding: "P" },
    // Local Library
    ShortcutMeta { action: ShortcutAction::LocalPlay, category: ShortcutCategory::LocalLibrary, label: "Play selected media", description: "Play the selected item in Local Media Library", default_binding: "Enter", media_binding: "Shift+Enter" },
    ShortcutMeta { action: ShortcutAction::LocalFavourite, category: ShortcutCategory::LocalLibrary, label: "Toggle favourite", description: "Mark or unmark the selected local item as favourite", default_binding: "Ctrl+D", media_binding: "Ctrl+D" },
    ShortcutMeta { action: ShortcutAction::LocalSearch, category: ShortcutCategory::LocalLibrary, label: "Search local library", description: "Focus the Local Media Library search box", default_binding: "Ctrl+F", media_binding: "Ctrl+F" },
    ShortcutMeta { action: ShortcutAction::LocalNext, category: ShortcutCategory::LocalLibrary, label: "Select next item", description: "Move selection to the next local media item", default_binding: "]", media_binding: "Alt+Down" },
    ShortcutMeta { action: ShortcutAction::LocalPrev, category: ShortcutCategory::LocalLibrary, label: "Select previous item", description: "Move selection to the previous local media item", default_binding: "[", media_binding: "Alt+Up" },
    ShortcutMeta { action: ShortcutAction::LocalPlayAll, category: ShortcutCategory::LocalLibrary, label: "Play visible list", description: "Queue and play all matching local media items", default_binding: "Ctrl+Enter", media_binding: "Ctrl+Enter" },
    // Multi-Window
    ShortcutMeta { action: ShortcutAction::NewPlayerWindow, category: ShortcutCategory::MultiWindow, label: "Open player window", description: "Open an independent native player window", default_binding: "Ctrl+Shift+N", media_binding: "Ctrl+Shift+N" },
    ShortcutMeta { action: ShortcutAction::ClosePlayerWindow, category: ShortcutCategory::MultiWindow, label: "Close player window", description: "Close the active secondary player window", default_binding: "Ctrl+Shift+W", media_binding: "Ctrl+Shift+W" },
    ShortcutMeta { action: ShortcutAction::SwitchWindowFocus, category: ShortcutCategory::MultiWindow, label: "Switch window focus", description: "Cycle focus across open TiyaTube windows", default_binding: "F6", media_binding: "F6" },
    ShortcutMeta { action: ShortcutAction::ToggleAlwaysOnTop, category: ShortcutCategory::MultiWindow, label: "Toggle always-on-top", description: "Pin or unpin the active player window on top", default_binding: "Ctrl+Shift+T", media_binding: "Ctrl+Shift+T" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShortcutProfile {
    Default,
    Media,
    Custom,
}

impl ShortcutProfile {
    pub const ALL: [Self; 3] = [Self::Default, Self::Media, Self::Custom];

    pub fn label(self) -> &'static str {
        match self {
            Self::Default => "Default",
            Self::Media => "Media",
            Self::Custom => "Custom",
        }
    }
}

/// Canonical keyboard binding representation (`Ctrl`, `Alt`, `Shift` + normalized key token).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct KeyChord {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub key: String,
}

impl KeyChord {
    pub fn from_parts(ctrl: bool, alt: bool, shift: bool, raw_key: &str) -> Result<Self> {
        let key = normalize_key_token(raw_key);
        validate_chord(ctrl, alt, shift, &key)?;
        Ok(Self { ctrl, alt, shift, key })
    }

    pub fn parse(spec: &str) -> Result<Self> {
        let mut ctrl = false;
        let mut alt = false;
        let mut shift = false;
        let mut key: Option<String> = None;

        // Allow literal "+" as key when spec is "+" or ends with "++" / "Ctrl++"
        let trimmed = spec.trim();
        if trimmed == "+" {
            return Self::from_parts(false, false, false, "+");
        }
        let tokens: Vec<&str> = if let Some(prefix) = trimmed.strip_suffix("++") {
            let mut v: Vec<&str> = prefix.split('+').filter(|p| !p.is_empty()).collect();
            v.push("+");
            v
        } else {
            trimmed.split('+').collect()
        };

        for part in tokens {
            let p = part.trim();
            if p.is_empty() {
                continue;
            }
            match p.to_ascii_lowercase().as_str() {
                "ctrl" | "control" => ctrl = true,
                "alt" | "option" => alt = true,
                "shift" => shift = true,
                other => {
                    if key.is_some() {
                        return Err(anyhow!("Multiple non-modifier keys in shortcut '{spec}'"));
                    }
                    key = Some(normalize_key_token(other));
                }
            }
        }
        let key = key.ok_or_else(|| anyhow!("Shortcut '{spec}' has no primary key"))?;
        validate_chord(ctrl, alt, shift, &key)?;
        Ok(Self { ctrl, alt, shift, key })
    }

    pub fn format(&self) -> String {
        let mut parts = Vec::new();
        if self.ctrl { parts.push("Ctrl"); }
        if self.alt { parts.push("Alt"); }
        if self.shift { parts.push("Shift"); }
        let k = display_key(&self.key);
        if parts.is_empty() {
            k
        } else {
            format!("{}+{}", parts.join("+"), k)
        }
    }

    pub fn matches(&self, ctrl: bool, alt: bool, shift: bool, raw_key: &str) -> bool {
        self.ctrl == ctrl && self.alt == alt && self.shift == shift && self.key == normalize_key_token(raw_key)
    }
}

pub fn normalize_key_token(raw: &str) -> String {
    let mapped = crate::ui::app::shortcut_key(raw.trim());
    let lower = mapped.to_ascii_lowercase();
    match lower.as_str() {
        " " | "spacebar" => "space".into(),
        "return" => "enter".into(),
        "esc" => "escape".into(),
        "arrowleft" => "left".into(),
        "arrowright" => "right".into(),
        "arrowup" => "up".into(),
        "arrowdown" => "down".into(),
        "pgup" => "pageup".into(),
        "pgdn" | "pagedn" => "pagedown".into(),
        "<" => ",".into(),
        ">" => ".".into(),
        _ => lower,
    }
}

fn display_key(norm: &str) -> String {
    match norm {
        "space" => "Space".into(),
        "enter" => "Enter".into(),
        "tab" => "Tab".into(),
        "left" => "Left".into(),
        "right" => "Right".into(),
        "up" => "Up".into(),
        "down" => "Down".into(),
        "home" => "Home".into(),
        "end" => "End".into(),
        "pageup" => "PageUp".into(),
        "pagedown" => "PageDown".into(),
        other if other.starts_with('f') && other[1..].chars().all(|c| c.is_ascii_digit()) => other.to_ascii_uppercase(),
        other if other.len() == 1 => other.to_ascii_uppercase(),
        other => other.to_string(),
    }
}

fn validate_chord(ctrl: bool, alt: bool, _shift: bool, key: &str) -> Result<()> {
    if key.is_empty() {
        return Err(anyhow!("Shortcut key cannot be empty"));
    }
    if matches!(
        key,
        "control" | "ctrl" | "shift" | "alt" | "meta" | "super" | "win" | "capslock" | "numlock" | "scrolllock"
    ) {
        return Err(anyhow!("Press a non-modifier key together with modifiers"));
    }
    if key == "escape" {
        return Err(anyhow!("Escape is reserved for closing overlays and exiting fullscreen"));
    }
    if key == "tab" && !ctrl && !alt {
        return Err(anyhow!("Tab without Ctrl or Alt is reserved for UI focus navigation"));
    }
    if matches!(key, "backspace" | "delete") && !ctrl && !alt {
        return Err(anyhow!("Backspace/Delete without Ctrl or Alt cannot be bound globally"));
    }
    Ok(())
}

/// Checks if two actions can execute in the same focus context and therefore conflict on the same key chord.
pub fn categories_conflict(a: ShortcutCategory, b: ShortcutCategory) -> bool {
    if a == b {
        return true;
    }
    let is_global = |c: ShortcutCategory| matches!(c, ShortcutCategory::General | ShortcutCategory::MultiWindow);
    // Global/MultiWindow run everywhere; Player vs LocalLibrary are also active when a video is playing or on Local Library.
    is_global(a) || is_global(b) || (a == ShortcutCategory::Player && b == ShortcutCategory::LocalLibrary) || (b == ShortcutCategory::Player && a == ShortcutCategory::LocalLibrary)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct PersistedConfig {
    #[serde(default = "default_version")]
    version: u32,
    profile: ShortcutProfile,
    bindings: BTreeMap<ShortcutAction, Option<String>>,
}

fn default_version() -> u32 {
    1
}

#[derive(Clone, Debug)]
pub struct ShortcutConfig {
    pub profile: ShortcutProfile,
    pub bindings: BTreeMap<ShortcutAction, Option<KeyChord>>,
}

impl Default for ShortcutConfig {
    fn default() -> Self {
        Self::for_profile(ShortcutProfile::Default)
    }
}

impl ShortcutConfig {
    pub fn for_profile(profile: ShortcutProfile) -> Self {
        let mut bindings = BTreeMap::new();
        for meta in ACTIONS {
            let spec = match profile {
                ShortcutProfile::Media => meta.media_binding,
                ShortcutProfile::Default | ShortcutProfile::Custom => meta.default_binding,
            };
            bindings.insert(meta.action, KeyChord::parse(spec).ok());
        }
        Self { profile, bindings }
    }

    pub fn binding_text(&self, action: ShortcutAction) -> String {
        self.bindings
            .get(&action)
            .and_then(|o| o.as_ref())
            .map(KeyChord::format)
            .unwrap_or_default()
    }

    /// Finds any existing action that conflicts with assigning `chord` to `target`.
    pub fn conflicts_for(&self, target: ShortcutAction, chord: &KeyChord) -> Vec<ShortcutAction> {
        let Some(target_cat) = action_meta(target).map(|m| m.category) else { return Vec::new() };
        self.bindings
            .iter()
            .filter(|&(&act, bound)| {
                act != target
                    && bound.as_ref() == Some(chord)
                    && action_meta(act).is_some_and(|m| categories_conflict(target_cat, m.category))
            })
            .map(|(&act, _)| act)
            .collect()
    }

    /// Attempts to assign `chord` to `action`. Fails on conflict unless `replace_conflicts` is true.
    pub fn set_binding(&mut self, action: ShortcutAction, chord: KeyChord, replace_conflicts: bool) -> Result<()> {
        let conflicts = self.conflicts_for(action, &chord);
        if !conflicts.is_empty() && !replace_conflicts {
            let names: Vec<_> = conflicts.iter().filter_map(|a| action_meta(*a).map(|m| m.label)).collect();
            return Err(anyhow!("Conflicts with: {}", names.join(", ")));
        }
        for c in conflicts {
            self.bindings.insert(c, None);
        }
        self.bindings.insert(action, Some(chord));
        self.profile = ShortcutProfile::Custom;
        Ok(())
    }

    pub fn clear_binding(&mut self, action: ShortcutAction) {
        self.bindings.insert(action, None);
        self.profile = ShortcutProfile::Custom;
    }

    /// Matches all actions bound to `(ctrl, alt, shift, key)` within the allowed categories,
    /// returning at most ONE action to guarantee no duplicate execution.
    pub fn match_action(&self, ctrl: bool, alt: bool, shift: bool, raw_key: &str, allowed: &[ShortcutCategory]) -> Option<ShortcutAction> {
        let key = normalize_key_token(raw_key);
        for meta in ACTIONS {
            if !allowed.contains(&meta.category) {
                continue;
            }
            if let Some(Some(chord)) = self.bindings.get(&meta.action) {
                if chord.ctrl == ctrl && chord.alt == alt && chord.shift == shift && chord.key == key {
                    return Some(meta.action);
                }
            }
        }
        None
    }

    fn to_persisted(&self) -> PersistedConfig {
        let mut map = BTreeMap::new();
        for meta in ACTIONS {
            let val = self.bindings.get(&meta.action).and_then(|o| o.as_ref()).map(KeyChord::format);
            map.insert(meta.action, val);
        }
        PersistedConfig { version: 1, profile: self.profile, bindings: map }
    }

    fn from_persisted(p: PersistedConfig) -> Result<Self> {
        let mut cfg = Self::for_profile(match p.profile {
            ShortcutProfile::Media => ShortcutProfile::Media,
            _ => ShortcutProfile::Default,
        });
        cfg.profile = p.profile;
        for (act, spec) in p.bindings {
            match spec {
                None => {
                    cfg.bindings.insert(act, None);
                }
                Some(s) => {
                    let chord = KeyChord::parse(&s)?;
                    let conflicts = cfg.conflicts_for(act, &chord);
                    for c in conflicts {
                        cfg.bindings.insert(c, None);
                    }
                    cfg.bindings.insert(act, Some(chord));
                }
            }
        }
        Ok(cfg)
    }
}

pub fn action_meta(action: ShortcutAction) -> Option<&'static ShortcutMeta> {
    ACTIONS.iter().find(|m| m.action == action)
}

fn state() -> &'static RwLock<ShortcutConfig> {
    static STATE: OnceLock<RwLock<ShortcutConfig>> = OnceLock::new();
    STATE.get_or_init(|| {
        let loaded = store::kv_get(KV_KEY)
            .and_then(|raw| serde_json::from_str::<PersistedConfig>(&raw).ok())
            .and_then(|p| ShortcutConfig::from_persisted(p).ok())
            .unwrap_or_default();
        RwLock::new(loaded)
    })
}

fn persist(cfg: &ShortcutConfig) {
    if let Ok(json) = serde_json::to_string(&cfg.to_persisted()) {
        store::kv_set(KV_KEY, &json);
    }
}

pub fn snapshot() -> ShortcutConfig {
    state().read().clone()
}

pub fn apply_profile(profile: ShortcutProfile) {
    let mut w = state().write();
    *w = ShortcutConfig::for_profile(profile);
    persist(&w);
}

pub fn restore_defaults() {
    apply_profile(ShortcutProfile::Default);
}

pub fn set_binding(action: ShortcutAction, chord: KeyChord, replace_conflicts: bool) -> Result<()> {
    let mut w = state().write();
    w.set_binding(action, chord, replace_conflicts)?;
    persist(&w);
    Ok(())
}

pub fn clear_binding(action: ShortcutAction) {
    let mut w = state().write();
    w.clear_binding(action);
    persist(&w);
}

pub fn match_action(ctrl: bool, alt: bool, shift: bool, raw_key: &str, allowed: &[ShortcutCategory]) -> Option<ShortcutAction> {
    state().read().match_action(ctrl, alt, shift, raw_key, allowed)
}

pub fn export_profile(path: &Path) -> Result<()> {
    let cfg = snapshot();
    let json = serde_json::to_string_pretty(&cfg.to_persisted())?;
    std::fs::write(path, json)?;
    Ok(())
}

pub fn import_profile(path: &Path) -> Result<()> {
    let raw = std::fs::read_to_string(path)?;
    let parsed: PersistedConfig = serde_json::from_str(&raw)?;
    let cfg = ShortcutConfig::from_persisted(parsed)?;
    let mut w = state().write();
    *w = cfg;
    persist(&w);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_and_media_profiles_have_zero_internal_conflicts() {
        for profile in [ShortcutProfile::Default, ShortcutProfile::Media] {
            let cfg = ShortcutConfig::for_profile(profile);
            for meta in ACTIONS {
                let chord = cfg.bindings.get(&meta.action).and_then(|b| b.as_ref()).unwrap_or_else(|| {
                    panic!("missing binding for {:?} in {:?}", meta.action, profile);
                });
                let conflicts = cfg.conflicts_for(meta.action, chord);
                assert!(
                    conflicts.is_empty(),
                    "profile {:?}: action {:?} ({}) conflicts with {:?}",
                    profile,
                    meta.action,
                    chord.format(),
                    conflicts
                );
            }
        }
    }

    #[test]
    fn validates_and_rejects_invalid_bindings() {
        assert!(KeyChord::parse("").is_err());
        assert!(KeyChord::parse("Ctrl").is_err());
        assert!(KeyChord::parse("Shift+Alt").is_err());
        assert!(KeyChord::parse("Escape").is_err());
        assert!(KeyChord::parse("Tab").is_err());
        assert!(KeyChord::parse("Backspace").is_err());

        let c = KeyChord::parse("Ctrl+Shift+S").unwrap();
        assert_eq!(c.format(), "Ctrl+Shift+S");
        assert!(c.matches(true, false, true, "s"));
        assert!(c.matches(true, false, true, "ы")); // Russian key layout
        assert!(KeyChord::parse("Ctrl+Tab").is_ok());
        assert!(KeyChord::parse("Alt+Left").is_ok());
    }

    #[test]
    fn detects_and_resolves_conflicts_and_persists_profiles() {
        let mut cfg = ShortcutConfig::for_profile(ShortcutProfile::Default);
        let m = KeyChord::parse("M").unwrap();
        // M is already bound to Mute; binding PlayPause to M must report conflict
        assert!(!cfg.conflicts_for(ShortcutAction::PlayPause, &m).is_empty());
        assert!(cfg.set_binding(ShortcutAction::PlayPause, m.clone(), false).is_err());
        // With replace_conflicts = true, PlayPause gets M and Mute is cleared cleanly (no duplicate execution)
        cfg.set_binding(ShortcutAction::PlayPause, m.clone(), true).unwrap();
        assert_eq!(cfg.profile, ShortcutProfile::Custom);
        assert_eq!(cfg.bindings.get(&ShortcutAction::Mute).unwrap(), &None);
        assert_eq!(
            cfg.match_action(false, false, false, "m", &ShortcutCategory::ALL),
            Some(ShortcutAction::PlayPause)
        );

        // Export & import JSON roundtrip via temp file
        let tmp = std::env::temp_dir().join(format!("tiyatube-keys-{}.json", std::process::id()));
        let json = serde_json::to_string_pretty(&cfg.to_persisted()).unwrap();
        std::fs::write(&tmp, json).unwrap();
        import_profile(&tmp).unwrap();
        let reloaded = snapshot();
        assert_eq!(reloaded.profile, ShortcutProfile::Custom);
        assert_eq!(reloaded.binding_text(ShortcutAction::PlayPause), "M");
        assert_eq!(reloaded.binding_text(ShortcutAction::Mute), "");

        // Restore defaults cleanly
        restore_defaults();
        let def = snapshot();
        assert_eq!(def.profile, ShortcutProfile::Default);
        assert_eq!(def.binding_text(ShortcutAction::Mute), "M");
        let _ = std::fs::remove_file(&tmp);
    }

    #[test]
    fn every_action_parses_formats_and_dispatches_without_duplicates() {
        for profile in [ShortcutProfile::Default, ShortcutProfile::Media] {
            let cfg = ShortcutConfig::for_profile(profile);
            for meta in ACTIONS {
                let text = cfg.binding_text(meta.action);
                let parsed = KeyChord::parse(&text).unwrap();
                assert_eq!(parsed.format(), text);
                // Dispatch with all categories enabled must return exact single action
                let matched = cfg.match_action(parsed.ctrl, parsed.alt, parsed.shift, &parsed.key, &ShortcutCategory::ALL);
                assert_eq!(matched, Some(meta.action), "mismatch for {:?} in {:?}", meta.action, profile);
            }
        }
        // Complex Ctrl+Alt+Shift combination support
        let combo = KeyChord::parse("Ctrl+Alt+Shift+P").unwrap();
        assert!(combo.ctrl && combo.alt && combo.shift && combo.key == "p");
        assert_eq!(combo.format(), "Ctrl+Alt+Shift+P");
    }
}
