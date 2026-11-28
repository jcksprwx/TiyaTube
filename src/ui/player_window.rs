//! Native independent GPUI player window (`PlayerSession` UI).
//! Hosts a completely self-contained `Player` + `PlayerView`, independent queue drawer,
//! source launcher (local file / YouTube link), always-on-top pin, and resource monitor.

use crate::api::innertube;
use crate::api::types::VideoItem;
use crate::i18n::{t, tf};
use crate::local_library;
use crate::player::controller::{KeyboardFeedback, Player, PlayerEvent};
use crate::player::view::PlayerView;
use crate::shortcuts::{self, ShortcutAction, ShortcutCategory};
use crate::store;
use crate::ui::cards::compact_row_with;
use crate::ui::{blocking, icon, icon_button, pal, pill};
use crate::window_manager::{self, OpenSessionRequest, ProcessResourceUsage};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use std::sync::Arc;
use std::time::{Duration, Instant};

pub struct PlayerWindowView {
    session_id: u64,
    slot: usize,
    player: Entity<Player>,
    player_view: Entity<PlayerView>,
    focus: FocusHandle,
    source_input: Entity<InputState>,
    show_source_bar: bool,
    show_queue: bool,
    show_monitor: bool,
    always_on_top: bool,
    fullscreen: bool,
    space_down: bool,
    last_bounds_save: Instant,
    resource_usage: ProcessResourceUsage,
    last_title: String,
    _subs: Vec<Subscription>,
}

impl PlayerWindowView {
    pub fn new(
        session_id: u64,
        slot: usize,
        player: Entity<Player>,
        always_on_top: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let player_view = cx.new(|cx| {
            let mut v = PlayerView::new(player.clone(), false, cx);
            v.standalone = true;
            v
        });
        let focus = cx.focus_handle();
        window.focus(&focus, cx);

        let source_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t("Paste YouTube link or video ID…"))
        });

        let mut subs = Vec::new();
        subs.push(cx.subscribe(&player, |_this: &mut Self, player, ev: &PlayerEvent, cx| {
            match ev {
                PlayerEvent::Loaded | PlayerEvent::Ended | PlayerEvent::QueueChanged => {
                    let _ = player;
                    cx.notify();
                }
                _ => {}
            }
        }));
        subs.push(cx.observe(&player, |this: &mut Self, player, cx| {
            let title = player
                .read(cx)
                .video
                .as_ref()
                .map(|v| v.title.clone())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| format!("Player #{}", this.session_id));
            if title != this.last_title {
                this.last_title = title;
                cx.notify();
            }
        }));
        subs.push(cx.subscribe_in(
            &source_input,
            window,
            |this: &mut Self, state, ev: &InputEvent, window, cx| {
                if let InputEvent::PressEnter { .. } = ev {
                    let query = state.read(cx).value().to_string();
                    this.open_source_query(query, window, cx);
                }
            },
        ));
        subs.push(cx.observe_window_bounds(window, |this: &mut Self, window, _| {
            if this.last_bounds_save.elapsed() > Duration::from_millis(500) {
                this.last_bounds_save = Instant::now();
                window_manager::save_slot_bounds(this.slot, window);
            }
        }));
        subs.push(cx.observe_window_activation(window, |this: &mut Self, window, cx| {
            if !window.is_window_active() {
                this.space_down = false;
                this.player.update(cx, |p, cx| {
                    p.end_boost();
                    cx.notify();
                });
            }
        }));
        window.on_window_should_close(cx, move |window, cx| {
            window_manager::save_slot_bounds(slot, window);
            let _ = cx;
            true
        });

        let show_monitor = store::settings_snapshot().monitor_session_resources;
        let resource_usage = if show_monitor {
            window_manager::sample_resources(cx)
        } else {
            ProcessResourceUsage::default()
        };

        // Periodic monitor refresh (exits automatically when this entity is dropped).
        cx.spawn(async move |this, cx| loop {
            cx.background_executor()
                .timer(Duration::from_secs(2))
                .await;
            let keep_going = this.update(cx, |view, cx| {
                if view.show_monitor {
                    view.resource_usage = window_manager::sample_resources(cx);
                    cx.notify();
                }
                true
            });
            if !matches!(keep_going, Ok(true)) {
                break;
            }
        })
        .detach();

        Self {
            session_id,
            slot,
            player,
            player_view,
            focus,
            source_input,
            show_source_bar: false,
            show_queue: false,
            show_monitor,
            always_on_top,
            fullscreen: false,
            space_down: false,
            last_bounds_save: Instant::now(),
            resource_usage,
            last_title: format!("Player #{session_id}"),
            _subs: subs,
        }
    }

    pub fn set_always_on_top_state(&mut self, on: bool, cx: &mut Context<Self>) {
        self.always_on_top = on;
        cx.notify();
    }

    pub fn set_fullscreen_state(&mut self, fullscreen: bool, cx: &mut Context<Self>) {
        self.fullscreen = fullscreen;
        self.player_view.update(cx, |v, cx| {
            v.standalone_fullscreen = fullscreen;
            cx.notify();
        });
        cx.notify();
    }

    fn open_source_query(&mut self, raw: String, window: &mut Window, cx: &mut Context<Self>) {
        let q = raw.trim().to_string();
        if q.is_empty() {
            return;
        }
        if let Some(local_id) = local_library::parse_video_id(&q) {
            if let Some(media) = local_library::media_by_id(local_id) {
                self.play_item_in_session(media.to_video_item(), None, cx);
                self.source_input.update(cx, |i, cx| i.set_value("", window, cx));
                self.show_source_bar = false;
                window.focus(&self.focus, cx);
                return;
            }
        }
        let path = std::path::Path::new(&q);
        if path.is_file() {
            let paths = vec![path.to_path_buf()];
            cx.spawn_in(window, async move |this, cx| {
                let ids = blocking(move || local_library::import_files(&paths)).await;
                let _ = this.update_in(cx, |view, window, cx| {
                    if let Some(first_id) = ids.into_iter().next() {
                        if let Some(media) = local_library::media_by_id(first_id) {
                            view.play_item_in_session(media.to_video_item(), None, cx);
                            view.source_input.update(cx, |i, cx| i.set_value("", window, cx));
                            view.show_source_bar = false;
                            window.focus(&view.focus, cx);
                        }
                    } else {
                        crate::ui::toast(cx, t("Unsupported media file"));
                    }
                });
            })
            .detach();
            return;
        }
        if let Some(crate::ui::app::Route::Watch { id, start, .. }) = crate::ui::app::route_from_link(&q) {
            let item = VideoItem {
                id: id.clone(),
                thumbnail: innertube::default_thumb(&id),
                ..Default::default()
            };
            self.play_item_in_session(item, start, cx);
            self.source_input.update(cx, |i, cx| i.set_value("", window, cx));
            self.show_source_bar = false;
            window.focus(&self.focus, cx);
            return;
        }
        // Treat plain 11-char ID or arbitrary YouTube URL via resolver
        let maybe_url = if q.contains("://") {
            q.clone()
        } else if q.len() == 11 && q.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
            format!("https://www.youtube.com/watch?v={q}")
        } else {
            crate::ui::toast(cx, t("Enter a YouTube link, video ID, or local file path"));
            return;
        };
        cx.spawn_in(window, async move |this, cx| {
            let resolved = blocking(move || innertube::resolve_url(&maybe_url)).await;
            let _ = this.update_in(cx, |view, window, cx| match resolved {
                Ok(innertube::ResolvedUrl::Video(id)) => {
                    let item = VideoItem {
                        id: id.clone(),
                        thumbnail: innertube::default_thumb(&id),
                        ..Default::default()
                    };
                    view.play_item_in_session(item, None, cx);
                    view.source_input.update(cx, |i, cx| i.set_value("", window, cx));
                    view.show_source_bar = false;
                    window.focus(&view.focus, cx);
                }
                Ok(_) => crate::ui::toast(cx, t("Paste a YouTube video URL to play in this window")),
                Err(e) => crate::ui::toast(cx, tf!("Could not open link: {0}", crate::ui::friendly_error(&e.to_string()))),
            });
        })
        .detach();
    }

    fn pick_local_files(&mut self, enqueue_only: bool, window: &mut Window, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("Select media files".into()),
        });
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else { return };
            let ids = blocking(move || local_library::import_files(&paths)).await;
            let _ = this.update(cx, |view, cx| {
                let items: Vec<VideoItem> = ids
                    .into_iter()
                    .filter_map(local_library::media_by_id)
                    .map(|m| m.to_video_item())
                    .collect();
                if items.is_empty() {
                    crate::ui::toast(cx, t("No supported media files selected"));
                    return;
                }
                view.player.update(cx, |p, cx| {
                    if enqueue_only && p.video.is_some() {
                        for it in items {
                            p.enqueue_item(it, cx);
                        }
                    } else {
                        p.set_queue_and_play(items, 0, None, cx);
                    }
                });
                cx.notify();
            });
        })
        .detach();
    }

    fn play_item_in_session(&mut self, item: VideoItem, start: Option<f64>, cx: &mut Context<Self>) {
        self.player.update(cx, |p, cx| {
            if p.queue.is_empty() {
                p.set_queue_and_play(vec![item], 0, start, cx);
            } else {
                p.play(item, start, cx);
            }
        });
    }

    fn on_key(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if shortcuts::is_capturing() {
            return;
        }
        let m = &ev.keystroke.modifiers;
        if m.platform {
            return;
        }
        let input_focused = self.source_input.read(cx).focus_handle(cx).is_focused(window);
        if input_focused || window.focused(cx) != Some(self.focus.clone()) {
            if ev.keystroke.key == "escape" && input_focused {
                self.show_source_bar = false;
                window.focus(&self.focus, cx);
                cx.notify();
                cx.stop_propagation();
            }
            return;
        }

        let k = crate::ui::app::shortcut_key(&ev.keystroke.key);
        if k == "escape" {
            if self.player_view.update(cx, |v, cx| v.close_menu(cx)) {
                cx.stop_propagation();
                return;
            }
            if self.fullscreen || window.is_fullscreen() {
                window_manager::exit_fullscreen(window, cx);
                cx.stop_propagation();
                return;
            }
            if self.show_source_bar {
                self.show_source_bar = false;
                cx.notify();
                cx.stop_propagation();
                return;
            }
            if self.show_queue {
                self.show_queue = false;
                cx.notify();
                cx.stop_propagation();
                return;
            }
        }

        let char_key = match ev.keystroke.key_char.as_deref() {
            Some(c @ ("-" | "+" | "<" | ">")) => c,
            _ => k,
        };
        let allowed = [
            ShortcutCategory::Player,
            ShortcutCategory::MultiWindow,
            ShortcutCategory::General,
        ];
        let matched = shortcuts::match_action(m.control, m.alt, m.shift, k, &allowed)
            .or_else(|| {
                (char_key != k)
                    .then(|| shortcuts::match_action(m.control, m.alt, m.shift, char_key, &allowed))
                    .flatten()
            });

        if let Some(action) = matched {
            match action {
                ShortcutAction::ToggleFullscreen | ShortcutAction::ToggleWindowedFullscreen => {
                    window_manager::toggle_fullscreen(window, cx);
                    cx.stop_propagation();
                    return;
                }
                ShortcutAction::NewPlayerWindow => {
                    let _ = window_manager::open_window(OpenSessionRequest::empty(), cx);
                    cx.stop_propagation();
                    return;
                }
                ShortcutAction::ClosePlayerWindow => {
                    window_manager::save_slot_bounds(self.slot, window);
                    window.remove_window();
                    cx.stop_propagation();
                    return;
                }
                ShortcutAction::SwitchWindowFocus => {
                    let cur = window.window_handle();
                    let wins = cx.windows();
                    if let Some(pos) = wins.iter().position(|w| *w == cur) {
                        let next = wins[(pos + 1) % wins.len()];
                        if next != cur {
                            let _ = next.update(cx, |_, w, _| w.activate_window());
                        }
                    }
                    cx.stop_propagation();
                    return;
                }
                ShortcutAction::ToggleAlwaysOnTop => {
                    let on = window_manager::toggle_always_on_top(self.session_id, window, cx);
                    self.always_on_top = on;
                    cx.notify();
                    cx.stop_propagation();
                    return;
                }
                ShortcutAction::FocusSearch => {
                    self.show_source_bar = true;
                    let fh = self.source_input.read(cx).focus_handle(cx);
                    window.focus(&fh, cx);
                    cx.notify();
                    cx.stop_propagation();
                    return;
                }
                ShortcutAction::PlayPause if k == "space" => {
                    if !ev.is_held {
                        self.space_down = true;
                        let p = self.player.clone();
                        cx.spawn(async move |this, cx| {
                            cx.background_executor()
                                .timer(Duration::from_millis(450))
                                .await;
                            let held = this
                                .update(cx, |view, _| view.space_down)
                                .unwrap_or(false);
                            if held {
                                let _ = p.update(cx, |p, cx| {
                                    p.start_boost(cx);
                                    cx.notify();
                                });
                            }
                        })
                        .detach();
                    }
                    cx.stop_propagation();
                    return;
                }
                ShortcutAction::PlayPause => {
                    if !ev.is_held {
                        self.player.update(cx, |p, cx| {
                            p.toggle_pause(cx);
                            cx.notify();
                        });
                    }
                    cx.stop_propagation();
                    return;
                }
                _ => {}
            }

            let step = store::settings_snapshot().seek_step;
            let handled = self.player.update(cx, |p, cx| {
                if p.video.is_none() {
                    return false;
                }
                match action {
                    ShortcutAction::SeekBack => {
                        let before = p.time;
                        p.seek_by(-step);
                        p.show_keyboard_feedback(KeyboardFeedback::Seek(p.time - before), cx);
                    }
                    ShortcutAction::SeekForward => {
                        let before = p.time;
                        p.seek_by(step);
                        p.show_keyboard_feedback(KeyboardFeedback::Seek(p.time - before), cx);
                    }
                    ShortcutAction::SeekBack10 => p.seek_by(-10.0),
                    ShortcutAction::SeekForward10 => p.seek_by(10.0),
                    ShortcutAction::SeekStart => p.seek_to(0.0),
                    ShortcutAction::SeekEnd => {
                        let d = p.duration;
                        p.seek_to((d - 1.0).max(0.0));
                    }
                    ShortcutAction::VolumeUp => {
                        p.set_volume(p.volume + 5.0);
                        p.show_keyboard_feedback(KeyboardFeedback::Volume(p.volume), cx);
                    }
                    ShortcutAction::VolumeDown => {
                        p.set_volume(p.volume - 5.0);
                        p.show_keyboard_feedback(KeyboardFeedback::Volume(p.volume), cx);
                    }
                    ShortcutAction::Mute => p.toggle_mute(),
                    ShortcutAction::NextVideo => {
                        if let Some(i) = p.queue_pos.filter(|i| i + 1 < p.queue.len()) {
                            p.play_queue_index(i + 1, cx);
                        }
                    }
                    ShortcutAction::PrevVideo => {
                        if let Some(i) = p.queue_pos.filter(|i| *i > 0) {
                            p.play_queue_index(i - 1, cx);
                        } else if let Some(v) = p.take_played_before() {
                            p.play(v, None, cx);
                        } else {
                            p.seek_to(0.0);
                        }
                    }
                    ShortcutAction::SpeedDown => {
                        p.step_speed(false);
                        crate::ui::toast(cx, tf!("Speed {0}x", format_args!("{:.2}", p.speed)));
                    }
                    ShortcutAction::SpeedUp => {
                        p.step_speed(true);
                        crate::ui::toast(cx, tf!("Speed {0}x", format_args!("{:.2}", p.speed)));
                    }
                    ShortcutAction::FrameBack => {
                        if !p.paused {
                            p.set_paused(true, cx);
                        }
                        p.frame_step(false);
                    }
                    ShortcutAction::FrameForward => {
                        if !p.paused {
                            p.set_paused(true, cx);
                        }
                        p.frame_step(true);
                    }
                    ShortcutAction::PrevChapter => {
                        p.seek_chapter(-1);
                    }
                    ShortcutAction::NextChapter => {
                        p.seek_chapter(1);
                    }
                    ShortcutAction::ToggleCaptions => p.toggle_captions(cx),
                    ShortcutAction::ToggleAudioOnly => {
                        let next = !p.audio_only;
                        p.set_audio_only(next, cx);
                    }
                    ShortcutAction::CycleAspect => {
                        let modes = crate::player::aspect::MODES;
                        let cur = store::settings_snapshot().aspect_mode.clone();
                        let next = modes
                            .iter()
                            .position(|&(v, _)| v == cur)
                            .map(|i| modes[(i + 1) % modes.len()])
                            .unwrap_or(modes[0]);
                        crate::player::view::set_aspect_mode(next.0, cx);
                        crate::ui::toast(cx, tf!("Aspect ratio: {0}", t(next.1)));
                    }
                    ShortcutAction::ToggleStats => p.show_stats = !p.show_stats,
                    ShortcutAction::Screenshot => p.screenshot(cx),
                    _ => return false,
                }
                cx.notify();
                true
            });
            if handled {
                cx.stop_propagation();
                return;
            }
        }

        // Secondary 0..9 percentage seek when unbound
        if !m.control && !m.alt && !m.shift && k.len() == 1 {
            if let Some(d) = k.chars().next().and_then(|c| c.to_digit(10)) {
                self.player.update(cx, |p, cx| {
                    if p.duration > 0.0 {
                        p.seek_interactive(p.duration * (d as f64 / 10.0));
                        cx.notify();
                    }
                });
                cx.stop_propagation();
            }
        }
    }

    fn on_key_up(&mut self, ev: &KeyUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        if ev.keystroke.key == "space" && std::mem::take(&mut self.space_down) {
            let boosted = self.player.read(cx).boost.is_some();
            if boosted {
                self.player.update(cx, |p, cx| {
                    p.end_boost();
                    cx.notify();
                });
            } else {
                self.player.update(cx, |p, cx| {
                    p.toggle_pause(cx);
                    cx.notify();
                });
            }
        }
    }

    fn render_header(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = pal(cx);
        let pl = self.player.read(cx);
        let title = pl
            .video
            .as_ref()
            .map(|v| v.title.clone())
            .filter(|t| !t.is_empty())
            .unwrap_or_else(|| format!("Window #{}", self.session_id));
        let is_local = pl.is_local();
        let queue_len = pl.queue.len();
        let speed = pl.speed;
        let active_wins = window_manager::active_count(cx);
        let max_wins = window_manager::max_windows();
        let maximized = window.is_maximized();
        let slot = self.slot;

        let hdr_btn = |id: &'static str, ic: &'static str, active: bool| {
            div()
                .id(id)
                .relative()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size_8()
                .rounded_lg()
                .cursor_pointer()
                .when(active, |d| d.bg(p.accent.opacity(0.22)))
                .hover(move |s| s.bg(p.hover))
                .child(icon(ic).size_4().text_color(if active { p.accent } else { p.text2 }))
        };

        let win_btn = |id: &'static str, ic: &'static str, area: WindowControlArea, close: bool| {
            div()
                .id(id)
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .w(px(40.))
                .h(px(44.))
                .cursor_pointer()
                .window_control_area(area)
                .when(close, |d| d.hover(|s| s.bg(rgb(0xc42b1c))))
                .when(!close, move |d| d.hover(move |s| s.bg(p.hover)))
                .child(icon(ic).size_4().text_color(p.text))
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    match area {
                        WindowControlArea::Min => window.minimize_window(),
                        WindowControlArea::Max => crate::ui::app::toggle_maximize(window),
                        WindowControlArea::Close => {
                            window_manager::save_slot_bounds(slot, window);
                            window.remove_window();
                            cx.refresh_windows();
                        }
                        WindowControlArea::Drag => {}
                    }
                })
        };

        div()
            .id("pw-header")
            .flex()
            .flex_none()
            .items_center()
            .h(px(44.))
            .pl_3()
            .bg(p.bg)
            .border_b_1()
            .border_color(p.border)
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .min_w_0()
                    .flex_1()
                    .child(
                        div()
                            .px_2()
                            .py_0p5()
                            .rounded_md()
                            .bg(p.accent.opacity(0.18))
                            .text_size(px(11.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(p.accent)
                            .child(format!("#{}", self.session_id)),
                    )
                    .when(pl.video.is_some(), |d| {
                        d.child(
                            div()
                                .px_1p5()
                                .py_0p5()
                                .rounded_sm()
                                .bg(p.chip)
                                .text_size(px(10.))
                                .text_color(p.text2)
                                .child(if is_local { "LOCAL" } else { "YOUTUBE" }),
                        )
                    })
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text)
                            .child(title),
                    )
                    .when((speed - 1.0).abs() > 0.01, |d| {
                        d.child(
                            div()
                                .px_1p5()
                                .py_0p5()
                                .rounded_sm()
                                .bg(p.chip)
                                .text_size(px(11.))
                                .text_color(p.text2)
                                .child(format!("{speed:.2}x")),
                        )
                    })
                    .child(
                        div()
                            .id("pw-drag")
                            .flex_1()
                            .min_w(px(24.))
                            .h(px(44.))
                            .window_control_area(WindowControlArea::Drag),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap_1()
                    .child(
                        hdr_btn("pw-open-source", "search", self.show_source_bar)
                            .tooltip(|w, cx| {
                                component::tooltip::Tooltip::new(t("Open YouTube URL or local file"))
                                    .build(w, cx)
                            })
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.show_source_bar = !this.show_source_bar;
                                if this.show_source_bar {
                                    let fh = this.source_input.read(cx).focus_handle(cx);
                                    window.focus(&fh, cx);
                                }
                                cx.notify();
                            })),
                    )
                    .child(
                        hdr_btn("pw-open-file", "folder-open", false)
                            .tooltip(|w, cx| {
                                component::tooltip::Tooltip::new(t("Open local file…")).build(w, cx)
                            })
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.pick_local_files(false, window, cx);
                            })),
                    )
                    .child(
                        hdr_btn("pw-queue", "list-video", self.show_queue)
                            .when(queue_len > 0, |d| {
                                d.child(
                                    div()
                                        .absolute()
                                        .top(px(1.))
                                        .right(px(1.))
                                        .px_1()
                                        .rounded_full()
                                        .bg(p.accent)
                                        .text_size(px(9.))
                                        .text_color(white())
                                        .child(queue_len.to_string()),
                                )
                            })
                            .tooltip(|w, cx| {
                                component::tooltip::Tooltip::new(t("Window queue")).build(w, cx)
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.show_queue = !this.show_queue;
                                cx.notify();
                            })),
                    )
                    .child(
                        hdr_btn("pw-pin", "pin", self.always_on_top)
                            .tooltip(|w, cx| {
                                component::tooltip::Tooltip::new(t("Always on top")).build(w, cx)
                            })
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.always_on_top = window_manager::toggle_always_on_top(
                                    this.session_id,
                                    window,
                                    cx,
                                );
                                cx.notify();
                            })),
                    )
                    .child(
                        hdr_btn("pw-monitor", "activity", self.show_monitor)
                            .tooltip(|w, cx| {
                                component::tooltip::Tooltip::new(t("CPU / GPU / Memory monitor"))
                                    .build(w, cx)
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.show_monitor = !this.show_monitor;
                                if this.show_monitor {
                                    this.resource_usage = window_manager::sample_resources(cx);
                                }
                                cx.notify();
                            })),
                    )
                    .child(
                        hdr_btn("pw-new-win", "plus", false)
                            .when(active_wins >= max_wins, |d| d.opacity(0.45))
                            .tooltip(move |w, cx| {
                                component::tooltip::Tooltip::new(tf!(
                                    "New player window ({0}/{1})",
                                    active_wins,
                                    max_wins
                                ))
                                .build(w, cx)
                            })
                            .on_click(|_, _, cx| {
                                let _ = window_manager::open_window(OpenSessionRequest::empty(), cx);
                            }),
                    )
                    .child(div().w_1())
                    .child(win_btn("pw-min", "minus", WindowControlArea::Min, false))
                    .child(win_btn(
                        "pw-max",
                        if maximized { "copy" } else { "square" },
                        WindowControlArea::Max,
                        false,
                    ))
                    .child(win_btn("pw-close", "x", WindowControlArea::Close, true)),
            )
    }

    fn render_source_bar(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = pal(cx);
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap_2()
            .px_3()
            .py_2()
            .bg(p.surface)
            .border_b_1()
            .border_color(p.border)
            .child(
                div()
                    .flex_1()
                    .h_9()
                    .px_3()
                    .flex()
                    .items_center()
                    .rounded_lg()
                    .border_1()
                    .border_color(p.border)
                    .bg(p.bg)
                    .child(Input::new(&self.source_input).appearance(false).cleanable(true)),
            )
            .child(
                pill("pw-go", Some("play"), "Play", cx).on_click(cx.listener(|this, _, window, cx| {
                    let q = this.source_input.read(cx).value().to_string();
                    this.open_source_query(q, window, cx);
                })),
            )
            .child(
                pill("pw-file", Some("folder-open"), "Local file…", cx).on_click(cx.listener(
                    |this, _, window, cx| {
                        this.pick_local_files(false, window, cx);
                    },
                )),
            )
    }

    fn render_empty_launcher(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = pal(cx);
        let recent = local_library::query_media(&local_library::QueryFilter {
            section: Some(local_library::LibrarySection::RecentlyPlayed),
            sort: Some(local_library::SortOrder::LastPlayedDesc),
            ..Default::default()
        });
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_5()
            .p_6()
            .bg(p.bg)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_2()
                    .child(icon("film").size_10().text_color(p.accent))
                    .child(
                        div()
                            .text_lg()
                            .font_weight(FontWeight::BOLD)
                            .text_color(p.text)
                            .child(tf!("Independent Player Window #{0}", self.session_id)),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(p.text2)
                            .child(t("Dedicated libmpv engine, queue, audio, subtitles, speed, volume and fullscreen.")),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .w(px(520.))
                    .max_w_full()
                    .child(
                        div()
                            .flex_1()
                            .h_10()
                            .px_3()
                            .flex()
                            .items_center()
                            .rounded_lg()
                            .border_1()
                            .border_color(p.border)
                            .bg(p.surface)
                            .child(Input::new(&self.source_input).appearance(false).cleanable(true)),
                    )
                    .child(
                        pill("pw-empty-play", Some("play"), "Open URL", cx).on_click(cx.listener(
                            |this, _, window, cx| {
                                let q = this.source_input.read(cx).value().to_string();
                                this.open_source_query(q, window, cx);
                            },
                        )),
                    )
                    .child(
                        pill("pw-empty-local", Some("folder-open"), "Local File…", cx).on_click(
                            cx.listener(|this, _, window, cx| {
                                this.pick_local_files(false, window, cx);
                            }),
                        ),
                    ),
            )
            .when(!recent.is_empty(), |d| {
                d.child(
                    div()
                        .w(px(520.))
                        .max_w_full()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .p_3()
                        .rounded_xl()
                        .bg(p.surface)
                        .border_1()
                        .border_color(p.border)
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(p.text2)
                                .child(t("RECENT LOCAL MEDIA")),
                        )
                        .children(recent.into_iter().take(5).map(|m| {
                            let item = m.to_video_item();
                            let title = m.title.clone();
                            let meta = m.subtitle_label();
                            let id = m.id;
                            div()
                                .id(("pw-rec", id as u64))
                                .flex()
                                .items_center()
                                .gap_3()
                                .px_2()
                                .py_1p5()
                                .rounded_lg()
                                .cursor_pointer()
                                .hover(move |s| s.bg(p.hover))
                                .child(
                                    icon(if m.is_audio() { "music" } else { "film" })
                                        .size_4()
                                        .text_color(p.accent),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .truncate()
                                        .text_sm()
                                        .text_color(p.text)
                                        .child(title),
                                )
                                .child(div().text_xs().text_color(p.text2).child(meta))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.play_item_in_session(item.clone(), None, cx);
                                    window.focus(&this.focus, cx);
                                }))
                        })),
                )
            })
    }

    fn render_queue_drawer(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = pal(cx);
        let (queue, pos) = {
            let r = self.player.read(cx);
            (r.queue.clone(), r.queue_pos)
        };
        let mut list = div()
            .id("pw-queue-list")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .py_1();

        if queue.is_empty() {
            list = list.child(
                div()
                    .p_4()
                    .text_sm()
                    .text_color(p.text2)
                    .child(t("Queue is empty for this window.")),
            );
        } else {
            for (i, v) in queue.iter().enumerate() {
                let pl = self.player.clone();
                let current = pos == Some(i);
                let extra = if current {
                    Vec::new()
                } else {
                    let pr = self.player.clone();
                    vec![crate::ui::app::MenuItem::new(
                        "x",
                        t("Remove from queue"),
                        move |_, cx| {
                            pr.update(cx, |p, cx| {
                                if i < p.queue.len() {
                                    p.queue.remove(i);
                                    if let Some(cur) = p.queue_pos.filter(|c| *c > i) {
                                        p.queue_pos = Some(cur - 1);
                                    }
                                    cx.notify();
                                }
                            });
                        },
                    )]
                };
                list = list.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .px_2()
                        .child(
                            div()
                                .w_5()
                                .text_xs()
                                .text_center()
                                .text_color(if current { p.accent } else { p.text2 })
                                .child(if current { "▶".to_string() } else { (i + 1).to_string() }),
                        )
                        .child(compact_row_with(
                            v,
                            current,
                            Some(Arc::new(move |_, cx: &mut App| {
                                pl.update(cx, |p, cx| p.play_queue_index(i, cx));
                            })),
                            extra,
                            cx,
                        ))
                        .when(!current, |d| {
                            let pr2 = self.player.clone();
                            d.child(
                                icon_button(("pw-q-rm", i as u64), "x", cx).on_click(move |_, _, cx| {
                                    pr2.update(cx, |p, cx| {
                                        if i < p.queue.len() {
                                            p.queue.remove(i);
                                            if let Some(cur) = p.queue_pos.filter(|c| *c > i) {
                                                p.queue_pos = Some(cur - 1);
                                            }
                                            cx.notify();
                                        }
                                    });
                                }),
                            )
                        }),
                );
            }
        }

        div()
            .w(px(320.))
            .flex_none()
            .h_full()
            .flex()
            .flex_col()
            .bg(p.bg)
            .border_l_1()
            .border_color(p.border)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px_3()
                    .py_2()
                    .bg(p.surface)
                    .border_b_1()
                    .border_color(p.border)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(p.text)
                                    .child(t("Window Queue")),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(p.text2)
                                    .child(format!(
                                        "{} / {}",
                                        pos.map(|i| i + 1).unwrap_or(0),
                                        queue.len()
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(
                                icon_button("pw-q-add", "plus", cx)
                                    .tooltip(|w, cx| {
                                        component::tooltip::Tooltip::new(t("Add local files to queue"))
                                            .build(w, cx)
                                    })
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.pick_local_files(true, window, cx);
                                    })),
                            )
                            .child(
                                icon_button("pw-q-shuf", "shuffle", cx).on_click(cx.listener(
                                    |this, _, _, cx| {
                                        this.player.update(cx, |p, cx| p.shuffle_queue(cx));
                                    },
                                )),
                            )
                            .child(
                                icon_button("pw-q-clr", "trash-2", cx).on_click(cx.listener(
                                    |this, _, _, cx| {
                                        this.player.update(cx, |p, cx| p.clear_queue(cx));
                                    },
                                )),
                            ),
                    ),
            )
            .child(list)
    }

    fn render_monitor_bar(&self, cx: &App) -> impl IntoElement {
        let p = pal(cx);
        let u = &self.resource_usage;
        let m = self.player.read(cx).session_metrics();
        let hw = m.hwdec.as_deref().unwrap_or("software");
        let res = if m.width > 0 && m.height > 0 {
            format!("{}x{}@{:.0}", m.width, m.height, m.fps)
        } else {
            "idle".into()
        };
        div()
            .flex()
            .flex_none()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap_3()
            .px_3()
            .py_1()
            .bg(p.surface)
            .border_t_1()
            .border_color(p.border)
            .text_size(px(11.))
            .text_color(p.text2)
            .child(format!(
                "Sessions: {}/{} (engines: {}, HWDec: {})",
                u.active_windows, u.max_windows, u.active_engines, u.hwdec_engines
            ))
            .child(format!(
                "Window #{}: {} [{}] • Cache: {:.1} MB • Drops: {}",
                self.session_id,
                res,
                hw,
                m.cache_bytes as f64 / (1024.0 * 1024.0),
                m.dropped_frames
            ))
            .child(format!(
                "Process CPU: {:.1}% • RAM: {:.0} MB (Peak {:.0} MB) • FrameBuf: {:.1} MB",
                u.cpu_percent, u.memory_mb, u.peak_memory_mb, u.frame_buffer_mb
            ))
    }
}

impl Render for PlayerWindowView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = pal(cx);
        let has_video = self.player.read(cx).video.is_some();
        let is_fs = self.fullscreen || window.is_fullscreen();

        let main_area: AnyElement = if has_video {
            self.player_view.clone().into_any_element()
        } else {
            self.render_empty_launcher(cx).into_any_element()
        };

        div()
            .id(("player-window", self.session_id))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .on_key_up(cx.listener(Self::on_key_up))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| window.focus(&this.focus, cx)),
            )
            .size_full()
            .flex()
            .flex_col()
            .bg(p.bg)
            .when(!is_fs, |d| d.child(self.render_header(window, cx)))
            .when(!is_fs && self.show_source_bar, |d| {
                d.child(self.render_source_bar(cx))
            })
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .child(div().flex_1().min_w_0().h_full().child(main_area))
                    .when(!is_fs && self.show_queue, |d| {
                        d.child(self.render_queue_drawer(cx))
                    }),
            )
            .when(!is_fs && self.show_monitor, |d| {
                d.child(self.render_monitor_bar(cx))
            })
    }
}
