//! Centralized Theme Studio engine: built-in presets, custom themes, color & layout tokens,
//! JSON import/export, CRUD management, and persistence via SQLite `kv("theme_studio")`.

use crate::store;
use serde::{Deserialize, Serialize};

const THEME_STUDIO_KV: &str = "theme_studio";

pub const DEFAULT_SIDEBAR_WIDTH: f32 = 232.0;
pub const MIN_SIDEBAR_WIDTH: f32 = 180.0;
pub const MAX_SIDEBAR_WIDTH: f32 = 320.0;

pub const DEFAULT_CARD_RADIUS: f32 = 12.0;
pub const DEFAULT_THUMB_RADIUS: f32 = 12.0;
pub const MAX_RADIUS: f32 = 24.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ThemeDefinition {
    pub id: String,
    pub name: String,
    pub builtin: bool,
    pub dark: bool,
    // Colors (0xRRGGBB)
    pub primary_accent: u32,
    pub secondary_accent: u32,
    pub background: u32,
    pub sidebar: u32,
    pub cards: u32,
    pub text: u32,
    pub borders: u32,
    pub hover: u32,
    pub selection: u32,
    // Layout & geometry
    pub density: String,
    pub sidebar_width: f32,
    pub card_radius: f32,
    pub thumbnail_radius: f32,
}

impl Default for ThemeDefinition {
    fn default() -> Self {
        tiyatube_red_preset()
    }
}

pub fn tiyatube_red_preset() -> ThemeDefinition {
    ThemeDefinition {
        id: "tiyatube-red".into(),
        name: "TiyaTube Red".into(),
        builtin: true,
        dark: true,
        primary_accent: 0xFF0033,
        secondary_accent: 0x7A3CF5,
        background: 0x09090D,
        sidebar: 0x0D0D13,
        cards: 0x14141B,
        text: 0xF4F4F8,
        borders: 0x262633,
        hover: 0x282836,
        selection: 0xFF0033,
        density: "default".into(),
        sidebar_width: DEFAULT_SIDEBAR_WIDTH,
        card_radius: DEFAULT_CARD_RADIUS,
        thumbnail_radius: DEFAULT_THUMB_RADIUS,
    }
}

pub fn midnight_preset() -> ThemeDefinition {
    ThemeDefinition {
        id: "midnight".into(),
        name: "Midnight".into(),
        builtin: true,
        dark: true,
        primary_accent: 0xE11D48,
        secondary_accent: 0x6366F1,
        background: 0x05060A,
        sidebar: 0x080A10,
        cards: 0x10131C,
        text: 0xF1F5F9,
        borders: 0x1E2433,
        hover: 0x1B2230,
        selection: 0x6366F1,
        density: "default".into(),
        sidebar_width: DEFAULT_SIDEBAR_WIDTH,
        card_radius: 12.0,
        thumbnail_radius: 12.0,
    }
}

pub fn violet_preset() -> ThemeDefinition {
    ThemeDefinition {
        id: "violet".into(),
        name: "Violet".into(),
        builtin: true,
        dark: true,
        primary_accent: 0x8B5CF6,
        secondary_accent: 0xEC4899,
        background: 0x0B0814,
        sidebar: 0x100C1C,
        cards: 0x181329,
        text: 0xF5F3FF,
        borders: 0x2E244D,
        hover: 0x271E42,
        selection: 0x8B5CF6,
        density: "default".into(),
        sidebar_width: 236.0,
        card_radius: 14.0,
        thumbnail_radius: 14.0,
    }
}

pub fn ocean_preset() -> ThemeDefinition {
    ThemeDefinition {
        id: "ocean".into(),
        name: "Ocean".into(),
        builtin: true,
        dark: true,
        primary_accent: 0x06B6D4,
        secondary_accent: 0x3B82F6,
        background: 0x071018,
        sidebar: 0x0A1520,
        cards: 0x10202E,
        text: 0xECFEFF,
        borders: 0x1B3447,
        hover: 0x183044,
        selection: 0x06B6D4,
        density: "default".into(),
        sidebar_width: DEFAULT_SIDEBAR_WIDTH,
        card_radius: 12.0,
        thumbnail_radius: 12.0,
    }
}

pub fn light_preset() -> ThemeDefinition {
    ThemeDefinition {
        id: "light".into(),
        name: "Light".into(),
        builtin: true,
        dark: false,
        primary_accent: 0xFF0033,
        secondary_accent: 0x6D28D9,
        background: 0xFFFFFF,
        sidebar: 0xF6F6F9,
        cards: 0xF1F1F5,
        text: 0x0F0F12,
        borders: 0xDFDFE6,
        hover: 0xE5E5ED,
        selection: 0xFF0033,
        density: "default".into(),
        sidebar_width: DEFAULT_SIDEBAR_WIDTH,
        card_radius: 12.0,
        thumbnail_radius: 12.0,
    }
}

pub fn windows_native_preset(system_dark: bool) -> ThemeDefinition {
    if system_dark {
        ThemeDefinition {
            id: "windows-native".into(),
            name: "Windows Native".into(),
            builtin: true,
            dark: true,
            primary_accent: 0x0078D4,
            secondary_accent: 0x60CDFF,
            background: 0x1C1C1C,
            sidebar: 0x202020,
            cards: 0x2B2B2B,
            text: 0xFFFFFF,
            borders: 0x3A3A3A,
            hover: 0x363636,
            selection: 0x0078D4,
            density: "default".into(),
            sidebar_width: 240.0,
            card_radius: 8.0,
            thumbnail_radius: 8.0,
        }
    } else {
        ThemeDefinition {
            id: "windows-native".into(),
            name: "Windows Native".into(),
            builtin: true,
            dark: false,
            primary_accent: 0x0067C0,
            secondary_accent: 0x0078D4,
            background: 0xF3F3F3,
            sidebar: 0xEEEEEE,
            cards: 0xFFFFFF,
            text: 0x1A1A1A,
            borders: 0xE0E0E0,
            hover: 0xE6E6E6,
            selection: 0x0067C0,
            density: "default".into(),
            sidebar_width: 240.0,
            card_radius: 8.0,
            thumbnail_radius: 8.0,
        }
    }
}

pub fn builtin_presets() -> Vec<ThemeDefinition> {
    vec![
        tiyatube_red_preset(),
        midnight_preset(),
        violet_preset(),
        ocean_preset(),
        light_preset(),
        windows_native_preset(true),
    ]
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct ThemeStudioState {
    pub active_id: String,
    pub custom_themes: Vec<ThemeDefinition>,
}

impl Default for ThemeStudioState {
    fn default() -> Self {
        Self {
            active_id: "tiyatube-red".into(),
            custom_themes: Vec::new(),
        }
    }
}

pub fn sanitize_theme(def: &mut ThemeDefinition) {
    let mask = |c: u32| c & 0x00FF_FFFF;
    def.primary_accent = mask(def.primary_accent);
    def.secondary_accent = mask(def.secondary_accent);
    def.background = mask(def.background);
    def.sidebar = mask(def.sidebar);
    def.cards = mask(def.cards);
    def.text = mask(def.text);
    def.borders = mask(def.borders);
    def.hover = mask(def.hover);
    def.selection = mask(def.selection);
    if !matches!(def.density.as_str(), "compact" | "default" | "comfortable") {
        def.density = "default".into();
    }
    def.sidebar_width = if def.sidebar_width.is_finite() {
        def.sidebar_width.clamp(MIN_SIDEBAR_WIDTH, MAX_SIDEBAR_WIDTH)
    } else {
        DEFAULT_SIDEBAR_WIDTH
    };
    def.card_radius = if def.card_radius.is_finite() {
        def.card_radius.clamp(0.0, MAX_RADIUS)
    } else {
        DEFAULT_CARD_RADIUS
    };
    def.thumbnail_radius = if def.thumbnail_radius.is_finite() {
        def.thumbnail_radius.clamp(0.0, MAX_RADIUS)
    } else {
        DEFAULT_THUMB_RADIUS
    };
    if def.name.trim().is_empty() {
        def.name = "Custom Theme".into();
    }
}

pub fn parse_hex_color(raw: &str) -> Option<u32> {
    let trimmed = raw.trim().trim_start_matches('#').trim_start_matches("0x").trim_start_matches("0X");
    if trimmed.len() == 6 && trimmed.chars().all(|c| c.is_ascii_hexdigit()) {
        u32::from_str_radix(trimmed, 16).ok()
    } else {
        None
    }
}

pub fn format_hex_color(color: u32) -> String {
    format!("#{:06X}", color & 0x00FF_FFFF)
}

pub fn load_state() -> ThemeStudioState {
    let mut state = store::kv_get(THEME_STUDIO_KV)
        .and_then(|raw| serde_json::from_str::<ThemeStudioState>(&raw).ok())
        .unwrap_or_default();
    for t in &mut state.custom_themes {
        t.builtin = false;
        sanitize_theme(t);
    }
    state
}

pub fn save_state(state: &ThemeStudioState) {
    if let Ok(json) = serde_json::to_string(state) {
        store::kv_set(THEME_STUDIO_KV, &json);
    }
}

pub fn all_themes() -> Vec<ThemeDefinition> {
    let state = load_state();
    let mut out = builtin_presets();
    out.extend(state.custom_themes);
    out
}

pub fn find_theme(id: &str, system_dark: bool) -> Option<ThemeDefinition> {
    if id == "windows-native" {
        return Some(windows_native_preset(system_dark));
    }
    let state = load_state();
    builtin_presets()
        .into_iter()
        .chain(state.custom_themes)
        .find(|t| t.id == id)
}

pub fn resolve_active_theme(system_dark: bool) -> ThemeDefinition {
    let s = store::settings_snapshot();
    let state = load_state();

    let mut def = match s.theme.as_str() {
        "light" => {
            if let Some(found) = find_theme(&state.active_id, system_dark).filter(|t| !t.dark) {
                found
            } else {
                let mut d = light_preset();
                d.primary_accent = s.accent;
                d.selection = s.accent;
                d
            }
        }
        "system" => windows_native_preset(system_dark),
        "custom" => {
            find_theme(&state.active_id, system_dark).unwrap_or_else(|| {
                state
                    .custom_themes
                    .into_iter()
                    .next()
                    .unwrap_or_else(tiyatube_red_preset)
            })
        }
        _ => {
            // "dark": respect active dark preset/custom if selected, else TiyaTube Red + Settings
            let chosen = find_theme(&state.active_id, system_dark)
                .filter(|t| t.dark)
                .unwrap_or_else(tiyatube_red_preset);
            chosen
        }
    };

    if s.theme != "custom" {
        // Keep Settings quick accent, density, and thumbnail radius aligned unless a custom theme overrides
        if state.active_id == "tiyatube-red" || state.active_id == "light" {
            def.primary_accent = s.accent;
            def.selection = s.accent;
        }
        if matches!(s.density.as_str(), "compact" | "default" | "comfortable") {
            def.density = s.density.clone();
        }
        def.thumbnail_radius = s.thumb_radius.clamp(0.0, MAX_RADIUS);
        def.sidebar_width = s.sidebar_width.clamp(MIN_SIDEBAR_WIDTH, MAX_SIDEBAR_WIDTH);
        def.card_radius = s.card_radius.clamp(0.0, MAX_RADIUS);
    }

    sanitize_theme(&mut def);
    def
}

fn sync_settings_from_theme(def: &ThemeDefinition) {
    store::update_settings(|s| {
        s.accent = def.primary_accent;
        s.density = def.density.clone();
        s.thumb_radius = def.thumbnail_radius;
        s.card_radius = def.card_radius;
        s.sidebar_width = def.sidebar_width;
        if !def.builtin {
            s.theme = "custom".into();
        } else if def.id == "windows-native" {
            s.theme = "system".into();
        } else if def.dark {
            s.theme = "dark".into();
        } else {
            s.theme = "light".into();
        }
    });
}

pub fn apply_theme_by_id(id: &str) -> Option<ThemeDefinition> {
    let def = find_theme(id, true)?;
    let mut state = load_state();
    state.active_id = def.id.clone();
    save_state(&state);
    sync_settings_from_theme(&def);
    Some(def)
}

pub fn apply_mode(mode: &str) -> ThemeDefinition {
    let mut state = load_state();
    let def = match mode {
        "light" => {
            state.active_id = "light".into();
            light_preset()
        }
        "system" => {
            state.active_id = "windows-native".into();
            windows_native_preset(true)
        }
        "custom" => {
            if let Some(custom) = state.custom_themes.first().cloned() {
                state.active_id = custom.id.clone();
                custom
            } else {
                // Fork current active theme into an editable custom theme automatically
                let mut base = find_theme(&state.active_id, true).unwrap_or_else(tiyatube_red_preset);
                let new_id = unique_custom_id(&state, "Custom Dark");
                base.id = new_id.clone();
                base.name = "Custom Dark".into();
                base.builtin = false;
                state.custom_themes.push(base.clone());
                state.active_id = new_id;
                base
            }
        }
        _ => {
            let cur = find_theme(&state.active_id, true).filter(|t| t.dark);
            match cur {
                Some(d) => d,
                None => {
                    state.active_id = "tiyatube-red".into();
                    tiyatube_red_preset()
                }
            }
        }
    };
    save_state(&state);
    store::update_settings(|s| {
        s.theme = mode.to_string();
        s.accent = def.primary_accent;
        s.density = def.density.clone();
        s.thumb_radius = def.thumbnail_radius;
        s.card_radius = def.card_radius;
        s.sidebar_width = def.sidebar_width;
    });
    def
}

fn unique_custom_id(state: &ThemeStudioState, name: &str) -> String {
    let slug: String = name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let slug = slug.trim_matches('-').to_string();
    let base = if slug.is_empty() { "custom".to_string() } else { format!("custom-{slug}") };
    if find_theme_in(&state.custom_themes, &base).is_none()
        && !builtin_presets().iter().any(|b| b.id == base)
    {
        return base;
    }
    let mut n = 2u32;
    loop {
        let cand = format!("{base}-{n}");
        if find_theme_in(&state.custom_themes, &cand).is_none()
            && !builtin_presets().iter().any(|b| b.id == cand)
        {
            return cand;
        }
        n += 1;
    }
}

fn find_theme_in<'a>(list: &'a [ThemeDefinition], id: &str) -> Option<&'a ThemeDefinition> {
    list.iter().find(|t| t.id == id)
}

/// Mutates the active custom theme; if the currently active theme is a built-in preset,
/// transparently forks it into a custom theme first so live editing always works safely!
pub fn edit_active_theme(mutate: impl FnOnce(&mut ThemeDefinition)) -> ThemeDefinition {
    let mut state = load_state();
    if let Some(pos) = state.custom_themes.iter().position(|t| t.id == state.active_id) {
        mutate(&mut state.custom_themes[pos]);
        state.custom_themes[pos].builtin = false;
        sanitize_theme(&mut state.custom_themes[pos]);
        let updated = state.custom_themes[pos].clone();
        save_state(&state);
        sync_settings_from_theme(&updated);
        return updated;
    }
    let mut base = find_theme(&state.active_id, true).unwrap_or_else(tiyatube_red_preset);
    let custom_name = format!("{} Custom", base.name);
    base.id = unique_custom_id(&state, &custom_name);
    base.name = custom_name;
    base.builtin = false;
    mutate(&mut base);
    sanitize_theme(&mut base);
    state.active_id = base.id.clone();
    state.custom_themes.push(base.clone());
    save_state(&state);
    sync_settings_from_theme(&base);
    base
}

pub fn save_theme_as(name: &str, mut def: ThemeDefinition) -> ThemeDefinition {
    let mut state = load_state();
    let clean = name.trim();
    let final_name = if clean.is_empty() { "Custom Theme".to_string() } else { clean.to_string() };
    def.builtin = false;
    def.name = final_name.clone();
    def.id = unique_custom_id(&state, &final_name);
    sanitize_theme(&mut def);
    state.active_id = def.id.clone();
    state.custom_themes.push(def.clone());
    save_state(&state);
    sync_settings_from_theme(&def);
    def
}

pub fn rename_custom_theme(id: &str, new_name: &str) -> Result<ThemeDefinition, &'static str> {
    let clean = new_name.trim();
    if clean.is_empty() {
        return Err("Theme name cannot be empty");
    }
    let mut state = load_state();
    let Some(pos) = state.custom_themes.iter().position(|t| t.id == id) else {
        return Err("Built-in themes cannot be renamed — duplicate it first");
    };
    state.custom_themes[pos].name = clean.to_string();
    let out = state.custom_themes[pos].clone();
    save_state(&state);
    Ok(out)
}

pub fn duplicate_theme(id: &str) -> Option<ThemeDefinition> {
    let source = find_theme(id, true)?;
    let copy_name = format!("{} Copy", source.name);
    Some(save_theme_as(&copy_name, source))
}

pub fn delete_custom_theme(id: &str) -> Result<(), &'static str> {
    let mut state = load_state();
    let Some(pos) = state.custom_themes.iter().position(|t| t.id == id) else {
        return Err("Cannot delete a built-in theme preset");
    };
    state.custom_themes.remove(pos);
    if state.active_id == id {
        let fallback = state
            .custom_themes
            .first()
            .map(|t| t.id.clone())
            .unwrap_or_else(|| "tiyatube-red".into());
        state.active_id = fallback.clone();
        save_state(&state);
        if let Some(def) = find_theme(&fallback, true) {
            sync_settings_from_theme(&def);
        }
    } else {
        save_state(&state);
    }
    Ok(())
}

pub fn restore_defaults() -> ThemeDefinition {
    let def = tiyatube_red_preset();
    let mut state = load_state();
    state.active_id = def.id.clone();
    save_state(&state);
    sync_settings_from_theme(&def);
    def
}

pub fn export_theme_json(id: &str) -> Result<String, String> {
    let def = find_theme(id, true).ok_or_else(|| "Theme not found".to_string())?;
    serde_json::to_string_pretty(&def).map_err(|e| e.to_string())
}

pub fn import_theme_json(raw: &str) -> Result<ThemeDefinition, String> {
    let mut def: ThemeDefinition =
        serde_json::from_str(raw).map_err(|e| format!("Invalid theme JSON: {e}"))?;
    let name = def.name.clone();
    sanitize_theme(&mut def);
    Ok(save_theme_as(&name, def))
}

#[cfg(test)]
mod tests {
    use super::*;

    static THEME_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn all_six_presets_exist_with_valid_tokens() {
        let presets = builtin_presets();
        let names: Vec<&str> = presets.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(
            names,
            ["TiyaTube Red", "Midnight", "Violet", "Ocean", "Light", "Windows Native"]
        );
        for mut p in presets {
            sanitize_theme(&mut p);
            assert!(p.sidebar_width >= MIN_SIDEBAR_WIDTH && p.sidebar_width <= MAX_SIDEBAR_WIDTH);
            assert!(p.card_radius <= MAX_RADIUS);
            assert!(p.thumbnail_radius <= MAX_RADIUS);
            assert!(p.background != p.text);
        }
    }

    #[test]
    fn hex_color_parser_and_formatter_round_trip() {
        assert_eq!(parse_hex_color("#ff0033"), Some(0xFF0033));
        assert_eq!(parse_hex_color("7a3cf5"), Some(0x7A3CF5));
        assert_eq!(parse_hex_color("0x0078D4"), Some(0x0078D4));
        assert_eq!(parse_hex_color("bad"), None);
        assert_eq!(format_hex_color(0xFF0033), "#FF0033");
    }

    #[test]
    fn custom_theme_crud_export_import_and_restore_defaults() {
        let _guard = THEME_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut custom = violet_preset();
        custom.primary_accent = 0x123456;
        custom.secondary_accent = 0x654321;
        custom.sidebar_width = 264.0;
        custom.card_radius = 18.0;
        let saved = save_theme_as("Studio Test", custom);
        assert!(!saved.builtin);
        assert_eq!(saved.name, "Studio Test");
        assert_eq!(saved.primary_accent, 0x123456);

        let renamed = rename_custom_theme(&saved.id, "Studio Renamed").expect("rename");
        assert_eq!(renamed.name, "Studio Renamed");

        let dup = duplicate_theme(&renamed.id).expect("duplicate");
        assert_eq!(dup.name, "Studio Renamed Copy");
        assert_ne!(dup.id, renamed.id);

        let json = export_theme_json(&dup.id).expect("export");
        let imported = import_theme_json(&json).expect("import");
        assert_eq!(imported.primary_accent, 0x123456);
        assert_eq!(imported.sidebar_width, 264.0);
        assert_eq!(imported.card_radius, 18.0);

        delete_custom_theme(&saved.id).expect("delete saved");
        delete_custom_theme(&dup.id).expect("delete dup");
        delete_custom_theme(&imported.id).expect("delete imported");
        assert!(delete_custom_theme("tiyatube-red").is_err());

        let def = restore_defaults();
        assert_eq!(def.id, "tiyatube-red");
    }

    #[test]
    fn all_four_theme_modes_resolve_and_apply_cleanly() {
        let _guard = THEME_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let _ = restore_defaults();
        for mode in ["dark", "light", "system", "custom"] {
            let def = apply_mode(mode);
            assert_eq!(store::settings_snapshot().theme, mode);
            let resolved = resolve_active_theme(true);
            assert_eq!(resolved.id, def.id);
        }
        let _ = restore_defaults();
    }
}
