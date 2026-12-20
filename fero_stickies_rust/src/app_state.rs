use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use egui::{Vec2, ViewportBuilder, ViewportCommand, ViewportId, WindowLevel};

use crate::constants::{
    APP_NAME, AUTO_SAVE_DEBOUNCE_MS, NEW_NOTE_OFFSET, NOTE_DEFAULT_HEIGHT, NOTE_DEFAULT_WIDTH,
    NOTE_MIN_HEIGHT, NOTE_MIN_WIDTH,
};
use crate::data::database::AppDatabase;
use crate::data::media_service::MediaService;
use crate::data::note_model::NoteModel;
use crate::data::note_repository::NoteRepository;
use crate::data::settings_service::SettingsService;
use crate::theme::{install_system_fonts, AppColors, ThemeMode};
use crate::ui::delete_dialog::{show_delete_confirm_dialog, DeleteDialogResult};
use crate::ui::list_window::{show_list_window, ListWindowAction};
use crate::ui::note_window::{show_note_window, NoteWindowAction, OpenNoteState};
use crate::ui::settings_dialog::show_settings_dialog;

/// Thread-safe shared state accessed by the root Notes List viewport and every
/// independent deferred floating sticky note viewport inside a single process
/// (one shared OpenGL context → ~90 MB total instead of ~100+ MB per note).
struct SharedState {
    db: AppDatabase,
    media: MediaService,
    settings: SettingsService,
    theme_mode: ThemeMode,
    notes: Vec<NoteModel>,
    search_query: String,
    open_notes: HashMap<String, OpenNoteState>,
    settings_open: bool,
    pending_delete_id: Option<String>,
    cascade_count: usize,
    list_window_visible: bool,
}

impl SharedState {
    fn reload_notes(&mut self) {
        let repo = NoteRepository::new(&self.db, &self.media);
        let result = if self.search_query.trim().is_empty() {
            repo.get_all_notes()
        } else {
            repo.search_notes(&self.search_query)
        };
        if let Ok(items) = result {
            self.notes = items;
        }
    }

    fn create_and_open_note(&mut self, color_hex: Option<&str>) {
        let offset = (self.cascade_count % 6) as f64 * NEW_NOTE_OFFSET as f64;
        self.cascade_count += 1;
        let repo = NoteRepository::new(&self.db, &self.media);
        if let Ok(note) =
            repo.create_note(color_hex, Some(120.0 + offset), Some(120.0 + offset), true)
        {
            let id = note.id.clone();
            self.open_notes.insert(id, OpenNoteState::from_note(&note));
            self.reload_notes();
        }
    }

    fn open_or_focus_note(&mut self, ctx: &egui::Context, note_id: &str) {
        if self.open_notes.contains_key(note_id) {
            let vp_id = ViewportId::from_hash_of(note_id);
            ctx.send_viewport_cmd_to(vp_id, ViewportCommand::Focus);
            return;
        }

        let repo = NoteRepository::new(&self.db, &self.media);
        let _ = repo.update_open_state(note_id, true);
        self.reload_notes();

        if let Some(note) = self.notes.iter().find(|n| n.id == note_id) {
            self.open_notes
                .insert(note_id.to_string(), OpenNoteState::from_note(note));
        }
    }

    fn flush_note_save(&mut self, note_id: &str) {
        let Some(state) = self.open_notes.get_mut(note_id) else {
            return;
        };
        let json = state.doc.to_delta_json();
        let plain = state.doc.plain_text();
        state.dirty_since = None;

        if json == state.last_saved_json && plain == state.last_saved_plain {
            return;
        }

        let repo = NoteRepository::new(&self.db, &self.media);
        if repo.update_content(note_id, &json, &plain).is_ok() {
            state.last_saved_json = json;
            state.last_saved_plain = plain;
            self.reload_notes();
        }
    }

    fn flush_due_saves(&mut self) -> bool {
        let debounce = Duration::from_millis(AUTO_SAVE_DEBOUNCE_MS);
        let due_ids: Vec<String> = self
            .open_notes
            .iter()
            .filter_map(|(id, st)| {
                let since = st.dirty_since?;
                if since.elapsed() >= debounce {
                    Some(id.clone())
                } else {
                    None
                }
            })
            .collect();
        for id in &due_ids {
            self.flush_note_save(id);
        }
        self.open_notes.values().any(|st| st.dirty_since.is_some())
    }

    fn flush_all_saves(&mut self) {
        let open_ids: Vec<String> = self.open_notes.keys().cloned().collect();
        for id in open_ids {
            self.flush_note_save(&id);
        }
    }

    fn delete_note_completely(&mut self, note_id: &str) {
        self.open_notes.remove(note_id);
        let repo = NoteRepository::new(&self.db, &self.media);
        let _ = repo.delete_note(note_id);
        self.reload_notes();
    }

    fn close_note_window(&mut self, note_id: &str) {
        let is_empty = self
            .open_notes
            .get(note_id)
            .map(|s| s.doc.is_empty())
            .unwrap_or(false);

        if is_empty {
            self.delete_note_completely(note_id);
            return;
        }

        self.flush_note_save(note_id);
        self.open_notes.remove(note_id);
        let repo = NoteRepository::new(&self.db, &self.media);
        let _ = repo.update_open_state(note_id, false);
        self.reload_notes();
    }
}

/// Single-process, multi-viewport application using deferred viewports so the
/// whole app shares one OpenGL context (~90 MB total).
pub struct FeroStickiesApp {
    shared: Arc<Mutex<SharedState>>,
    app_icon: Option<Arc<egui::IconData>>,
}

impl FeroStickiesApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        app_icon: Option<Arc<egui::IconData>>,
    ) -> Self {
        let db = AppDatabase::open().expect("Failed to initialize SQLite database");
        let media = MediaService::new(db.data_dir.clone());
        let settings = SettingsService::new(db.data_dir.clone());
        let theme_mode = settings.load_theme_mode();

        install_system_fonts(&cc.egui_ctx);
        AppColors::from_mode(theme_mode).apply_visuals(&cc.egui_ctx);

        let mut state = SharedState {
            db,
            media,
            settings,
            theme_mode,
            notes: Vec::new(),
            search_query: String::new(),
            open_notes: HashMap::new(),
            settings_open: false,
            pending_delete_id: None,
            cascade_count: 0,
            list_window_visible: true,
        };
        state.reload_notes();

        Self {
            shared: Arc::new(Mutex::new(state)),
            app_icon,
        }
    }
}

impl eframe::App for FeroStickiesApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let main_ppp = ctx.pixels_per_point();
        let (
            colors,
            notes_snapshot,
            mut search_query,
            settings_open,
            pending_delete_id,
            note_descriptors,
            has_pending_save,
            list_visible,
        ) = {
            let Ok(mut st) = self.shared.lock() else {
                return;
            };

            let has_pending_save = st.flush_due_saves();
            let colors = AppColors::from_mode(st.theme_mode);
            colors.apply_visuals(ctx);

            // Intercept OS close (e.g. Alt+F4 / taskbar close) on the main list window.
            if ctx.input(|i| i.viewport().close_requested()) {
                st.flush_all_saves();
                if !st.open_notes.is_empty() {
                    st.list_window_visible = false;
                    ctx.send_viewport_cmd(ViewportCommand::CancelClose);
                    ctx.send_viewport_cmd(ViewportCommand::Visible(false));
                }
            }

            let note_descriptors: Vec<(String, bool, Option<f64>, Option<f64>)> = st
                .open_notes
                .keys()
                .filter_map(|id| {
                    let note = st.notes.iter().find(|n| n.id == *id)?;
                    Some((id.clone(), note.is_always_on_top, note.pos_x, note.pos_y))
                })
                .collect();

            (
                colors,
                st.notes.clone(),
                st.search_query.clone(),
                st.settings_open,
                st.pending_delete_id.clone(),
                note_descriptors,
                has_pending_save,
                st.list_window_visible,
            )
        };

        if has_pending_save {
            ctx.request_repaint_after(Duration::from_millis(120));
        }

        // Main "Fero Stickies" list window.
        if list_visible {
            let list_action = show_list_window(ctx, &notes_snapshot, &mut search_query, colors);
            if let Ok(mut st) = self.shared.lock() {
                if search_query != st.search_query {
                    st.search_query = search_query;
                }
                match list_action {
                    ListWindowAction::CreateNote => st.create_and_open_note(None),
                    ListWindowAction::OpenSettings => st.settings_open = true,
                    ListWindowAction::CloseWindow => {
                        st.flush_all_saves();
                        if st.open_notes.is_empty() {
                            ctx.send_viewport_cmd(ViewportCommand::Close);
                        } else {
                            st.list_window_visible = false;
                            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
                        }
                    }
                    ListWindowAction::SearchChanged(_) => st.reload_notes(),
                    ListWindowAction::OpenNote(id) => st.open_or_focus_note(ctx, &id),
                    ListWindowAction::RequestDeleteNote(id) => st.pending_delete_id = Some(id),
                    ListWindowAction::None => {}
                }
            }

            // Settings dialog inside main window.
            if settings_open {
                let mut mode = self
                    .shared
                    .lock()
                    .map(|st| st.theme_mode)
                    .unwrap_or_default();
                let (changed, close) = show_settings_dialog(ctx, &mut mode, colors);
                if changed || close {
                    if let Ok(mut st) = self.shared.lock() {
                        if changed {
                            st.theme_mode = mode;
                            st.settings.save_theme_mode(mode);
                            AppColors::from_mode(mode).apply_visuals(ctx);
                        }
                        if close {
                            st.settings_open = false;
                        }
                    }
                }
            }

            // Delete confirmation dialog inside main window.
            if let Some(target_id) = pending_delete_id {
                match show_delete_confirm_dialog(ctx, "main_list", colors) {
                    DeleteDialogResult::Confirm => {
                        if let Ok(mut st) = self.shared.lock() {
                            st.pending_delete_id = None;
                            st.delete_note_completely(&target_id);
                        }
                    }
                    DeleteDialogResult::Cancel => {
                        if let Ok(mut st) = self.shared.lock() {
                            st.pending_delete_id = None;
                        }
                    }
                    DeleteDialogResult::None => {}
                }
            }
        }

        // Spawn every open floating sticky note as an independent deferred OS viewport.
        // Removing a note from `open_notes` (without calling Close inside the child callback)
        // lets eframe tear down the OS viewport cleanly on the next frame with zero black box.
        for (note_id, is_always_on_top, pos_x, pos_y) in note_descriptors {
            let vp_id = ViewportId::from_hash_of(&note_id);
            let mut builder = ViewportBuilder::default()
                .with_title(APP_NAME)
                .with_inner_size(Vec2::new(NOTE_DEFAULT_WIDTH, NOTE_DEFAULT_HEIGHT))
                .with_min_inner_size(Vec2::new(NOTE_MIN_WIDTH, NOTE_MIN_HEIGHT))
                .with_decorations(false)
                .with_transparent(true)
                .with_window_level(if is_always_on_top {
                    WindowLevel::AlwaysOnTop
                } else {
                    WindowLevel::Normal
                });

            if let (Some(x), Some(y)) = (pos_x, pos_y) {
                builder = builder.with_position(egui::pos2(x as f32, y as f32));
            }
            if let Some(icon) = self.app_icon.clone() {
                builder = builder.with_icon(icon);
            }

            let shared_clone = Arc::clone(&self.shared);
            let id_clone = note_id.clone();

            ctx.show_viewport_deferred(vp_id, builder, move |vp_ctx, _class| {
                vp_ctx.set_pixels_per_point(main_ppp);

                let (action, needs_repaint, media_for_import) = {
                    let Ok(mut st) = shared_clone.lock() else {
                        return;
                    };

                    let pending = st.flush_due_saves();
                    let colors = AppColors::from_mode(st.theme_mode);
                    colors.apply_visuals(vp_ctx);

                    let Some(note) = st.notes.iter().find(|n| n.id == id_clone).cloned() else {
                        // Already removed from open_notes; wait cleanly for root to drop viewport.
                        return;
                    };

                    let media = st.media.clone();
                    let Some(open_state) = st.open_notes.get_mut(&id_clone) else {
                        return;
                    };

                    let action = show_note_window(vp_ctx, &note, open_state, &media, colors);
                    let media_for_import = if matches!(action, NoteWindowAction::ImportImage) {
                        Some(media)
                    } else {
                        None
                    };
                    (
                        action,
                        pending || open_state.dirty_since.is_some(),
                        media_for_import,
                    )
                };

                if needs_repaint {
                    vp_ctx.request_repaint_after(Duration::from_millis(120));
                }

                // Run native file picker outside the mutex so nothing blocks.
                if let Some(media) = media_for_import {
                    if let Some(picked) = rfd::FileDialog::new()
                        .add_filter("Images", &["png", "jpg", "jpeg", "gif", "webp", "bmp"])
                        .pick_file()
                    {
                        if let Ok(rel_path) = media.import_image(&id_clone, &picked) {
                            if let Ok(mut st) = shared_clone.lock() {
                                if let Some(open_state) = st.open_notes.get_mut(&id_clone) {
                                    open_state.doc.images.push(rel_path);
                                }
                                st.flush_note_save(&id_clone);
                            }
                            vp_ctx.request_repaint_of(ViewportId::ROOT);
                        }
                    }
                    return;
                }

                if matches!(action, NoteWindowAction::None) {
                    return;
                }

                if let Ok(mut st) = shared_clone.lock() {
                    match action {
                        NoteWindowAction::TogglePin => {
                            if let Some(note) = st.notes.iter().find(|n| n.id == id_clone) {
                                let next = !note.is_always_on_top;
                                let repo = NoteRepository::new(&st.db, &st.media);
                                let _ = repo.update_always_on_top(&id_clone, next);
                                vp_ctx.send_viewport_cmd(ViewportCommand::WindowLevel(if next {
                                    WindowLevel::AlwaysOnTop
                                } else {
                                    WindowLevel::Normal
                                }));
                                st.reload_notes();
                            }
                        }
                        NoteWindowAction::NewNote => {
                            let parent_color = st
                                .notes
                                .iter()
                                .find(|n| n.id == id_clone)
                                .map(|n| n.color_hex.clone());
                            st.create_and_open_note(parent_color.as_deref());
                            vp_ctx.request_repaint_of(ViewportId::ROOT);
                        }
                        NoteWindowAction::ChangeColor(hex) => {
                            let repo = NoteRepository::new(&st.db, &st.media);
                            let _ = repo.update_color(&id_clone, &hex);
                            st.reload_notes();
                            vp_ctx.request_repaint_of(ViewportId::ROOT);
                        }
                        NoteWindowAction::OpenNotesList => {
                            st.list_window_visible = true;
                            vp_ctx.send_viewport_cmd_to(
                                ViewportId::ROOT,
                                ViewportCommand::Visible(true),
                            );
                            vp_ctx.send_viewport_cmd_to(
                                ViewportId::ROOT,
                                ViewportCommand::Focus,
                            );
                            vp_ctx.request_repaint_of(ViewportId::ROOT);
                        }
                        NoteWindowAction::CloseWindow => {
                            vp_ctx.send_viewport_cmd(ViewportCommand::Visible(false));
                            st.close_note_window(&id_clone);
                            if st.open_notes.is_empty() && !st.list_window_visible {
                                vp_ctx.send_viewport_cmd_to(
                                    ViewportId::ROOT,
                                    ViewportCommand::Close,
                                );
                            } else {
                                vp_ctx.request_repaint_of(ViewportId::ROOT);
                            }
                        }
                        NoteWindowAction::DeleteNote => {
                            vp_ctx.send_viewport_cmd(ViewportCommand::Visible(false));
                            st.delete_note_completely(&id_clone);
                            if st.open_notes.is_empty() && !st.list_window_visible {
                                vp_ctx.send_viewport_cmd_to(
                                    ViewportId::ROOT,
                                    ViewportCommand::Close,
                                );
                            } else {
                                vp_ctx.request_repaint_of(ViewportId::ROOT);
                            }
                        }
                        NoteWindowAction::FlushSaveNow => {
                            st.flush_note_save(&id_clone);
                            vp_ctx.request_repaint_of(ViewportId::ROOT);
                        }
                        NoteWindowAction::ImportImage | NoteWindowAction::None => {}
                    }
                }
            });
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if let Ok(mut st) = self.shared.lock() {
            st.flush_all_saves();
        }
    }
}
