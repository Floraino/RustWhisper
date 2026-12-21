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

#[derive(Default)]
pub(super) struct Meetings {
    pub quitting: bool,
    tab: usize,
    title: String,
    folder: Option<i64>,
    disabled: [bool; 2],
    selected: [Option<String>; 2],
    devices: [Vec<String>; 2],
    loading: Option<mpsc::Receiver<anyhow::Result<[Vec<String>; 2]>>>,
    days: u32,
    transcript: String,
    links: [Zeroizing<String>; 2],
    connecting: bool,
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
        self.page = Page::Meetings;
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
        let last = &self.live.meeting;
        let v = &next.meeting;
        if self.page != Page::Meetings || next.stage != Stage::Idle {
            self.meetings.leave();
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
                if self.meetings.quitting {
                    self.meetings.quitting = false;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                } else if self.page == Page::Meetings {
                    self.meetings.tab = 1;
                    self.meetings.filter.clear();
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
        let before = self.meetings.tab;
        ui.horizontal_wrapped(|ui| {
            Frame::new()
                .corner_radius(20)
                .inner_margin(4)
                .fill(neutral(ui, 38, 235))
                .show(ui, |ui| {
                    for (index, name) in ["Nova reunião", "Histórico", "Calendários"]
                        .iter()
                        .enumerate()
                    {
                        ui.selectable_value(&mut self.meetings.tab, index, *name);
                    }
                });
        });
        if before != self.meetings.tab {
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
        if m.loading.is_none() && m.devices.iter().all(Vec::is_empty) && m.reveal.is_some() {
            m.refresh(ui.ctx());
            m.reveal = None;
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
        card(ui).inner_margin(20).show(ui,|ui|{
            ui.set_width(ui.available_width());
            ui.label(title("Transcrever uma reunião",19.));
            ui.add_space(6.);
            ui.label(RichText::new("O Whisper trabalha neste computador. Você pode fazer anotações enquanto conversa.").color(muted(ui)));
            ui.add_space(12.);
            let label=ui.strong("Título");
            ui.add(egui::TextEdit::singleline(&mut m.title).margin(Margin::symmetric(10,8)).char_limit(120).hint_text("Reunião sem título").desired_width(f32::INFINITY)).labelled_by(label.id);
            if !self.notes.folders.is_empty(){
                ui.add_space(6.);
                egui::ComboBox::from_label("Pasta da nota").selected_text(self.notes.folders.iter().find(|f| Some(f.id)==m.folder).map_or("Sem pasta",|f|&f.name)).show_ui(ui,|ui|{
                    ui.selectable_value(&mut m.folder,None,"Sem pasta");
                    for f in &self.notes.folders{ui.selectable_value(&mut m.folder,Some(f.id),&f.name);}
                });
            }else{m.folder=None;}
            ui.add_space(16.);
            line(ui);
            ui.add_space(10.);
            ui.horizontal_wrapped(|ui|{
                ui.label(title("Fontes de áudio",15.));
                if m.loading.is_some(){ui.spinner();}else if ui.small_button("Atualizar dispositivos").clicked(){m.refresh(ui.ctx());}
            });
            for (i,source) in ["Microfone","Áudio do PC"].iter().enumerate(){
                ui.add_space(5.);
                ui.horizontal_wrapped(|ui|{
                    let mut enabled=!m.disabled[i];
                    ui.add_sized([130.,30.],egui::Checkbox::new(&mut enabled,*source));
                    m.disabled[i] = !enabled;
                    ui.add_enabled_ui(enabled,|ui|{
                        egui::ComboBox::from_id_salt(("dispositivo",i)).width(ui.available_width().clamp(140.,500.)).selected_text(m.selected[i].as_deref().unwrap_or("Padrão do Windows")).truncate().show_ui(ui,|ui|{
                            ui.selectable_value(&mut m.selected[i],None,"Padrão do Windows");
                            for name in &m.devices[i]{ui.selectable_value(&mut m.selected[i],Some(name.clone()),name);}
                        }).response.on_hover_text(*source);
                    });
                });
            }
            ui.add_space(10.);
            ui.horizontal_wrapped(|ui|{
                let mut keep=m.days!=0;
                if ui.checkbox(&mut keep,"Guardar trechos de áudio neste PC").changed(){m.days=if keep{30}else{0};}
                if keep{ui.add(egui::DragValue::new(&mut m.days).range(1..=90).suffix(" dias"));}
            });
            ui.add_space(10.);
            line(ui);
            ui.add_space(10.);
            ui.label(if m.disabled[1]{"Avise os participantes e peça autorização antes de iniciar."}else{"Avise os participantes e peça autorização. O áudio do PC inclui outras vozes, músicas e notificações da saída escolhida."});
            ui.add_space(12.);
            if m.disabled==[true,true]{
                ui.label("Ative pelo menos uma fonte de áudio.");
            }else if self.live.stage!=Stage::Idle{
                ui.label("Conclua o ditado antes de iniciar.");
            }else{
                let (r,_)=ui.allocate_exact_size(vec2(165.,40.),egui::Sense::hover());
                if primary(ui,r,"Iniciar reunião"){
                    let title=m.title.trim();
                    let options=Options{title:if title.is_empty(){"Reunião sem título".into()}else{title.into()},folder:m.folder,devices:m.selected.clone(),enabled:m.disabled.map(|b|!b),days:m.days};
                    if self.controller.actions.send(Action::Meeting(Command::Start(options))).is_err(){ui.label("Reabra o aplicativo para iniciar.");}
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
        ui.label(RichText::new("O Windows informa quando outro app usa o microfone. Só capturamos áudio ao clicar em Iniciar reunião.").color(muted(ui)));
        if !self.meetings.disabled[1] {
            ui.label(RichText::new("Com o áudio do PC ativo, a reunião pode terminar ao sair da chamada ou após um minuto de silêncio.").color(muted(ui)));
        }
    }
}
