//! Local video & music library page: file/folder import, scanning, thumbnails, playlists, favourites & resume.
use crate::api::json::format_duration;
use crate::i18n::{t as translate, tf};
use crate::local_library::{
    self, LibrarySection, LocalFolder, LocalMedia, LocalPlaylist, MediaTypeFilter, QueryFilter, ScanProgress, SortOrder,
};
use crate::player::controller::{enqueue, player};
use crate::ui::app::{Route, confirm, navigate, open_menu, prompt_text};
use crate::ui::cards::{grid, grid_columns};
use crate::ui::widgets::*;
use crate::ui::*;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use std::sync::Arc;

pub struct LocalMediaPage {
    section: LibrarySection,
    kind: MediaTypeFilter,
    sort: SortOrder,
    grid_view: bool,
    folder_filter: Option<i64>,
    selected_playlist: Option<i64>,
    selected: Option<usize>,
    search: Entity<InputState>,
    items: Vec<LocalMedia>,
    folders: Vec<LocalFolder>,
    playlists: Vec<LocalPlaylist>,
    playlist_tracks: Vec<LocalMedia>,
    counts: (i64, i64, i64, i64),
    scan_progress: Arc<ScanProgress>,
    scan_poll: Option<Task<()>>,
    scroll: ScrollHandle,
    _sub: Subscription,
}

impl LocalMediaPage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(translate("Search local videos and music")));
        let sub = cx.subscribe_in(&search, window, |this, _, ev: &InputEvent, _, cx| {
            if matches!(ev, InputEvent::Change | InputEvent::PressEnter { .. }) {
                this.reload(cx);
            }
        });
        let mut s = Self {
            section: LibrarySection::All,
            kind: MediaTypeFilter::All,
            sort: SortOrder::DateAddedDesc,
            grid_view: true,
            folder_filter: None,
            selected_playlist: None,
            selected: None,
            search,
            items: Vec::new(),
            folders: Vec::new(),
            playlists: Vec::new(),
            playlist_tracks: Vec::new(),
            counts: (0, 0, 0, 0),
            scan_progress: ScanProgress::new(),
            scan_poll: None,
            scroll: ScrollHandle::new(),
            _sub: sub,
        };
        s.reload(cx);
        s
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
        let query = self.search.read(cx).value().to_string();
        self.counts = local_library::counts();
        self.folders = local_library::list_folders();
        self.playlists = local_library::list_playlists();
        if let Some(pid) = self.selected_playlist {
            if !self.playlists.iter().any(|p| p.id == pid) {
                self.selected_playlist = None;
            }
        }
        self.playlist_tracks = self
            .selected_playlist
            .map(local_library::playlist_items)
            .unwrap_or_default();
        let filter = QueryFilter {
            section: Some(self.section),
            kind: Some(self.kind),
            search: query,
            sort: Some(self.sort),
            folder_id: self.folder_filter,
        };
        self.items = local_library::query_media(&filter);
        if self.items.is_empty() {
            self.selected = None;
        } else if let Some(idx) = self.selected {
            self.selected = Some(idx.min(self.items.len() - 1));
        }
        cx.notify();
    }

    /// Executes a `LocalLibrary` keyboard shortcut on the active list.
    pub fn handle_shortcut(&mut self, action: crate::shortcuts::ShortcutAction, window: &mut Window, cx: &mut Context<Self>) -> bool {
        use crate::shortcuts::ShortcutAction;
        match action {
            ShortcutAction::LocalSearch => {
                let fh = self.search.read(cx).focus_handle(cx);
                window.focus(&fh, cx);
                true
            }
            ShortcutAction::LocalNext => {
                if self.items.is_empty() {
                    return false;
                }
                let next = match self.selected {
                    None => 0,
                    Some(i) => (i + 1) % self.items.len(),
                };
                self.selected = Some(next);
                cx.notify();
                true
            }
            ShortcutAction::LocalPrev => {
                if self.items.is_empty() {
                    return false;
                }
                let prev = match self.selected {
                    None => self.items.len() - 1,
                    Some(i) => (i + self.items.len() - 1) % self.items.len(),
                };
                self.selected = Some(prev);
                cx.notify();
                true
            }
            ShortcutAction::LocalPlay => {
                if self.items.is_empty() {
                    return false;
                }
                let idx = self.selected.unwrap_or(0).min(self.items.len() - 1);
                Self::play_list(&self.items, idx, None, false, window, cx);
                true
            }
            ShortcutAction::LocalPlayAll => {
                if self.items.is_empty() {
                    return false;
                }
                Self::play_list(&self.items, 0, None, false, window, cx);
                true
            }
            ShortcutAction::LocalFavourite => {
                if self.items.is_empty() {
                    return false;
                }
                let idx = self.selected.unwrap_or(0).min(self.items.len() - 1);
                let id = self.items[idx].id;
                let fav = local_library::toggle_favorite(id);
                self.reload(cx);
                toast(cx, translate(if fav { "Added to favourites" } else { "Removed from favourites" }));
                true
            }
            _ => false,
        }
    }

    fn start_scan_poll(&mut self, cx: &mut Context<Self>) {
        self.scan_poll = Some(cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(std::time::Duration::from_millis(250)).await;
            let running = this
                .update(cx, |page, cx| {
                    let snap = page.scan_progress.snapshot();
                    page.reload(cx);
                    if !snap.running {
                        page.scan_poll = None;
                        if snap.cancelled {
                            toast(cx, translate("Scan cancelled"));
                        } else if let Some(err) = snap.last_error {
                            toast(cx, err);
                        } else {
                            toast(cx, tf!("Scan finished: {0} indexed", snap.imported));
                        }
                    }
                    snap.running
                })
                .unwrap_or(false);
            if !running {
                break;
            }
        }));
    }

    fn import_files(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("Select video or audio files".into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else { return };
            let ids = blocking(move || local_library::import_files(&paths)).await;
            let _ = this.update(cx, |page, cx| {
                page.reload(cx);
                toast(cx, tf!("Imported {0} local media items", ids.len()));
            });
        })
        .detach();
    }

    fn add_folder(&mut self, cx: &mut Context<Self>) {
        if self.scan_progress.is_running() {
            toast(cx, translate("A library scan is already running"));
            return;
        }
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Choose media folder to scan".into()),
        });
        let progress = self.scan_progress.clone();
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else { return };
            let Some(dir) = paths.into_iter().next() else { return };
            let Some(folder) = local_library::add_folder(&dir, true) else { return };
            let fid = folder.id;
            progress.running.store(true, std::sync::atomic::Ordering::SeqCst);
            let _ = this.update(cx, |page, cx| {
                page.reload(cx);
                page.start_scan_poll(cx);
                cx.notify();
            });
            blocking(move || local_library::scan_folder(fid, &progress)).await;
        })
        .detach();
    }

    fn rescan_folder(&mut self, folder_id: i64, cx: &mut Context<Self>) {
        if self.scan_progress.is_running() {
            toast(cx, translate("A library scan is already running"));
            return;
        }
        let progress = self.scan_progress.clone();
        progress.running.store(true, std::sync::atomic::Ordering::SeqCst);
        self.start_scan_poll(cx);
        cx.spawn(async move |_, _| {
            blocking(move || local_library::scan_folder(folder_id, &progress)).await;
        })
        .detach();
    }

    fn rescan_all(&mut self, cx: &mut Context<Self>) {
        if self.scan_progress.is_running() {
            toast(cx, translate("A library scan is already running"));
            return;
        }
        let progress = self.scan_progress.clone();
        progress.running.store(true, std::sync::atomic::Ordering::SeqCst);
        self.start_scan_poll(cx);
        cx.spawn(async move |_, _| {
            blocking(move || local_library::rescan_all(&progress)).await;
        })
        .detach();
    }

    fn play_list(list: &[LocalMedia], start_idx: usize, start_secs: Option<f64>, shuffle: bool, window: &mut Window, cx: &mut App) {
        if list.is_empty() {
            return;
        }
        let mut queue: Vec<_> = list.iter().filter(|m| !m.missing).map(LocalMedia::to_video_item).collect();
        if queue.is_empty() {
            toast(cx, translate("Selected media files are missing"));
            return;
        }
        let target_id = list.get(start_idx).map(|m| local_library::video_id(m.id)).unwrap_or_else(|| queue[0].id.clone());
        let mut idx = queue.iter().position(|v| v.id == target_id).unwrap_or(0);
        if shuffle && queue.len() > 1 {
            use rand::seq::SliceRandom;
            let first = queue.remove(idx);
            queue.shuffle(&mut rand::rng());
            queue.insert(0, first);
            idx = 0;
        }
        let id = queue[idx].id.clone();
        player(cx).update(cx, |p, cx| {
            p.set_playlist_queue(queue, idx, None, false, shuffle, cx);
        });
        navigate(Route::Watch { id, playlist: Some("localmedia".into()), start: start_secs }, window, cx);
    }

    fn open_item_menu(item: LocalMedia, pos: Point<Pixels>, view: Entity<Self>, window: &mut Window, cx: &mut App) {
        let vid = item.to_video_item();
        let mid = item.id;
        let path = item.path.clone();
        let fav = item.favorite;
        let mut menu_items = vec![
            crate::ui::app::MenuItem::new("play", translate("Play from start"), {
                let single = [item.clone()];
                move |window, cx| Self::play_list(&single, 0, Some(0.0), false, window, cx)
            }),
            crate::ui::app::MenuItem::new("app-window", translate("Open in new player window"), {
                let item_win = item.clone();
                move |_, cx| crate::window_manager::open_local_window(item_win.clone(), None, cx)
            }),
            crate::ui::app::MenuItem::new("list-video", translate("Add to queue"), move |_, cx| {
                enqueue(vid.clone(), cx);
                toast(cx, translate("Added to queue"));
            }),
            crate::ui::app::MenuItem::new("heart", translate(if fav { "Remove from favourites" } else { "Add to favourites" }), {
                let view = view.clone();
                move |_, cx| {
                    local_library::toggle_favorite(mid);
                    view.update(cx, |p, cx| p.reload(cx));
                }
            }),
        ];
        for pl in local_library::list_playlists() {
            let pl_id = pl.id;
            menu_items.push(crate::ui::app::MenuItem::new("list-plus", tf!("Add to {0}", pl.name), move |_, cx| {
                local_library::add_to_playlist(pl_id, mid);
                toast(cx, translate("Saved to playlist"));
            }));
        }
        menu_items.push(crate::ui::app::MenuItem::new("plus", translate("Add to new playlist…"), {
            let view = view.clone();
            move |window, cx| {
                let view = view.clone();
                prompt_text("New playlist", "Playlist name", window, cx, move |name, _, cx| {
                    let pid = local_library::create_playlist(&name);
                    if pid > 0 {
                        local_library::add_to_playlist(pid, mid);
                        view.update(cx, |p, cx| p.reload(cx));
                        toast(cx, translate("Saved to playlist"));
                    }
                });
            }
        }));
        menu_items.push(crate::ui::app::MenuItem::new("folder-open", translate("Reveal in Explorer"), move |_, cx| {
            crate::ui::app::reveal_in_folder(&path, cx);
        }));
        menu_items.push(crate::ui::app::MenuItem::new("trash-2", translate("Remove from library"), {
            let view = view.clone();
            move |_, cx| {
                local_library::remove_media(mid);
                view.update(cx, |p, cx| p.reload(cx));
                toast(cx, translate("Removed from library (original file untouched)"));
            }
        }));
        open_menu(pos, menu_items, window, cx);
    }

    fn sort_label(s: SortOrder) -> &'static str {
        match s {
            SortOrder::DateAddedDesc => "Recently added",
            SortOrder::TitleAsc => "Title A–Z",
            SortOrder::DurationDesc => "Longest",
            SortOrder::LastPlayedDesc => "Recently played",
            SortOrder::SizeDesc => "Largest file",
            SortOrder::ResolutionDesc => "Highest resolution",
        }
    }

    fn render_scan_banner(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let snap = self.scan_progress.snapshot();
        if !snap.running {
            return None;
        }
        let p = pal(cx);
        let pct = if snap.discovered > 0 {
            (snap.processed as f32 / snap.discovered as f32).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let progress = self.scan_progress.clone();
        Some(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .p_4()
                .rounded_xl()
                .bg(p.surface)
                .border_1()
                .border_color(p.border)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(spinner(cx))
                                .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).text_color(p.text).child(format!("Scanning {}", snap.current_folder))),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_3()
                                .child(div().text_xs().text_color(p.text2).child(format!("{} / {} files", snap.processed, snap.discovered)))
                                .child(pill("lm-cancel-scan", Some("x"), "Cancel", cx).on_click(move |_, _, _| {
                                    progress.cancel();
                                })),
                        ),
                )
                .child(
                    div()
                        .h(px(4.))
                        .w_full()
                        .rounded_full()
                        .bg(p.chip)
                        .overflow_hidden()
                        .child(div().h_full().w(relative(pct)).bg(p.accent)),
                )
                .into_any_element(),
        )
    }

    fn render_media_card(&self, item: &LocalMedia, idx: usize, list: &[LocalMedia], w: Pixels, cx: &mut Context<Self>) -> AnyElement {
        let p = pal(cx);
        let h = w * (9. / 16.);
        let list_owned = list.to_vec();
        let item_clone = item.clone();
        let menu_item = item.clone();
        let view = cx.entity();
        let mid = item.id;
        let thumb_exists = !item.thumb_path.is_empty() && std::path::Path::new(&item.thumb_path).is_file();
        let resume_frac = if item.duration_secs > 1.0 && item.progress_secs >= 2.0 {
            Some((item.progress_secs / item.duration_secs).clamp(0.03, 1.0) as f32)
        } else {
            None
        };
        let dur_text = (item.duration_secs > 0.0).then(|| format_duration(item.duration_secs.round() as u64));

        let is_selected = self.selected == Some(idx);

        div()
            .id(SharedString::from(format!("lm-card-{}", item.id)))
            .flex()
            .flex_col()
            .gap_2()
            .w(w)
            .p_1()
            .rounded(px(p.card_radius))
            .when(is_selected, |d| d.bg(p.selection).border_1().border_color(p.accent))
            .cursor_pointer()
            .on_click(move |_, window, cx| Self::play_list(&list_owned, idx, None, false, window, cx))
            .on_mouse_down(MouseButton::Right, move |ev: &MouseDownEvent, window, cx| {
                cx.stop_propagation();
                Self::open_item_menu(item_clone.clone(), ev.position, view.clone(), window, cx);
            })
            .child(
                div()
                    .relative()
                    .w(w)
                    .h(h)
                    .rounded(px(p.thumb_radius))
                    .overflow_hidden()
                    .bg(p.surface)
                    .when(thumb_exists, |d| {
                        d.child(img(SharedString::from(local_library::file_url(std::path::Path::new(&item.thumb_path)))).size_full().object_fit(ObjectFit::Cover))
                    })
                    .when(!thumb_exists, |d| {
                        d.child(
                            div()
                                .size_full()
                                .flex()
                                .flex_col()
                                .items_center()
                                .justify_center()
                                .gap_1()
                                .bg(p.surface2)
                                .child(icon(if item.is_audio() { "music" } else { "film" }).size_8().text_color(p.accent))
                                .child(div().text_xs().text_color(p.text2).child(item.container.to_ascii_uppercase())),
                        )
                    })
                    .child(
                        div()
                            .absolute()
                            .top_2()
                            .left_2()
                            .px_2()
                            .py_0p5()
                            .rounded_md()
                            .bg(hsla(0., 0., 0., 0.72))
                            .text_xs()
                            .text_color(white())
                            .child(item.quality_badge()),
                    )
                    .when(item.missing, |d| {
                        d.child(
                            div()
                                .absolute()
                                .top_2()
                                .right_2()
                                .px_2()
                                .py_0p5()
                                .rounded_md()
                                .bg(rgb(0xdc2626))
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(white())
                                .child("Missing"),
                        )
                    })
                    .when(!item.missing && item.favorite, |d| {
                        d.child(
                            div()
                                .absolute()
                                .top_2()
                                .right_2()
                                .p_1()
                                .rounded_full()
                                .bg(hsla(0., 0., 0., 0.65))
                                .child(icon("heart").size_3p5().text_color(p.accent)),
                        )
                    })
                    .when_some(dur_text, |d, dt| {
                        d.child(
                            div()
                                .absolute()
                                .bottom_2()
                                .right_2()
                                .px_1p5()
                                .py_0p5()
                                .rounded_sm()
                                .bg(hsla(0., 0., 0., 0.8))
                                .text_xs()
                                .text_color(white())
                                .child(dt),
                        )
                    })
                    .when_some(resume_frac, |d, f| {
                        d.child(div().absolute().bottom_0().left_0().right_0().h(px(3.)).bg(hsla(0., 0., 1., 0.25)).child(div().h_full().w(relative(f)).bg(p.accent)))
                    }),
            )
            .child(
                div()
                    .flex()
                    .items_start()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).text_color(p.text).truncate().child(item.title.clone()))
                            .when(!item.subtitle_label().is_empty(), |d| {
                                d.child(div().text_xs().text_color(p.text2).truncate().child(item.subtitle_label()))
                            })
                            .when(item.progress_secs >= 2.0, |d| {
                                d.child(div().text_xs().text_color(p.accent).child(format!("Resume at {}", format_duration(item.progress_secs.round() as u64))))
                            }),
                    )
                    .child(
                        div()
                            .id(SharedString::from(format!("lm-cm-{mid}")))
                            .p_1()
                            .rounded_full()
                            .cursor_pointer()
                            .hover(move |s| s.bg(p.hover))
                            .child(icon("ellipsis-vertical").size_4().text_color(p.text2))
                            .on_click({
                                let view = cx.entity();
                                move |ev: &ClickEvent, window, cx| {
                                    cx.stop_propagation();
                                    Self::open_item_menu(menu_item.clone(), ev.position(), view.clone(), window, cx);
                                }
                            }),
                    ),
            )
            .into_any_element()
    }

    fn render_media_row(&self, item: &LocalMedia, idx: usize, list: &[LocalMedia], cx: &mut Context<Self>) -> AnyElement {
        let p = pal(cx);
        let list_owned = list.to_vec();
        let item_clone = item.clone();
        let menu_item = item.clone();
        let view = cx.entity();
        let mid = item.id;
        let thumb_exists = !item.thumb_path.is_empty() && std::path::Path::new(&item.thumb_path).is_file();
        let dur_text = if item.duration_secs > 0.0 { format_duration(item.duration_secs.round() as u64) } else { "—".into() };
        let size_text = if item.file_size > 0 { format!("{:.1} MB", item.file_size as f64 / 1_048_576.0) } else { String::new() };

        let is_selected = self.selected == Some(idx);

        div()
            .id(SharedString::from(format!("lm-row-{mid}")))
            .flex()
            .items_center()
            .gap_3()
            .px_3()
            .py_2()
            .rounded(px(p.card_radius))
            .bg(if is_selected { p.selection } else { p.surface })
            .when(is_selected, |d| d.border_1().border_color(p.accent))
            .cursor_pointer()
            .hover(move |s| s.bg(p.hover))
            .on_click(move |_, window, cx| Self::play_list(&list_owned, idx, None, false, window, cx))
            .on_mouse_down(MouseButton::Right, move |ev: &MouseDownEvent, window, cx| {
                cx.stop_propagation();
                Self::open_item_menu(item_clone.clone(), ev.position, view.clone(), window, cx);
            })
            .child(
                div()
                    .w(px(76.))
                    .h(px(44.))
                    .flex_none()
                    .rounded_lg()
                    .overflow_hidden()
                    .bg(p.surface2)
                    .when(thumb_exists, |d| {
                        d.child(img(SharedString::from(local_library::file_url(std::path::Path::new(&item.thumb_path)))).size_full().object_fit(ObjectFit::Cover))
                    })
                    .when(!thumb_exists, |d| {
                        d.child(div().size_full().flex().items_center().justify_center().child(icon(if item.is_audio() { "music" } else { "film" }).size_5().text_color(p.accent)))
                    }),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).text_color(p.text).truncate().child(item.title.clone()))
                    .child(div().text_xs().text_color(p.text2).truncate().child(item.subtitle_label())),
            )
            .when(item.missing, |d| {
                d.child(div().px_2().py_0p5().rounded_md().bg(rgb(0xdc2626)).text_xs().text_color(white()).child("Missing"))
            })
            .child(div().px_2().py_0p5().rounded_md().bg(p.chip).text_xs().text_color(p.text2).child(item.quality_badge()))
            .when(!size_text.is_empty(), |d| d.child(div().text_xs().text_color(p.text3).child(size_text)))
            .child(div().w(px(56.)).text_right().text_xs().text_color(p.text2).child(dur_text))
            .child(
                div()
                    .id(SharedString::from(format!("lm-rfav-{mid}")))
                    .p_1()
                    .rounded_full()
                    .cursor_pointer()
                    .child(icon("heart").size_4().text_color(if item.favorite { p.accent } else { p.text3 }))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        local_library::toggle_favorite(mid);
                        this.reload(cx);
                    })),
            )
            .child(
                div()
                    .id(SharedString::from(format!("lm-rmore-{mid}")))
                    .p_1()
                    .rounded_full()
                    .cursor_pointer()
                    .child(icon("ellipsis-vertical").size_4().text_color(p.text2))
                    .on_click({
                        let view = cx.entity();
                        move |ev: &ClickEvent, window, cx| {
                            cx.stop_propagation();
                            Self::open_item_menu(menu_item.clone(), ev.position(), view.clone(), window, cx);
                        }
                    }),
            )
            .into_any_element()
    }

    fn render_folders(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = pal(cx);
        if self.folders.is_empty() {
            return div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_3()
                .py_16()
                .child(icon("hard-drive").size(px(40.)).text_color(p.text3))
                .child(div().text_base().font_weight(FontWeight::SEMIBOLD).text_color(p.text).child("No media folders yet"))
                .child(div().text_sm().text_color(p.text2).child("Add a folder to index local videos and music (nested folders supported; hidden/system dirs skipped)."))
                .child(pill("lm-f-add-empty", Some("plus"), "Add folder", cx).on_click(cx.listener(|this, _, _, cx| this.add_folder(cx))))
                .into_any_element();
        }
        div()
            .flex()
            .flex_col()
            .gap_3()
            .children(self.folders.iter().map(|f| {
                let fid = f.id;
                let rec = f.recursive;
                let path = f.path.clone();
                div()
                    .id(SharedString::from(format!("lm-fld-{fid}")))
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_4()
                    .p_4()
                    .rounded_xl()
                    .bg(p.surface)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .flex_1()
                            .min_w(px(240.))
                            .child(icon("folder-open").size_6().text_color(if f.available { p.accent } else { rgb(0xf59e0b).into() }))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .min_w_0()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).text_color(p.text).child(f.name.clone()))
                                            .child(
                                                div()
                                                    .px_2()
                                                    .py_0p5()
                                                    .rounded_md()
                                                    .bg(if f.available { p.chip } else { hsla(0.1, 0.9, 0.5, 0.2) })
                                                    .text_xs()
                                                    .text_color(if f.available { p.text2 } else { rgb(0xfbbf24).into() })
                                                    .child(if f.available { format!("{} items", f.file_count) } else { "Unavailable drive / folder".into() }),
                                            ),
                                    )
                                    .child(div().text_xs().text_color(p.text2).truncate().child(f.path.clone())),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .child(
                                pill(SharedString::from(format!("lm-frec-{fid}")), None, if rec { "Nested: On" } else { "Nested: Off" }, cx).on_click(
                                    cx.listener(move |this, _, _, cx| {
                                        local_library::set_folder_recursive(fid, !rec);
                                        this.reload(cx);
                                    }),
                                ),
                            )
                            .child(
                                pill(SharedString::from(format!("lm-fview-{fid}")), Some("search"), "View items", cx).on_click(
                                    cx.listener(move |this, _, _, cx| {
                                        this.folder_filter = Some(fid);
                                        this.section = LibrarySection::All;
                                        this.reload(cx);
                                    }),
                                ),
                            )
                            .child(
                                pill(SharedString::from(format!("lm-frescan-{fid}")), Some("refresh-cw"), "Rescan", cx).on_click(
                                    cx.listener(move |this, _, _, cx| this.rescan_folder(fid, cx)),
                                ),
                            )
                            .child(
                                pill(SharedString::from(format!("lm-fopen-{fid}")), Some("external-link"), "Open", cx).on_click(move |_, _, cx| {
                                    crate::ui::app::reveal_in_folder(&path, cx);
                                }),
                            )
                            .child(
                                pill(SharedString::from(format!("lm-fdel-{fid}")), Some("trash-2"), "Remove", cx).on_click({
                                    let view = cx.entity();
                                    let name = f.name.clone();
                                    move |_, window, cx| {
                                        let view = view.clone();
                                        confirm(
                                            "Remove folder from library?",
                                            &format!("Remove \"{name}\" from TiyaTube's index? Original files on disk are never deleted."),
                                            "Remove",
                                            window,
                                            cx,
                                            move |_, cx| {
                                                local_library::remove_folder(fid);
                                                view.update(cx, |p, cx| {
                                                    if p.folder_filter == Some(fid) {
                                                        p.folder_filter = None;
                                                    }
                                                    p.reload(cx);
                                                });
                                            },
                                        );
                                    }
                                }),
                            ),
                    )
                    .into_any_element()
            }))
            .into_any_element()
    }

    fn render_playlists(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = pal(cx);
        let selected = self.selected_playlist.and_then(|id| self.playlists.iter().find(|pl| pl.id == id).cloned());
        if let Some(pl) = selected {
            let pid = pl.id;
            let pl_name = pl.name.clone();
            let tracks = self.playlist_tracks.clone();
            let t_play = tracks.clone();
            let t_shuf = tracks.clone();
            return div()
                .flex()
                .flex_col()
                .gap_4()
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_3()
                                .child(pill("lm-pl-back", Some("arrow-left"), "All playlists", cx).on_click(cx.listener(|this, _, _, cx| {
                                    this.selected_playlist = None;
                                    this.reload(cx);
                                })))
                                .child(div().text_lg().font_weight(FontWeight::BOLD).text_color(p.text).child(pl_name.clone()))
                                .child(div().text_sm().text_color(p.text2).child(format!("{} items", tracks.len()))),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap_2()
                                .when(!tracks.is_empty(), |d| {
                                    d.child(pill("lm-pl-play", Some("play"), "Play all", cx).on_click(move |_, window, cx| {
                                        Self::play_list(&t_play, 0, None, false, window, cx);
                                    }))
                                    .child(pill("lm-pl-shuf", None, "Shuffle", cx).on_click(move |_, window, cx| {
                                        Self::play_list(&t_shuf, 0, None, true, window, cx);
                                    }))
                                })
                                .child(pill("lm-pl-ren", None, "Rename", cx).on_click({
                                    let view = cx.entity();
                                    move |_, window, cx| {
                                        let view = view.clone();
                                        prompt_text("Rename playlist", "Playlist name", window, cx, move |name, _, cx| {
                                            local_library::rename_playlist(pid, &name);
                                            view.update(cx, |p, cx| p.reload(cx));
                                        });
                                    }
                                }))
                                .child(pill("lm-pl-del", Some("trash-2"), "Delete", cx).on_click({
                                    let view = cx.entity();
                                    move |_, window, cx| {
                                        let view = view.clone();
                                        confirm("Delete playlist?", &format!("Delete \"{pl_name}\"? Original media files stay untouched."), "Delete", window, cx, move |_, cx| {
                                            local_library::delete_playlist(pid);
                                            view.update(cx, |p, cx| {
                                                p.selected_playlist = None;
                                                p.reload(cx);
                                            });
                                        });
                                    }
                                })),
                        ),
                )
                .when(tracks.is_empty(), |d| {
                    d.child(div().py_10().text_sm().text_color(p.text2).child("This playlist is empty. Right-click or open the menu on any local video/audio item to add it here."))
                })
                .children(tracks.iter().enumerate().map(|(idx, item)| {
                    let mid = item.id;
                    let t_list = tracks.clone();
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(div().flex_1().min_w_0().child(self.render_media_row(item, idx, &t_list, cx)))
                        .child(
                            pill(SharedString::from(format!("lm-pu-{mid}")), Some("chevron-up"), "", cx).on_click(cx.listener(move |this, _, _, cx| {
                                local_library::move_playlist_item(pid, mid, -1);
                                this.reload(cx);
                            })),
                        )
                        .child(
                            pill(SharedString::from(format!("lm-pd-{mid}")), Some("chevron-down"), "", cx).on_click(cx.listener(move |this, _, _, cx| {
                                local_library::move_playlist_item(pid, mid, 1);
                                this.reload(cx);
                            })),
                        )
                        .child(
                            pill(SharedString::from(format!("lm-pr-{mid}")), Some("x"), "", cx).on_click(cx.listener(move |this, _, _, cx| {
                                local_library::remove_from_playlist(pid, mid);
                                this.reload(cx);
                            })),
                        )
                }))
                .into_any_element();
        }

        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div().flex().items_center().justify_between().child(div().text_sm().text_color(p.text2).child("Create and play custom playlists of local videos and music.")).child(
                    pill("lm-pl-new", Some("plus"), "New playlist", cx).on_click({
                        let view = cx.entity();
                        move |_, window, cx| {
                            let view = view.clone();
                            prompt_text("New playlist", "Playlist name", window, cx, move |name, _, cx| {
                                local_library::create_playlist(&name);
                                view.update(cx, |p, cx| p.reload(cx));
                            });
                        }
                    }),
                ),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_4()
                    .children(self.playlists.iter().map(|pl| {
                        let pid = pl.id;
                        let thumb_ok = !pl.thumbnail.is_empty() && std::path::Path::new(&pl.thumbnail).is_file();
                        div()
                            .id(SharedString::from(format!("lm-pl-card-{pid}")))
                            .w(px(260.))
                            .p_3()
                            .rounded_xl()
                            .bg(p.surface)
                            .cursor_pointer()
                            .hover(move |s| s.bg(p.hover))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.selected_playlist = Some(pid);
                                this.reload(cx);
                            }))
                            .child(
                                div()
                                    .h(px(140.))
                                    .rounded_lg()
                                    .overflow_hidden()
                                    .bg(p.surface2)
                                    .mb_2()
                                    .when(thumb_ok, |d| {
                                        d.child(img(SharedString::from(local_library::file_url(std::path::Path::new(&pl.thumbnail)))).size_full().object_fit(ObjectFit::Cover))
                                    })
                                    .when(!thumb_ok, |d| {
                                        d.child(div().size_full().flex().items_center().justify_center().child(icon("list-video").size_8().text_color(p.accent)))
                                    }),
                            )
                            .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).text_color(p.text).truncate().child(pl.name.clone()))
                            .child(div().text_xs().text_color(p.text2).child(format!("{} items", pl.count)))
                    })),
            )
            .into_any_element()
    }
}

impl Render for LocalMediaPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = pal(cx);
        let width = content_width(cx);
        let (_, w) = grid_columns(width, 250.0, window.rem_size());
        let (videos_n, audio_n, folders_n, missing_n) = self.counts;
        let in_media_tab = !matches!(self.section, LibrarySection::Playlists | LibrarySection::Folders);

        let nav_pill = |id: &'static str, label: &'static str, sec: LibrarySection, active: bool, cx: &mut Context<Self>| {
            let p = pal(cx);
            div()
                .id(id)
                .px_3()
                .py_1p5()
                .rounded_full()
                .cursor_pointer()
                .text_sm()
                .font_weight(FontWeight::MEDIUM)
                .bg(if active { p.chip_active_bg } else { p.chip })
                .text_color(if active { p.chip_active_fg } else { p.text })
                .when(!active, |d| d.hover(move |s| s.bg(p.hover)))
                .child(label)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.section = sec;
                    this.selected_playlist = None;
                    this.reload(cx);
                }))
        };

        let type_pill = |id: &'static str, label: &'static str, k: MediaTypeFilter, active: bool, cx: &mut Context<Self>| {
            let p = pal(cx);
            div()
                .id(id)
                .px_3()
                .py_1()
                .rounded_full()
                .cursor_pointer()
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .bg(if active { p.accent } else { p.chip })
                .text_color(if active { white() } else { p.text })
                .child(label)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.kind = k;
                    this.reload(cx);
                }))
        };

        let scan_banner = self.render_scan_banner(cx);
        let items_snapshot = self.items.clone();
        let list_play = items_snapshot.clone();
        let list_shuf = items_snapshot.clone();

        let body: AnyElement = match self.section {
            LibrarySection::Folders => self.render_folders(cx),
            LibrarySection::Playlists => self.render_playlists(cx),
            _ => {
                if items_snapshot.is_empty() {
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap_3()
                        .py_16()
                        .child(icon("film").size(px(44.)).text_color(p.text3))
                        .child(div().text_base().font_weight(FontWeight::SEMIBOLD).text_color(p.text).child("No matching local media"))
                        .child(div().text_sm().text_color(p.text2).child("Import individual video/audio files or scan a media folder (MP4, MKV, MOV, AVI, WebM, MP3, FLAC, WAV, AAC, M4A)."))
                        .child(
                            div()
                                .flex()
                                .gap_3()
                                .child(pill("lm-e-imp", Some("plus"), "Import files", cx).on_click(cx.listener(|this, _, _, cx| this.import_files(cx))))
                                .child(pill("lm-e-fld", Some("folder-open"), "Add folder", cx).on_click(cx.listener(|this, _, _, cx| this.add_folder(cx)))),
                        )
                        .into_any_element()
                } else if self.grid_view {
                    let cards: Vec<AnyElement> = items_snapshot
                        .iter()
                        .enumerate()
                        .map(|(i, item)| self.render_media_card(item, i, &items_snapshot, w, cx))
                        .collect();
                    grid(cards, width).into_any_element()
                } else {
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .children(items_snapshot.iter().enumerate().map(|(i, item)| self.render_media_row(item, i, &items_snapshot, cx)))
                        .into_any_element()
                }
            }
        };

        page_scroll("lm-scroll", &self.scroll).child(
            div()
                .flex()
                .flex_col()
                .gap_5()
                .px_6()
                .pt_6()
                .pb_24()
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap_4()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(section_title("Local Media Library", cx))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(p.text2)
                                        .child(format!(
                                            "{videos_n} videos · {audio_n} music tracks · {folders_n} folders{}",
                                            if missing_n > 0 { format!(" · {missing_n} missing") } else { String::new() }
                                        )),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap_2()
                                .child(pill("lm-imp-files", Some("plus"), "Import files", cx).on_click(cx.listener(|this, _, _, cx| this.import_files(cx))))
                                .child(pill("lm-add-fld", Some("folder-open"), "Add folder", cx).on_click(cx.listener(|this, _, _, cx| this.add_folder(cx))))
                                .child(pill("lm-rescan-all", Some("refresh-cw"), "Rescan all", cx).on_click(cx.listener(|this, _, _, cx| this.rescan_all(cx))))
                                .when(in_media_tab && !items_snapshot.is_empty(), |d| {
                                    d.child(pill("lm-play-all", Some("play"), "Play all", cx).on_click(move |_, window, cx| {
                                        Self::play_list(&list_play, 0, None, false, window, cx);
                                    }))
                                    .child(pill("lm-shuf-all", None, "Shuffle", cx).on_click(move |_, window, cx| {
                                        Self::play_list(&list_shuf, 0, None, true, window, cx);
                                    }))
                                }),
                        ),
                )
                .children(scan_banner)
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap_2()
                                .child(nav_pill("lm-tab-all", "All Media", LibrarySection::All, self.section == LibrarySection::All, cx))
                                .child(nav_pill("lm-tab-rec", "Recently Played", LibrarySection::RecentlyPlayed, self.section == LibrarySection::RecentlyPlayed, cx))
                                .child(nav_pill("lm-tab-fav", "Favourites", LibrarySection::Favourites, self.section == LibrarySection::Favourites, cx))
                                .child(nav_pill("lm-tab-pl", "Playlists", LibrarySection::Playlists, self.section == LibrarySection::Playlists, cx))
                                .child(nav_pill("lm-tab-fld", "Folders", LibrarySection::Folders, self.section == LibrarySection::Folders, cx)),
                        )
                        .when(in_media_tab, |d| {
                            d.child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap_2()
                                    .when_some(self.folder_filter, |d, _| {
                                        d.child(pill("lm-clear-fld", Some("x"), "Folder filter", cx).on_click(cx.listener(|this, _, _, cx| {
                                            this.folder_filter = None;
                                            this.reload(cx);
                                        })))
                                    })
                                    .child(type_pill("lm-k-all", "All", MediaTypeFilter::All, self.kind == MediaTypeFilter::All, cx))
                                    .child(type_pill("lm-k-vid", "Videos", MediaTypeFilter::Video, self.kind == MediaTypeFilter::Video, cx))
                                    .child(type_pill("lm-k-aud", "Music", MediaTypeFilter::Audio, self.kind == MediaTypeFilter::Audio, cx))
                                    .child(
                                        div()
                                            .w(px(220.))
                                            .px_3()
                                            .py_1()
                                            .rounded_full()
                                            .border_1()
                                            .border_color(p.border)
                                            .bg(p.bg)
                                            .child(Input::new(&self.search).appearance(false)),
                                    )
                                    .child(
                                        pill("lm-sort", Some("sliders-horizontal"), Self::sort_label(self.sort), cx).on_click(cx.listener(|this, _, _, cx| {
                                            this.sort = match this.sort {
                                                SortOrder::DateAddedDesc => SortOrder::TitleAsc,
                                                SortOrder::TitleAsc => SortOrder::DurationDesc,
                                                SortOrder::DurationDesc => SortOrder::LastPlayedDesc,
                                                SortOrder::LastPlayedDesc => SortOrder::SizeDesc,
                                                SortOrder::SizeDesc => SortOrder::ResolutionDesc,
                                                SortOrder::ResolutionDesc => SortOrder::DateAddedDesc,
                                            };
                                            this.reload(cx);
                                        })),
                                    )
                                    .child(
                                        pill("lm-view", Some(if self.grid_view { "list" } else { "layout-grid" }), if self.grid_view { "List" } else { "Grid" }, cx).on_click(
                                            cx.listener(|this, _, _, cx| {
                                                this.grid_view ^= true;
                                                cx.notify();
                                            }),
                                        ),
                                    ),
                            )
                        }),
                )
                .child(body),
        )
    }
}
