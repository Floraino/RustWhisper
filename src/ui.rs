mod backup;
mod catalog;
mod chat;
mod chrome;
mod compare;
mod confirm;
mod dev;
mod dictation;
mod dictionary;
mod economy;
mod editor;
mod history;
mod icons;
mod meetings;
mod notes;
mod preferences;
mod providers;
mod statistics;
#[cfg(test)]
mod tests;
mod theme;

use crate::{
    controller::{Action, Controller, Live, Update},
    session::{Choice, Stage},
};
use eframe::egui::{
    self, Align, Align2, Color32, FontFamily, FontId, Frame, Layout, Margin, Rect, RichText,
    Stroke, StrokeKind, Ui, pos2, vec2,
};
use icons::{Icon, glyph, icon_button};
use rustwhisper::{
    history::{Entry, Stats, backup::Outcome},
    platform::startup,
};
use std::time::{Duration, Instant};
use theme::*;

fn search_key(shortcut: rustwhisper::platform::Shortcut) -> egui::Key {
    if shortcut
        == rustwhisper::platform::Shortcut::new(true, false, false, u16::from(b'K')).unwrap()
    {
        egui::Key::F
    } else {
        egui::Key::K
    }
}

pub fn icon() -> egui::IconData {
    let mut rgba = Vec::with_capacity(64 * 64 * 4);
    for y in 0..64_i32 {
        for x in 0..64_i32 {
            let d = (x - 32).pow(2) + (y - 32).pow(2);
            let mark = (19 * 19..=24 * 24).contains(&d)
                || [6, 11, 8]
                    .into_iter()
                    .enumerate()
                    .any(|(i, h)| (x - 24 - 8 * i as i32).abs() <= 2 && (y - 32).abs() < h);
            rgba.extend_from_slice(
                &if mark {
                    Color32::WHITE
                } else if d < 32 * 32 {
                    BLUE
                } else {
                    Color32::TRANSPARENT
                }
                .to_array(),
            );
        }
    }
    egui::IconData {
        rgba,
        width: 64,
        height: 64,
    }
}

#[derive(PartialEq, Eq, Copy, Clone)]
enum Page {
    Home,
    Stats,
    Chat,
    Notes,
    Meetings,
    Dictionary,
}
#[derive(PartialEq, Eq, Copy, Clone)]
enum Dialog {
    None,
    Search,
    Compare,
    Import,
    Settings,
    Help,
}

pub struct Panel {
    controller: Controller,
    live: Live,
    page: Page,
    dialog: Dialog,
    sidebar: Option<bool>,
    entries: Vec<Entry>,
    stats: Box<Stats>,
    period: usize,
    offset: usize,
    search: history::Search,
    dictionary: dictionary::Dictionary,
    notes: notes::Notebook,
    meetings: meetings::Meetings,
    chat: chat::Chat,
    transfer: notes::Transfer,
    backup: backup::Form,
    restored: Option<std::path::PathBuf>,
    catalog: catalog::Catalog,
    comparison: Option<compare::Comparison>,
    cloud: providers::Cloud,
    economy: economy::Form,
    dev: dev::Form,
    failure: Option<String>,
    unsaved: Vec<(String, Option<String>)>,
    confirming: Option<i64>,
    binding: bool,
    #[cfg(windows)]
    right_ctrl: bool,
    feedback: String,
    changed: Instant,
    copied: Option<(i64, Instant)>,
    tab: usize,
    reset: bool,
    startup: Result<bool, String>,
    message: Option<(String, Instant)>,
}

impl Panel {
    pub fn new(cc: &eframe::CreationContext<'_>, tray: bool) -> Self {
        #[cfg(target_os = "macos")]
        let tray = tray || startup::at_login();
        let ctx = &cc.egui_ctx;
        fonts(ctx);
        // Uma abertura manual recebida ao criar a bandeja precisa prevalecer.
        if tray {
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }
        let controller = Controller::start(cc);
        if tray {
            controller.desktop.panel.paint();
        }
        if tray && !controller.desktop.can_hide() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        }
        let live = controller.live.lock().unwrap().clone();
        let mut dev = dev::Form::default();
        dev.reload();
        apply(ctx, live.settings.dark, controller.desktop.motion);
        Self {
            controller,
            live,
            page: Page::Home,
            dialog: Dialog::None,
            sidebar: None,
            entries: vec![],
            stats: Box::default(),
            period: 3,
            offset: 0,
            search: Default::default(),
            dictionary: Default::default(),
            notes: Default::default(),
            meetings: Default::default(),
            chat: chat::Chat::default(),
            transfer: Default::default(),
            backup: Default::default(),
            restored: None,
            catalog: Default::default(),
            comparison: None,
            cloud: Default::default(),
            economy: Default::default(),
            dev,
            failure: None,
            unsaved: vec![],
            confirming: None,
            binding: false,
            #[cfg(windows)]
            right_ctrl: false,
            feedback: String::new(),
            changed: Instant::now(),
            copied: None,
            tab: 0,
            reset: false,
            startup: startup::enabled().map_err(|e| e.to_string()),
            message: None,
        }
    }
    fn send(&mut self, action: Action) {
        if self.controller.actions.send(action).is_err() {
            self.transfer.writing = false;
            self.backup = Default::default();
            self.failure = Some("O ditado parou. Reabra o aplicativo.".into());
        }
    }
    fn open(&mut self, dialog: Dialog) {
        if self.backup.busy() {
            return;
        }
        self.backup = Default::default();
        if self.dialog == Dialog::Import && !self.transfer.writing {
            self.transfer = Default::default();
        }
        if dialog == Dialog::Search && !self.notes.save() {
            self.page = Page::Notes;
            return;
        }
        if dialog == Dialog::Search && self.live.stage != Stage::Idle {
            self.notify("Conclua o ditado antes de pesquisar.");
            return;
        }
        if self.binding {
            self.finish_binding(None);
        }
        if self.live.playing.is_some() {
            self.send(Action::Voice(crate::controller::Voice::Stop));
        }
        self.reset = false;
        self.confirming = None;
        self.feedback.clear();
        self.catalog.removing = None;
        self.catalog.disable = false;
        self.cloud = Default::default();
        self.economy = Default::default();
        if dialog != Dialog::None {
            self.dev.reload();
        }
        self.comparison = None;
        #[cfg(target_os = "macos")]
        if dialog == Dialog::Settings {
            self.startup = startup::enabled().map_err(|e| e.to_string());
        }
        self.dialog = dialog;
        self.changed = Instant::now();
        self.tab = 0;
        if dialog == Dialog::Search {
            self.search = history::Search::new();
            self.send(Action::Find(Some(String::new()), 0));
        } else {
            self.search = Default::default();
        }
    }
    fn registered(&self) -> bool {
        self.controller
            .hotkey
            .as_ref()
            .is_some_and(|h| h.is_registered())
    }
    fn notify(&mut self, text: impl Into<String>) {
        self.message = Some((text.into(), Instant::now()));
    }

    fn receive(&mut self, ctx: &egui::Context) {
        if self.page != Page::Chat {
            self.chat.leave();
        }
        self.poll_download();
        self.notes.poll(ctx);
        self.receive_media(ctx);
        let live = self.controller.live.lock().unwrap().clone();
        let changed = self.live.stage != live.stage;
        if self.live.settings.dark != live.settings.dark {
            apply(ctx, live.settings.dark, self.controller.desktop.motion);
        }
        if live.stage == Stage::Idle
            && !live.notice.is_empty()
            && (changed || live.id != self.live.id || live.notice != self.live.notice)
        {
            self.notify(&live.notice);
        }
        self.receive_meeting(ctx, &live);
        self.receive_proposal(ctx, &live);
        self.live = live;
        if changed {
            if self.live.stage != Stage::Idle {
                self.page = if self.live.question.is_some() {
                    Page::Chat
                } else if self.live.note.is_some() {
                    Page::Notes
                } else {
                    Page::Home
                };
                self.open(Dialog::None);
            }
            let label = match self.live.stage {
                Stage::Recording => "Gravando • RustWhisper",
                Stage::Review => "Revisar • RustWhisper",
                Stage::Transcribing => "Transcrevendo • RustWhisper",
                Stage::Idle => "RustWhisper",
            };
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(label.into()));
        }
        while let Ok(event) = self.controller.updates.try_recv() {
            match event {
                Update::Backup(Ok(Outcome::Restored(safety))) => {
                    self.controller.hotkey.take();
                    self.controller.desktop.window.take();
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    self.restored = Some(safety);
                    self.backup = Default::default();
                    return;
                }
                Update::Backup(result) => {
                    self.send(Action::BackupShown);
                    self.backup.complete(result);
                    if self.dialog != Dialog::Settings {
                        self.backup = Default::default();
                    }
                }
                Update::OpenMeeting(title) => self.open_meeting(title),
                Update::Imported(ok) => {
                    self.transfer.writing = false;
                    self.notes.reload();
                    if self.dialog == Dialog::Import {
                        self.open(Dialog::None);
                    }
                    self.notify(if ok{"Importação concluída. Suas estatísticas foram preservadas."}else{"Nada foi importado. Termine o ditado e confira a cópia e o espaço em disco."});
                }
                Update::Question(field, text) => {
                    if !self.chat.accept_voice(field, &text) {
                        self.notify(
                            "A conversa mudou. Descartei a pergunta para não misturar os chats.",
                        );
                    } else {
                        self.notify("Revise a pergunta antes de enviar.");
                    }
                }
                Update::IntoNote(id, text) => {
                    if self.notes.insert(ctx, id, &text) {
                        self.notify("Ditado inserido na nota.");
                    } else {
                        self.notify("Confira a nota. O ditado está salvo no histórico.");
                    }
                }
                Update::History(entries, stats) => {
                    self.chat.stale = true;
                    self.entries = entries;
                    self.stats = stats;
                    self.offset = 0;
                    if self.dialog == Dialog::Search {
                        self.search.offset = 0;
                        self.search.entries.clear();
                        self.search.waiting = true;
                        self.send(Action::Find(Some(self.search.query.clone()), 0));
                    }
                }
                Update::FoundNotes(query, result)
                    if self.dialog == Dialog::Search && query == self.search.query =>
                {
                    match result {
                        Ok(found) => self.search.notes = found,
                        Err(_) => self.feedback = "Não consegui consultar as notas.".into(),
                    }
                }
                Update::FoundNotes(..) => {}
                Update::Matches(query, offset, page) => match page {
                    Ok(entries)
                        if self.dialog == Dialog::Search
                            && query.as_ref() == Some(&self.search.query)
                            && offset == self.search.offset =>
                    {
                        self.search.entries = entries;
                        self.search.waiting = false;
                    }
                    Ok(entries) if query.is_none() => {
                        self.entries = entries;
                        self.offset = offset;
                    }
                    Err(_) if query.is_none() => self.notify("Falha ao consultar os ditados."),
                    Err(_) => {
                        self.search.waiting = false;
                        self.feedback = "Falha ao consultar os ditados.".into();
                    }
                    _ => {}
                },
                Update::Rules(rules, result) => {
                    self.dictionary.rules = rules;
                    if let Some(ack) = result {
                        self.dictionary.saving = false;
                        match ack {
                            Ok(msg) => {
                                self.dictionary.saved();
                                self.notify(msg);
                            }
                            Err(e) => self.dictionary.error = e.to_string(),
                        }
                    }
                }
                Update::Notice(text) => self.notify(text),
                Update::Unsaved(text, raw) => self.unsaved.push((text, raw)),
                Update::Failure(msg) => {
                    self.transfer.writing = false;
                    self.backup = Default::default();
                    self.failure = Some(msg)
                }
            }
        }
    }

    fn alerts(&self, ui: &mut Ui) {
        if let Some(err) = &self.failure {
            ui.colored_label(ui.visuals().error_fg_color, err);
        }
        if !self.controller.desktop.can_hide() {
            ui.label("Bandeja indisponível. Fechar encerra o aplicativo.");
        }
        if let Some(msg) = &self.controller.desktop.corner_error {
            ui.label(msg);
        }
        for (text, raw) in &self.unsaved {
            if ui.button("Copiar texto não salvo").clicked() {
                ui.ctx().copy_text(text.clone());
            }
            if let Some(raw) = raw
                && ui.button("Copiar original não salvo").clicked()
            {
                ui.ctx().copy_text(raw.clone());
            }
            ui.label(text);
        }
    }

    fn popup(&mut self, ctx: &egui::Context) {
        let screen = ctx.content_rect();
        let k = if self.controller.desktop.motion {
            (self.changed.elapsed().as_secs_f32() / 0.2).min(1.)
        } else {
            1.
        };
        let ease = 1. - (1. - k).powi(3);
        let prefs = self.dialog == Dialog::Settings;
        let w = if prefs {
            1000.
        } else if matches!(
            self.dialog,
            Dialog::Search | Dialog::Compare | Dialog::Import
        ) {
            680.
        } else {
            470.
        };
        let scale = if self.dialog == Dialog::Search {
            0.05
        } else {
            0.02
        };
        let width = screen.width().min(w + 40.) - 40.;
        let width = width * (1. - (1. - ease) * scale);
        let height = (screen.height() - 64.).min(if prefs { 675. } else { 492. });
        if k < 1. {
            ctx.request_repaint();
        }
        let fill = ctx.style().visuals.panel_fill;
        let id = egui::Id::new(("dialog", self.dialog as u8));
        let modal = egui::Modal::new(id)
            .area(egui::Modal::default_area(id).fade_in(false))
            .backdrop_color(Color32::from_black_alpha((165. * ease) as u8))
            .frame(
                Frame::new()
                    .fill(fill)
                    .corner_radius(12)
                    .stroke(Stroke::new(
                        1_f32,
                        if self.live.settings.dark {
                            Color32::from_gray(48)
                        } else {
                            Color32::from_gray(218)
                        },
                    )),
            )
            .show(ctx, |ui| {
                ui.set_opacity(0.5 + 0.5 * ease);
                ui.set_width(width);
                match self.dialog {
                    Dialog::Settings => self.preferences(ui, height),
                    Dialog::Search => self.search_dialog(ui, height),
                    Dialog::Compare => self.compare(ui, height),
                    Dialog::Import => self.import_dialog(ui, height),
                    Dialog::Help => self.help(ui),
                    Dialog::None => {}
                }
            });
        if modal.backdrop_response.clicked() {
            self.open(Dialog::None);
        }
    }

    fn close_panel(&mut self, ctx: &egui::Context) {
        self.meetings.leave();
        if (self.live.meeting.id.is_some()
            || !self.live.analyzing.is_empty()
            || self.meetings.review.busy())
            && !self.controller.desktop.can_hide()
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.meetings.quitting = true;
            if self.live.meeting.id.is_some() {
                self.send(Action::Meeting(crate::controller::meeting::Command::Stop));
            } else {
                self.notify("Vou terminar o processamento da reunião antes de sair.");
            }
            return;
        }
        if !self.notes.save() || (self.transfer.writing && !self.controller.desktop.can_hide()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
            self.page = Page::Notes;
            if self.transfer.writing {
                self.notify("Aguarde a importação terminar antes de sair.");
            }
        } else {
            self.controller.desktop.close(ctx);
        }
    }

    fn toast(&mut self, ctx: &egui::Context) {
        let Some((msg, start)) = &self.message else {
            return;
        };
        let t = start.elapsed().as_secs_f32();
        if t > 3.5 {
            self.message = None;
            return;
        }
        let k = if self.controller.desktop.motion {
            (t.min(3.5 - t) / 0.2).min(1.)
        } else {
            1.
        };
        if k < 1. {
            ctx.request_repaint();
        } else {
            ctx.request_repaint_after(Duration::from_secs_f32((3.3 - t).max(0.02)));
        }
        egui::Area::new("notice".into())
            .fade_in(false)
            .order(egui::Order::Foreground)
            .anchor(Align2::CENTER_BOTTOM, vec2(0., -18. - 8. * k))
            .show(ctx, |ui| {
                ui.set_opacity(k);
                card(ui)
                    .fill(surface(ui))
                    .inner_margin(Margin::symmetric(16, 10))
                    .show(ui, |ui| {
                        ui.set_max_width(395.);
                        ui.label(msg);
                    });
            });
    }
}

impl eframe::App for Panel {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if self.restored.is_none() {
            self.receive(ctx);
        }
        if let Some(path) = &self.restored {
            backup::finished(ctx, path);
            return;
        }
        if self.backup.busy() {
            if ctx.input(|i| i.viewport().close_requested()) {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            }
            // O histórico pode estar bloqueado para escrita. Evite consultas das páginas ao fundo.
            self.backup.progress(ctx);
            return;
        }
        if ctx.input(|i| i.events.contains(&egui::Event::WindowFocused(true))) {
            if self.live.stage == Stage::Idle {
                self.send(Action::CheckDay(self.stats.today.clone()));
            }
            #[cfg(target_os = "macos")]
            if self.dialog == Dialog::Settings {
                self.startup = startup::enabled().map_err(|e| e.to_string());
            }
        }
        if ctx.input(|i| i.viewport().close_requested()) {
            self.open(Dialog::None);
            self.close_panel(ctx);
        }
        self.dev_overlay(ctx);
        let panel = self.controller.desktop.panel;
        if panel.hidden() && ctx.cumulative_pass_nr() > 1 {
            if ctx.has_requested_repaint() {
                panel.paint();
            }
            return;
        }
        if self.binding {
            self.capture(ctx);
        } else if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            if self.dialog != Dialog::None {
                self.open(Dialog::None);
            } else if self.live.stage != Stage::Idle {
                self.send(Action::Cancel);
            } else if self.page == Page::Chat && self.chat.busy() {
                self.chat.cancel();
            } else if self.page == Page::Dictionary {
                self.dictionary.cancel();
            }
        } else if ctx.input_mut(|i| {
            i.consume_key(
                egui::Modifiers::CTRL,
                search_key(self.live.settings.shortcut),
            )
        }) {
            self.open(Dialog::Search);
        }
        let base = if self.live.settings.dark {
            SIDE
        } else {
            Color32::from_gray(245)
        };
        egui::CentralPanel::default()
            .frame(Frame::new().fill(base))
            .show(ctx, |ui| self.shell(ui));
        if self.dialog != Dialog::None {
            self.popup(ctx);
        }
        let focused = self.page == Page::Notes
            && self.dialog == Dialog::None
            && self
                .notes
                .id()
                .is_some_and(|id| ctx.memory(|m| m.has_focus(egui::Id::new(("note-body", id)))));
        self.controller.focused_field.store(
            if self.dialog == Dialog::Settings || self.meetings.review.question_focused(ctx) {
                i64::MIN
            } else if self.page == Page::Chat {
                if self.dialog == Dialog::None {
                    self.chat.voice_target()
                } else {
                    i64::MIN
                }
            } else if focused {
                self.notes.id().unwrap_or(0)
            } else {
                0
            },
            std::sync::atomic::Ordering::Release,
        );
        self.toast(ctx);
    }
}
