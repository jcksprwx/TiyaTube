//! Dedicated multi-window manager and isolated PlayerSession registry.
//! Preserves main window tabs and floating PiP while allowing multiple independent
//! native GPUI player windows, each backed by its own `Player` and `libmpv` engine.

use crate::api::types::VideoItem;
use crate::i18n::{t, tf};
use crate::player::controller::{Player, SessionMetrics, new_independent_player};
use crate::store::{
    self, DEFAULT_MAX_PLAYER_WINDOWS, HARD_MAX_PLAYER_WINDOWS, MIN_PLAYER_WINDOWS,
};
use gpui_kit::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Instant;

const SLOTS_KV_KEY: &str = "player_window_slots";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SavedWindowPlacement {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub maximized: bool,
}

#[derive(Clone, Default)]
pub struct OpenSessionRequest {
    pub video: Option<VideoItem>,
    pub queue: Vec<VideoItem>,
    pub queue_pos: Option<usize>,
    pub start_secs: Option<f64>,
    pub volume: Option<f64>,
    pub speed: Option<f64>,
    pub always_on_top: Option<bool>,
}

impl OpenSessionRequest {
    pub fn empty() -> Self {
        Self::default()
    }

    pub fn for_video(video: VideoItem, start_secs: Option<f64>) -> Self {
        Self {
            queue: vec![video.clone()],
            queue_pos: Some(0),
            video: Some(video),
            start_secs,
            ..Default::default()
        }
    }

    pub fn for_queue(queue: Vec<VideoItem>, queue_pos: usize, start_secs: Option<f64>) -> Self {
        let video = queue.get(queue_pos).cloned();
        Self {
            video,
            queue,
            queue_pos: Some(queue_pos),
            start_secs,
            ..Default::default()
        }
    }
}

pub struct PlayerSession {
    pub id: u64,
    pub slot: usize,
    pub window: AnyWindowHandle,
    pub player: Entity<Player>,
    pub view: WeakEntity<crate::ui::player_window::PlayerWindowView>,
    pub always_on_top: bool,
    pub fullscreen: bool,
    pub created_at: Instant,
}

#[derive(Clone, Debug)]
pub struct SessionInfo {
    pub id: u64,
    pub slot: usize,
    pub title: String,
    pub is_local: bool,
    pub always_on_top: bool,
    pub fullscreen: bool,
    pub paused: bool,
    pub has_engine: bool,
    pub player: Entity<Player>,
    pub window: AnyWindowHandle,
}

#[derive(Clone, Debug, Default)]
pub struct ProcessResourceUsage {
    pub cpu_percent: f32,
    pub memory_mb: f64,
    pub peak_memory_mb: f64,
    pub active_windows: usize,
    pub max_windows: usize,
    pub active_engines: usize,
    pub hwdec_engines: usize,
    pub frame_buffer_mb: f64,
    pub total_fps: f64,
    pub dropped_frames: u64,
}

#[derive(Default)]
struct CpuSampler {
    last_wall: Option<Instant>,
    last_cpu_100ns: u64,
}

impl CpuSampler {
    fn sample(&mut self) -> (f32, f64, f64) {
        #[cfg(windows)]
        {
            #[repr(C)]
            #[derive(Default)]
            struct FileTime {
                low: u32,
                high: u32,
            }
            #[repr(C)]
            #[derive(Default)]
            struct ProcessMemoryCounters {
                cb: u32,
                page_fault_count: u32,
                peak_working_set_size: usize,
                working_set_size: usize,
                quota_peak_paged_pool_usage: usize,
                quota_paged_pool_usage: usize,
                quota_peak_non_paged_pool_usage: usize,
                quota_non_paged_pool_usage: usize,
                pagefile_usage: usize,
                peak_pagefile_usage: usize,
            }
            #[link(name = "kernel32")]
            unsafe extern "system" {
                fn GetCurrentProcess() -> isize;
                fn GetProcessTimes(
                    process: isize,
                    creation: *mut FileTime,
                    exit: *mut FileTime,
                    kernel: *mut FileTime,
                    user: *mut FileTime,
                ) -> i32;
                fn K32GetProcessMemoryInfo(
                    process: isize,
                    ppsmem_counters: *mut ProcessMemoryCounters,
                    cb: u32,
                ) -> i32;
            }
            let proc = unsafe { GetCurrentProcess() };
            let (mut c, mut e, mut k, mut u) = (
                FileTime::default(),
                FileTime::default(),
                FileTime::default(),
                FileTime::default(),
            );
            let mut cpu_pct = 0.0f32;
            if unsafe { GetProcessTimes(proc, &mut c, &mut e, &mut k, &mut u) } != 0 {
                let to_u64 = |ft: &FileTime| ((ft.high as u64) << 32) | (ft.low as u64);
                let total_100ns = to_u64(&k).saturating_add(to_u64(&u));
                let now = Instant::now();
                if let Some(prev_wall) = self.last_wall {
                    let wall_100ns = now.duration_since(prev_wall).as_nanos() as f64 / 100.0;
                    if wall_100ns > 0.0 {
                        let cpus = std::thread::available_parallelism()
                            .map(|n| n.get())
                            .unwrap_or(1) as f64;
                        let delta = total_100ns.saturating_sub(self.last_cpu_100ns) as f64;
                        cpu_pct = ((delta / (wall_100ns * cpus)) * 100.0).clamp(0.0, 100.0) as f32;
                    }
                }
                self.last_wall = Some(now);
                self.last_cpu_100ns = total_100ns;
            }
            let mut mem = ProcessMemoryCounters {
                cb: std::mem::size_of::<ProcessMemoryCounters>() as u32,
                ..Default::default()
            };
            let (mem_mb, peak_mb) = if unsafe {
                K32GetProcessMemoryInfo(proc, &mut mem, mem.cb)
            } != 0
            {
                (
                    mem.working_set_size as f64 / (1024.0 * 1024.0),
                    mem.peak_working_set_size as f64 / (1024.0 * 1024.0),
                )
            } else {
                (0.0, 0.0)
            };
            (cpu_pct, mem_mb, peak_mb)
        }
        #[cfg(not(windows))]
        {
            let _ = self;
            (0.0, 0.0, 0.0)
        }
    }
}

pub struct WindowManager {
    sessions: Vec<PlayerSession>,
    next_id: u64,
    cpu_sampler: CpuSampler,
}

impl Default for WindowManager {
    fn default() -> Self {
        Self {
            sessions: Vec::new(),
            next_id: 1,
            cpu_sampler: CpuSampler::default(),
        }
    }
}

impl Global for WindowManager {}

pub fn init(cx: &mut App) {
    if cx.try_global::<WindowManager>().is_none() {
        cx.set_global(WindowManager::default());
    }
}

pub fn effective_max_windows(configured: u32) -> usize {
    let clamped = if configured == 0 {
        DEFAULT_MAX_PLAYER_WINDOWS
    } else {
        configured.clamp(MIN_PLAYER_WINDOWS, HARD_MAX_PLAYER_WINDOWS)
    };
    clamped as usize
}

pub fn max_windows() -> usize {
    effective_max_windows(store::settings_snapshot().max_player_windows)
}

pub fn can_open_more(active: usize, max_limit: u32) -> Result<(), usize> {
    let cap = effective_max_windows(max_limit);
    if active >= cap {
        Err(cap)
    } else {
        Ok(())
    }
}

pub fn allocate_slot(used_slots: &[usize], max_slots: usize) -> usize {
    let cap = max_slots.max(1);
    for slot in 0..cap {
        if !used_slots.contains(&slot) {
            return slot;
        }
    }
    used_slots.len() % cap
}

pub fn active_count(cx: &App) -> usize {
    cx.try_global::<WindowManager>()
        .map(|wm| wm.sessions.len())
        .unwrap_or(0)
}

pub fn is_player_window(id: WindowId, cx: &App) -> bool {
    cx.try_global::<WindowManager>()
        .is_some_and(|wm| wm.sessions.iter().any(|s| s.window.window_id() == id))
}

pub fn all_session_players(cx: &App) -> Vec<Entity<Player>> {
    cx.try_global::<WindowManager>()
        .map(|wm| wm.sessions.iter().map(|s| s.player.clone()).collect())
        .unwrap_or_default()
}

pub fn session_info_list(cx: &App) -> Vec<SessionInfo> {
    let Some(wm) = cx.try_global::<WindowManager>() else {
        return Vec::new();
    };
    wm.sessions
        .iter()
        .map(|s| {
            let p = s.player.read(cx);
            let title = p
                .video
                .as_ref()
                .map(|v| v.title.clone())
                .filter(|t| !t.is_empty())
                .unwrap_or_else(|| format!("Window #{}", s.id));
            SessionInfo {
                id: s.id,
                slot: s.slot,
                title,
                is_local: p.is_local(),
                always_on_top: s.always_on_top,
                fullscreen: s.fullscreen,
                paused: p.paused,
                has_engine: p.has_engine(),
                player: s.player.clone(),
                window: s.window,
            }
        })
        .collect()
}

fn load_saved_slots() -> HashMap<usize, SavedWindowPlacement> {
    store::kv_get(SLOTS_KV_KEY)
        .and_then(|raw| parse_slots_json(&raw))
        .unwrap_or_default()
}

fn parse_slots_json(raw: &str) -> Option<HashMap<usize, SavedWindowPlacement>> {
    let map: HashMap<String, SavedWindowPlacement> = serde_json::from_str(raw).ok()?;
    Some(
        map.into_iter()
            .filter_map(|(k, v)| k.parse::<usize>().ok().map(|idx| (idx, v)))
            .collect(),
    )
}

fn serialize_slots_json(slots: &HashMap<usize, SavedWindowPlacement>) -> String {
    let str_map: HashMap<String, &SavedWindowPlacement> =
        slots.iter().map(|(k, v)| (k.to_string(), v)).collect();
    serde_json::to_string(&str_map).unwrap_or_default()
}

pub fn save_slot_bounds(slot: usize, window: &Window) {
    let (b, maximized) = match window.window_bounds() {
        WindowBounds::Windowed(b) => (b, false),
        WindowBounds::Maximized(b) => (b, true),
        WindowBounds::Fullscreen(b) => (b, false),
    };
    let w = f32::from(b.size.width);
    let h = f32::from(b.size.height);
    if w < 320.0 || h < 200.0 {
        return;
    }
    let mut slots = load_saved_slots();
    slots.insert(
        slot,
        SavedWindowPlacement {
            x: f32::from(b.origin.x),
            y: f32::from(b.origin.y),
            w,
            h,
            maximized,
        },
    );
    store::kv_set(SLOTS_KV_KEY, &serialize_slots_json(&slots));
}

fn saved_slot_bounds(slot: usize, cx: &App) -> WindowBounds {
    let slots = load_saved_slots();
    if let Some(v) = slots.get(&slot) {
        if v.w >= 400.0 && v.h >= 260.0 {
            let b = Bounds::new(point(px(v.x), px(v.y)), size(px(v.w), px(v.h)));
            let visible = cx.displays().iter().any(|d| d.bounds().intersects(&b));
            if visible {
                return if v.maximized {
                    WindowBounds::Maximized(b)
                } else {
                    WindowBounds::Windowed(b)
                };
            }
        }
    }
    let display = cx
        .primary_display()
        .map(|d| d.bounds())
        .unwrap_or_else(|| Bounds::new(point(px(0.), px(0.)), size(px(1600.), px(1000.))));
    let sz = size(
        (display.size.width * 0.56).min(px(1080.)).max(px(640.)),
        (display.size.height * 0.58).min(px(660.)).max(px(400.)),
    );
    let offset = px((slot as f32) * 36.0);
    let base = Bounds::centered(None, sz, cx);
    let origin = point(
        (base.origin.x + offset).min(display.origin.x + display.size.width - sz.width - px(24.)),
        (base.origin.y + offset).min(display.origin.y + display.size.height - sz.height - px(48.)),
    );
    WindowBounds::Windowed(Bounds::new(
        point(origin.x.max(display.origin.x + px(16.)), origin.y.max(display.origin.y + px(16.))),
        sz,
    ))
}

pub fn apply_native_always_on_top(window: &Window, on: bool) {
    #[cfg(windows)]
    {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        #[link(name = "user32")]
        unsafe extern "system" {
            fn SetWindowPos(
                hwnd: isize,
                insert_after: isize,
                x: i32,
                y: i32,
                cx: i32,
                cy: i32,
                flags: u32,
            ) -> i32;
        }
        const HWND_TOPMOST: isize = -1;
        const HWND_NOTOPMOST: isize = -2;
        const SWP_NOMOVE: u32 = 0x0002;
        const SWP_NOSIZE: u32 = 0x0001;
        const SWP_NOACTIVATE: u32 = 0x0010;
        if let Ok(handle) = HasWindowHandle::window_handle(window) {
            if let RawWindowHandle::Win32(w) = handle.as_raw() {
                let z = if on { HWND_TOPMOST } else { HWND_NOTOPMOST };
                // SAFETY: `w.hwnd` belongs to this live GPUI window on the UI thread.
                unsafe {
                    SetWindowPos(
                        w.hwnd.get(),
                        z,
                        0,
                        0,
                        0,
                        0,
                        SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                    );
                }
            }
        }
    }
    #[cfg(not(windows))]
    let _ = (window, on);
}

pub fn open_video_window(video: VideoItem, start_secs: Option<f64>, cx: &mut App) {
    let _ = open_window(OpenSessionRequest::for_video(video, start_secs), cx);
}

pub fn open_local_window(media: crate::local_library::LocalMedia, start_secs: Option<f64>, cx: &mut App) {
    let item = media.to_video_item();
    let _ = open_window(OpenSessionRequest::for_video(item, start_secs), cx);
}

pub fn open_queue_window(queue: Vec<VideoItem>, queue_pos: usize, start_secs: Option<f64>, cx: &mut App) {
    let _ = open_window(OpenSessionRequest::for_queue(queue, queue_pos, start_secs), cx);
}

pub fn open_window(req: OpenSessionRequest, cx: &mut App) -> Result<u64, String> {
    init(cx);
    let settings = store::settings_snapshot();
    let active = active_count(cx);
    if let Err(limit) = can_open_more(active, settings.max_player_windows) {
        let msg = tf!(
            "Maximum of {0} independent player windows reached (Settings -> Player)",
            limit
        );
        crate::ui::toast(cx, msg.clone());
        return Err(msg);
    }

    let (session_id, slot) = {
        let wm = cx.global_mut::<WindowManager>();
        let id = wm.next_id;
        wm.next_id += 1;
        let used: Vec<usize> = wm.sessions.iter().map(|s| s.slot).collect();
        let slot = allocate_slot(&used, HARD_MAX_PLAYER_WINDOWS as usize);
        (id, slot)
    };

    let always_on_top = req.always_on_top.unwrap_or(settings.player_window_always_on_top);
    let session_player = new_independent_player(cx);
    if req.volume.is_some() || req.speed.is_some() {
        session_player.update(cx, |p, _| {
            if let Some(v) = req.volume {
                p.set_volume(v);
            }
            if let Some(sp) = req.speed {
                p.set_speed(sp);
            }
        });
    }

    let initial_title = req
        .video
        .as_ref()
        .map(|v| format!("{} - TiyaTube", v.title))
        .unwrap_or_else(|| format!("Player #{session_id} - TiyaTube"));

    let opts = WindowOptions {
        app_id: Some("com.tiyatube.desktop".into()),
        window_bounds: Some(saved_slot_bounds(slot, cx)),
        titlebar: Some(TitlebarOptions {
            title: Some(initial_title.into()),
            appears_transparent: true,
            ..Default::default()
        }),
        window_min_size: Some(size(px(480.), px(320.))),
        inactive_frame_interval: None,
        ..Default::default()
    };

    let created_view: std::cell::RefCell<Option<WeakEntity<crate::ui::player_window::PlayerWindowView>>> =
        std::cell::RefCell::new(None);
    let opened = gpui_kit::open_window(opts, cx, |window, cx| {
        let view = cx.new(|cx| {
            crate::ui::player_window::PlayerWindowView::new(
                session_id,
                slot,
                session_player.clone(),
                always_on_top,
                window,
                cx,
            )
        });
        *created_view.borrow_mut() = Some(view.downgrade());
        view
    });

    match opened {
        Ok((handle, _)) => {
            if always_on_top {
                let _ = handle.update(cx, |_, window, _| {
                    apply_native_always_on_top(window, true);
                });
            }
            let view = created_view
                .into_inner()
                .expect("PlayerWindowView created inside open_window");
            cx.global_mut::<WindowManager>().sessions.push(PlayerSession {
                id: session_id,
                slot,
                window: handle,
                player: session_player.clone(),
                view,
                always_on_top,
                fullscreen: false,
                created_at: Instant::now(),
            });

            if !req.queue.is_empty() {
                let idx = req.queue_pos.unwrap_or(0).min(req.queue.len() - 1);
                session_player.update(cx, |p, cx| {
                    p.set_queue_and_play(req.queue, idx, req.start_secs, cx);
                });
            } else if let Some(v) = req.video {
                session_player.update(cx, |p, cx| {
                    p.play(v, req.start_secs, cx);
                });
            }

            cx.refresh_windows();
            Ok(session_id)
        }
        Err(e) => {
            // Ensure libmpv instance is never left dangling if native window creation fails.
            session_player.update(cx, |p, cx| p.release_engine(cx));
            let err = crate::ui::friendly_error(&e.to_string());
            crate::ui::toast(cx, err.clone());
            Err(err)
        }
    }
}

pub fn close_session(session_id: u64, cx: &mut App) {
    let target = cx
        .try_global::<WindowManager>()
        .and_then(|wm| wm.sessions.iter().find(|s| s.id == session_id).map(|s| s.window));
    if let Some(handle) = target {
        let _ = handle.update(cx, |_, window, cx| {
            window.remove_window();
            cx.refresh_windows();
        });
    } else if cx.try_global::<WindowManager>().is_some() {
        let wm = cx.global_mut::<WindowManager>();
        if let Some(pos) = wm.sessions.iter().position(|s| s.id == session_id) {
            let s = wm.sessions.remove(pos);
            s.player.update(cx, |p, cx| p.release_engine(cx));
        }
    }
}

pub fn close_latest(cx: &mut App) -> bool {
    let last_id = cx
        .try_global::<WindowManager>()
        .and_then(|wm| wm.sessions.last().map(|s| s.id));
    if let Some(id) = last_id {
        close_session(id, cx);
        true
    } else {
        false
    }
}

pub fn close_all(cx: &mut App) {
    let handles: Vec<AnyWindowHandle> = cx
        .try_global::<WindowManager>()
        .map(|wm| wm.sessions.iter().map(|s| s.window).collect())
        .unwrap_or_default();
    for handle in handles {
        let _ = handle.update(cx, |_, window, _| {
            window.remove_window();
        });
    }
    cx.refresh_windows();
}

pub fn window_closed(id: WindowId, cx: &mut App) -> bool {
    let removed = cx.try_global::<WindowManager>().is_some().then(|| {
        let wm = cx.global_mut::<WindowManager>();
        wm.sessions
            .iter()
            .position(|s| s.window.window_id() == id)
            .map(|idx| wm.sessions.remove(idx))
    }).flatten();
    if let Some(session) = removed {
        session.player.update(cx, |p, cx| {
            p.save_progress(true);
            p.release_engine(cx);
        });
        cx.refresh_windows();
        true
    } else {
        false
    }
}

pub fn shutdown_all(cx: &mut App) {
    let sessions = if cx.try_global::<WindowManager>().is_some() {
        std::mem::take(&mut cx.global_mut::<WindowManager>().sessions)
    } else {
        Vec::new()
    };
    for session in sessions {
        let _ = session.window.update(cx, |_, window, _| {
            save_slot_bounds(session.slot, window);
        });
        session.player.update(cx, |p, cx| {
            p.save_progress(true);
            p.release_engine(cx);
        });
    }
}

pub fn toggle_always_on_top(session_id: u64, window: &Window, cx: &mut App) -> bool {
    let mut new_state = false;
    if cx.try_global::<WindowManager>().is_some() {
        let wm = cx.global_mut::<WindowManager>();
        if let Some(session) = wm.sessions.iter_mut().find(|s| s.id == session_id) {
            session.always_on_top = !session.always_on_top;
            new_state = session.always_on_top;
        }
    }
    apply_native_always_on_top(window, new_state);
    crate::ui::toast(
        cx,
        t(if new_state {
            "Window pinned above other apps"
        } else {
            "Always-on-top disabled"
        }),
    );
    cx.refresh_windows();
    new_state
}

pub fn toggle_always_on_top_for_window(window: &Window, cx: &mut App) -> Option<bool> {
    let wid = window.window_handle().window_id();
    let session_info = cx.try_global::<WindowManager>().and_then(|wm| {
        wm.sessions
            .iter()
            .find(|s| s.window.window_id() == wid)
            .map(|s| (s.id, s.view.clone()))
    });
    if let Some((sid, view)) = session_info {
        let on = toggle_always_on_top(sid, window, cx);
        if let Some(v) = view.upgrade() {
            v.update(cx, |v, cx| {
                v.set_always_on_top_state(on, cx);
            });
        }
        return Some(on);
    }
    None
}

pub fn toggle_fullscreen(window: &mut Window, cx: &mut App) {
    window.toggle_fullscreen();
    let wid = window.window_handle().window_id();
    let mut view_to_sync = None;
    let mut new_fs = window.is_fullscreen();
    if cx.try_global::<WindowManager>().is_some() {
        let wm = cx.global_mut::<WindowManager>();
        if let Some(session) = wm.sessions.iter_mut().find(|s| s.window.window_id() == wid) {
            session.fullscreen = !session.fullscreen;
            new_fs = session.fullscreen;
            view_to_sync = session.view.upgrade();
        }
    }
    if let Some(v) = view_to_sync {
        v.update(cx, |view, cx| {
            view.set_fullscreen_state(new_fs, cx);
        });
    }
    cx.refresh_windows();
}

pub fn exit_fullscreen(window: &mut Window, cx: &mut App) {
    let wid = window.window_handle().window_id();
    let was_fs = cx
        .try_global::<WindowManager>()
        .and_then(|wm| wm.sessions.iter().find(|s| s.window.window_id() == wid))
        .is_some_and(|s| s.fullscreen || window.is_fullscreen());
    if was_fs {
        toggle_fullscreen(window, cx);
    }
}

pub fn sample_resources(cx: &mut App) -> ProcessResourceUsage {
    init(cx);
    let max_wins = max_windows();
    let (session_players, active_windows) = {
        let wm = cx.global::<WindowManager>();
        let players: Vec<Entity<Player>> = wm.sessions.iter().map(|s| s.player.clone()).collect();
        let count = players.len();
        (players, count)
    };
    let mut seen_ids = std::collections::HashSet::new();
    let mut all_players = Vec::new();
    for p in session_players
        .into_iter()
        .chain(crate::player::controller::tab_players(cx))
    {
        if seen_ids.insert(p.entity_id()) {
            all_players.push(p);
        }
    }

    let mut active_engines = 0usize;
    let mut hwdec_engines = 0usize;
    let mut fb_bytes = 0u64;
    let mut total_fps = 0.0f64;
    let mut dropped_frames = 0u64;

    for p in all_players {
        let m: SessionMetrics = p.read(cx).session_metrics();
        if m.active_engine {
            active_engines += 1;
            if m.hwdec.is_some() {
                hwdec_engines += 1;
            }
            fb_bytes = fb_bytes.saturating_add(m.frame_buffer_bytes);
            if m.fps.is_finite() && m.fps > 0.0 {
                total_fps += m.fps;
            }
            dropped_frames = dropped_frames.saturating_add(m.dropped_frames);
        }
    }

    let (cpu_percent, memory_mb, peak_memory_mb) =
        cx.global_mut::<WindowManager>().cpu_sampler.sample();

    ProcessResourceUsage {
        cpu_percent,
        memory_mb,
        peak_memory_mb,
        active_windows,
        max_windows: max_wins,
        active_engines,
        hwdec_engines,
        frame_buffer_mb: fb_bytes as f64 / (1024.0 * 1024.0),
        total_fps,
        dropped_frames,
    }
}

#[cfg(test)]
mod tests {
    use super::{
        DEFAULT_MAX_PLAYER_WINDOWS, HARD_MAX_PLAYER_WINDOWS, OpenSessionRequest,
        SavedWindowPlacement, VideoItem, active_count, allocate_slot, can_open_more, close_all,
        close_session, effective_max_windows, init, open_window, parse_slots_json,
        serialize_slots_json, session_info_list,
    };
    use std::collections::HashMap;

    #[test]
    fn max_windows_defaults_to_3_and_enforces_hard_resource_cap() {
        assert_eq!(DEFAULT_MAX_PLAYER_WINDOWS, 3);
        assert_eq!(effective_max_windows(0), 3);
        assert_eq!(effective_max_windows(1), 1);
        assert_eq!(effective_max_windows(3), 3);
        assert_eq!(effective_max_windows(5), 5);
        assert_eq!(effective_max_windows(99), HARD_MAX_PLAYER_WINDOWS as usize);
        assert!(can_open_more(0, 3).is_ok());
        assert!(can_open_more(2, 3).is_ok());
        assert_eq!(can_open_more(3, 3), Err(3));
        assert_eq!(can_open_more(6, 99), Err(HARD_MAX_PLAYER_WINDOWS as usize));
    }

    #[test]
    fn slot_allocation_reuses_freed_slots_for_geometry_persistence() {
        assert_eq!(allocate_slot(&[], 3), 0);
        assert_eq!(allocate_slot(&[0], 3), 1);
        assert_eq!(allocate_slot(&[0, 2], 3), 1);
        assert_eq!(allocate_slot(&[1, 2], 3), 0);
    }

    #[test]
    fn slot_placement_round_trips_through_json() {
        let mut map = HashMap::new();
        map.insert(
            0,
            SavedWindowPlacement {
                x: 120.0,
                y: 80.0,
                w: 960.0,
                h: 580.0,
                maximized: false,
            },
        );
        map.insert(
            2,
            SavedWindowPlacement {
                x: 300.0,
                y: 160.0,
                w: 1120.0,
                h: 640.0,
                maximized: true,
            },
        );
        let json = serialize_slots_json(&map);
        let parsed = parse_slots_json(&json).expect("valid slot json");
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[&0].w, 960.0);
        assert!(!parsed[&0].maximized);
        assert_eq!(parsed[&2].x, 300.0);
        assert!(parsed[&2].maximized);
    }

    #[cfg(windows)]
    #[test]
    #[ignore = "starts native player windows and runs simultaneous libmpv sessions"]
    fn simultaneous_player_windows_stay_isolated_across_closure() {
        assert!(
            std::env::var_os("TIYATUBE_DATA_DIR")
                .or_else(|| std::env::var_os("STREAMTUBE_DATA_DIR"))
                .is_some(),
            "use a dedicated test profile"
        );
        crate::store::init();
        gpui_kit::application()
            .with_assets(crate::assets::Assets)
            .run(|cx| {
                gpui_kit::init(cx);
                crate::ui::apply_theme(None, cx);
                crate::player::controller::init(cx);
                init(cx);

                let v1 = VideoItem {
                    id: "dQw4w9WgXcQ".into(),
                    title: "Session 1".into(),
                    ..Default::default()
                };
                let v2 = VideoItem {
                    id: "9bZkp7q19f0".into(),
                    title: "Session 2".into(),
                    ..Default::default()
                };

                let s1 = open_window(
                    OpenSessionRequest {
                        volume: Some(25.0),
                        speed: Some(1.25),
                        ..OpenSessionRequest::for_video(v1, None)
                    },
                    cx,
                )
                .expect("open window 1");
                let s2 = open_window(
                    OpenSessionRequest {
                        volume: Some(65.0),
                        speed: Some(1.5),
                        always_on_top: Some(true),
                        ..OpenSessionRequest::for_video(v2, None)
                    },
                    cx,
                )
                .expect("open window 2");

                assert_eq!(active_count(cx), 2);
                let sessions = session_info_list(cx);
                assert_ne!(sessions[0].player, sessions[1].player);
                assert!((sessions[0].player.read(cx).speed - 1.25).abs() < 0.01);
                assert!((sessions[1].player.read(cx).speed - 1.5).abs() < 0.01);
                assert!((sessions[0].player.read(cx).volume - 25.0).abs() < 0.5);
                assert!((sessions[1].player.read(cx).volume - 65.0).abs() < 0.5);

                // Closing session 1 must leave session 2 healthy and playing.
                close_session(s1, cx);
                assert_eq!(active_count(cx), 1);
                let remaining = session_info_list(cx);
                assert_eq!(remaining[0].id, s2);
                assert!(remaining[0].always_on_top);

                close_all(cx);
                cx.quit();
            });
    }
}
