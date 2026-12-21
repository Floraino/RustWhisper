use super::*;
use crate::controller::meeting::{Command, Options, agenda};
use rustwhisper::{
    capture,
    history::meetings::{Channel, Status, elapsed},
    recordings::Player,
};
use std::sync::mpsc;
use zeroize::Zeroizing;

mod calendar;
mod history;
mod review;

#[derive(Default)]
pub(super) struct Meetings {
    pub quitting: bool,
    pub(super) review: review::Review,
    tab: usize,
    title: String,
    folder: Option<i64>,
    disabled: [bool; 2],
    selected: [Option<String>; 2],
    devices: [Vec<String>; 2],
    listed: bool,
    loading: Option<mpsc::Receiver<anyhow::Result<[Vec<String>; 2]>>>,
    days: u32,
    transcript: String,
    links: [Zeroizing<String>; 2],
    pub(super) connecting: bool,
    player: Player,
    playing: Option<i64>,
    clips: Option<i64>,
    deleting: bool,
    filter: String,
    reveal: Option<Instant>,
}

impl Meetings {
    pub fn leave(&mut self) {
        self.links = Default::default();
        self.player.stop();
        self.playing = None;
        self.deleting = false;
    }
    fn sources(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.label(title("Fontes de áudio", 15.));
            if self.loading.is_some() {
                ui.spinner();
            } else if ui.small_button("Atualizar dispositivos").clicked() {
                self.refresh(ui.ctx());
            }
        });
        for (i, source) in ["Microfone", "Áudio do sistema"].iter().enumerate() {
            ui.add_space(5.);
            ui.horizontal_wrapped(|ui| {
                let mut enabled = !self.disabled[i];
                ui.allocate_ui_with_layout(
                    vec2(130., 30.),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.set_min_width(118.);
                        ui.checkbox(&mut enabled, *source);
                    },
                );
                self.disabled[i] = !enabled;
                ui.add_enabled_ui(enabled, |ui| {
                    let selected = self.selected[i].as_deref().unwrap_or("Padrão do sistema");
                    egui::ComboBox::from_id_salt(("dispositivo", i))
                        .width(ui.available_width().clamp(140., 500.))
                        .selected_text(selected)
                        .truncate()
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.selected[i], None, "Padrão do sistema");
                            for name in &self.devices[i] {
                                ui.selectable_value(
                                    &mut self.selected[i],
                                    Some(name.clone()),
                                    name,
                                );
                            }
                        })
                        .response
                        .on_hover_text(*source);
                });
            });
        }
        ui.add_space(10.);
        ui.horizontal_wrapped(|ui| {
            let mut keep = self.days != 0;
            if ui
                .checkbox(&mut keep, "Guardar trechos de áudio neste dispositivo")
                .changed()
            {
                self.days = if keep { 30 } else { 0 };
            }
            if keep {
                ui.add(
                    egui::DragValue::new(&mut self.days)
                        .range(1..=90)
                        .suffix(" dias"),
                );
            }
        });
    }

    fn refresh(&mut self, ctx: &egui::Context) {
        if self.loading.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.loading = Some(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ =
                tx.send(capture::devices(false).and_then(|mic| Ok([mic, capture::devices(true)?])));
            ctx.request_repaint();
        });
    }
}

impl Panel {
    pub(super) fn open_meeting(&mut self, title: Option<String>) {
        if !self.notes.save() {
            self.page = Page::Notes;
            return;
        }
        self.open(Dialog::None);
        self.meetings.leave();
        self.page = Page::Meetings;
        self.meetings.review.leave();
        self.meetings.tab = 0;
        self.meetings.reveal = Some(Instant::now());
        if self.live.meeting.id.is_none()
            && let Some(title) = title
        {
            self.meetings.title = title;
        }
        if self.live.meeting.prompt.is_some() {
            self.send(Action::Meeting(Command::Dismiss));
        }
        if self.notes.ready() {
            self.notes.reload();
        }
    }

    pub(super) fn receive_meeting(&mut self, ctx: &egui::Context, next: &Live) {
        if let Some(db) = &self.notes.db {
            self.meetings.review.refresh_names(db, &self.live, next);
            match self.meetings.review.poll(db) {
                Ok(Some(msg)) => self.notify(msg),
                Err(e) => self.notify(e.to_string()),
                _ => {}
            }
        }
        let last = &self.live.meeting;
        let v = &next.meeting;
        if self.meetings.quitting
            && v.id.is_none()
            && next.analyzing.is_empty()
            && !self.meetings.review.busy()
            && next.stage == Stage::Idle
        {
            self.meetings.quitting = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if self.page != Page::Meetings || next.stage != Stage::Idle {
            self.meetings.leave();
            self.meetings.review.leave();
        }
        if !std::sync::Arc::ptr_eq(&self.live.agenda, &next.agenda) {
            self.meetings.connecting = false;
        }
        if last.id != v.id {
            self.notes.reload();
            self.meetings.transcript.clear();
            self.meetings.days = 0;
            self.meetings.title.clear();
            self.meetings.leave();
            if let Some(id) = last.id {
                self.notes.sync_transcript(id);
                if !self.meetings.quitting && self.page == Page::Meetings {
                    self.meetings.tab = 1;
                    self.meetings.filter.clear();
                    if let Some(db) = &self.notes.db {
                        if self.meetings.review.open(db, id).is_err() {
                            self.meetings.review.leave();
                        }
                        self.meetings.reveal = Some(Instant::now());
                    }
                }
            }
        }
        if let Some(id) = v.id
            && (last.version != v.version || last.id != v.id)
        {
            self.notes.sync_transcript(id);
            if let Some(db) = &self.notes.db
                && let Ok(n) = db.note(id)
            {
                self.meetings.transcript = n.transcript;
            }
        }
    }

    pub(super) fn meetings_page(&mut self, ui: &mut Ui) {
        if !self.notes.ready() {
            ui.label("Não consegui abrir as notas. Confira o espaço em disco.");
            return;
        }
        if self.live.meeting.id.is_some() {
            self.active_meeting(ui);
            return;
        }
        if self.meetings.review.active() {
            self.review_page(ui);
            return;
        }
        if let Some(tab) = preferences::selector(
            ui,
            "reunioes",
            &["Iniciar", "Histórico", "Calendários"],
            self.meetings.tab,
        ) && self.meetings.tab != tab
        {
            self.meetings.tab = tab;
            self.meetings.leave();
            self.meetings.reveal = Some(Instant::now());
        }
        ui.add_space(16.);
        if self.controller.desktop.motion
            && let Some(start) = self.meetings.reveal
        {
            let t = (start.elapsed().as_secs_f32() / 0.18).min(1.);
            if t < 1. {
                ui.set_opacity(0.5 + t * 0.5);
                ui.add_space(5. * (1. - t));
                ui.ctx().request_repaint();
            }
        }
        match self.meetings.tab {
            1 => self.meeting_history(ui),
            2 => self.calendar_page(ui),
            _ => self.setup_meeting(ui),
        }
    }

    fn setup_meeting(&mut self, ui: &mut Ui) {
        self.upcoming(ui);
        let m = &mut self.meetings;
        if m.loading.is_none() && !m.listed {
            m.refresh(ui.ctx());
            m.listed = true;
        }
        if let Some(rx) = &m.loading
            && let Ok(result) = rx.try_recv()
        {
            m.loading = None;
            match result {
                Ok(lists) => m.devices = lists,
                Err(_) => {
                    ui.label("Não consegui listar os dispositivos. Tente atualizar.");
                }
            }
        }
        m.folder = m
            .folder
            .filter(|id| self.notes.folders.iter().any(|f| f.id == *id));
        card(ui).inner_margin(20).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(title("Transcrever uma reunião", 19.));
            ui.add_space(6.);
            let hint =
                "O Whisper trabalha neste computador. Você pode fazer anotações enquanto conversa.";
            ui.label(RichText::new(hint).color(muted(ui)));
            ui.add_space(12.);
            let label = ui.strong("Título");
            ui.add(
                egui::TextEdit::singleline(&mut m.title)
                    .margin(Margin::symmetric(10, 8))
                    .char_limit(120)
                    .hint_text("Reunião sem título")
                    .desired_width(f32::INFINITY),
            )
            .labelled_by(label.id);
            if !self.notes.folders.is_empty() {
                ui.add_space(6.);
                let folder = self.notes.folders.iter().find(|f| Some(f.id) == m.folder);
                egui::ComboBox::from_label("Pasta da nota")
                    .selected_text(folder.map_or("Sem pasta", |f| &f.name))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut m.folder, None, "Sem pasta");
                        for f in &self.notes.folders {
                            ui.selectable_value(&mut m.folder, Some(f.id), &f.name);
                        }
                    });
            }
            ui.add_space(16.);
            line(ui);
            ui.add_space(10.);
            m.sources(ui);
            let hint=if rustwhisper::diarization::available(){
                "Para separar até 8 vozes, o app usa uma cópia temporária do áudio neste dispositivo e a apaga após a análise."
            } else {
                "Separação automática indisponível. Você poderá identificar as falas manualmente."
            };
            ui.label(RichText::new(hint).size(13.).color(muted(ui)));
            ui.add_space(10.);
            line(ui);
            ui.add_space(10.);
            let privacy = if m.disabled[1] {
                "Avise os participantes e peça autorização antes de iniciar."
            } else {
                concat!(
                    "Avise os participantes e peça autorização. O áudio do sistema inclui ",
                    "outras vozes, músicas e notificações da saída escolhida."
                )
            };
            ui.label(privacy);
            ui.add_space(12.);
            if m.disabled == [true, true] {
                ui.label("Ative pelo menos uma fonte de áudio.");
            } else if m.title.trim().len() > 320 || m.title.trim().contains(char::is_control) {
                ui.label("Encurte o título ou remova caracteres de controle.");
            } else if self.live.stage != Stage::Idle {
                ui.label("Conclua o ditado antes de iniciar.");
            } else {
                let (r, _) = ui.allocate_exact_size(vec2(165., 40.), egui::Sense::hover());
                if primary(ui, r, "Iniciar reunião") {
                    let title = m.title.trim();
                    let options = Options {
                        title: if title.is_empty() {
                            "Reunião sem título".into()
                        } else {
                            title.into()
                        },
                        folder: m.folder,
                        devices: m.selected.clone(),
                        enabled: m.disabled.map(|b| !b),
                        days: m.days,
                    };
                    if self
                        .controller
                        .actions
                        .send(Action::Meeting(Command::Start(options)))
                        .is_err()
                    {
                        ui.label("Reabra o aplicativo para iniciar.");
                    }
                }
            }
        });
        ui.add_space(16.);
        let mut detect = self.live.settings.detect;
        if ui
            .checkbox(&mut detect, "Sugerir reuniões e exibir lembretes da agenda")
            .changed()
        {
            self.send(Action::Detection(detect));
        }
        ui.label(RichText::new("O sistema informa quando outro app usa o microfone. Só capturamos áudio ao clicar em Iniciar reunião.").color(muted(ui)));
        if !self.meetings.disabled[1] {
            ui.label(RichText::new("Com o áudio do sistema ativo, a reunião pode terminar ao sair da chamada ou após um minuto de silêncio.").color(muted(ui)));
        }
    }
}
