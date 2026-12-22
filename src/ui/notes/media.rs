use super::*;
use crate::controller::media::{Event, Job, Source};
use rustwhisper::media::links::Link;
use std::path::PathBuf;

#[derive(Default)]
pub(in crate::ui) struct Import {
    job: Option<Job>,
    completed: Option<i64>,
    notice: Option<String>,
    fraction: Option<f32>,
    paused: bool,
    downloading: bool,
    show_link: bool,
    link: String,
}

impl Import {
    pub(in crate::ui) fn busy(&self) -> bool {
        self.job.is_some()
    }

    fn poll(&mut self, ctx: &egui::Context) -> Option<Result<i64>> {
        let job = self.job.as_ref()?;
        let result = loop {
            match job.events.try_recv() {
                Ok(Event::Download(fraction)) => {
                    self.downloading = true;
                    self.fraction = fraction;
                }
                Ok(Event::Progress(fraction)) => {
                    self.paused = false;
                    self.downloading = false;
                    self.fraction = fraction;
                }
                Ok(Event::Paused) => self.paused = true,
                Ok(Event::Finished(result)) => break result,
                Err(TryRecvError::Disconnected) => {
                    break Err(anyhow::anyhow!("A transcrição foi interrompida."));
                }
                Err(TryRecvError::Empty) => {
                    ctx.request_repaint_after(Duration::from_millis(150));
                    return None;
                }
            }
        };
        self.job = None;
        Some(result)
    }
}

fn dropped(files: &[egui::DroppedFile]) -> Option<Result<PathBuf>> {
    match files {
        [] => None,
        [file] => Some(
            file.path
                .clone()
                .context("Escolha um arquivo neste computador."),
        ),
        _ => Some(Err(anyhow::anyhow!("Transcreva um arquivo por vez."))),
    }
}

impl Panel {
    pub(in crate::ui) fn receive_media(&mut self, ctx: &egui::Context) {
        if let Some(result) = self.notes.media.poll(ctx) {
            match result {
                Ok(id) => {
                    self.notes.media.completed = Some(id);
                    self.notes.reload();
                    self.notify("Transcrição salva em Notas.");
                }
                Err(err) => {
                    let notice = err.to_string();
                    self.notes.media.notice = Some(notice.clone());
                    self.notify(notice);
                }
            }
        }
    }

    pub(super) fn media_bar(&mut self, ui: &mut Ui) {
        if let Some(job) = &self.notes.media.job {
            ui.horizontal_wrapped(|ui| {
                let label = if job.saving() {
                    "Salvando nota…"
                } else if job.cancelled() {
                    "Cancelando…"
                } else if self.notes.media.downloading {
                    "Baixando mídia…"
                } else if self.notes.media.paused {
                    if self.live.meeting.can_start(self.live.stage) {
                        "Retomando a transcrição…"
                    } else {
                        "Aguardando o ditado ou a reunião…"
                    }
                } else {
                    "Transcrevendo arquivo neste dispositivo…"
                };
                if self.notes.media.fraction.is_none() && ui.style().animation_time > 0. {
                    ui.spinner();
                }
                ui.label(label);
                let cancel = if self.notes.media.downloading {
                    "Cancelar download"
                } else {
                    "Cancelar transcrição"
                };
                if !job.saving() && !job.cancelled() && ui.button(cancel).clicked() {
                    job.cancel();
                }
            });
            if let Some(progress) = self.notes.media.fraction {
                ui.add(egui::ProgressBar::new(progress).show_percentage());
            }
            return;
        }

        let editable = self.dialog == Dialog::None && !self.transfer.writing && !self.backup.busy();
        let mut focus_link = false;
        let chosen = ui
            .horizontal_wrapped(|ui| {
                let clicked = ui
                    .add_enabled(editable, egui::Button::new("Transcrever arquivo…"))
                    .clicked();
                if ui
                    .add_enabled(editable, egui::Button::new("Transcrever link…"))
                    .clicked()
                {
                    focus_link = !self.notes.media.show_link;
                    self.notes.media.show_link = true;
                }
                ui.label(
                    RichText::new("Ou arraste um áudio ou vídeo para esta página.")
                        .color(muted(ui)),
                );
                clicked
            })
            .inner;
        let mut link = None;
        if self.notes.media.show_link && editable {
            ui.horizontal_wrapped(|ui| {
                let label = ui.label("Link de áudio, vídeo ou YouTube");
                let mut field = egui::TextEdit::singleline(&mut self.notes.media.link)
                    .char_limit(8192)
                    .hint_text("https://…")
                    .desired_width(250.)
                    .show(ui);
                field.state.clear_undoer();
                let response = field.response.labelled_by(label.id);
                if focus_link {
                    response.request_focus();
                }
                let enter = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if ui.button("Baixar e transcrever").clicked() || enter {
                    link = Some(Link::parse(&self.notes.media.link).map(Source::Link));
                }
                if ui.button("Fechar").clicked() {
                    self.notes.media.link.clear();
                    self.notes.media.show_link = false;
                }
            });
            ui.label(
                RichText::new("O app baixa a mídia e transcreve neste dispositivo.")
                    .color(muted(ui)),
            );
        }
        if let Some(id) = self.notes.media.completed {
            ui.horizontal_wrapped(|ui| {
                ui.label("Transcrição salva.");
                if ui.button("Abrir nota").clicked() {
                    self.notes.select(id);
                    if self.notes.id() == Some(id) {
                        self.notes.filter = self.notes.current.as_ref().and_then(|n| n.folder);
                        self.notes.media.completed = None;
                    }
                }
            });
        }
        if let Some(notice) = &self.notes.media.notice {
            ui.label(notice);
        }
        if !editable {
            return;
        }
        let selection = if link.is_some() {
            link
        } else if chosen {
            crate::desktop::choose_media(self.controller.desktop.panel)
                .transpose()
                .map(|result| result.map(Source::File))
        } else {
            ui.input(|i| dropped(&i.raw.dropped_files))
                .map(|result| result.map(Source::File))
        };
        let Some(selection) = selection else { return };
        self.notes.media.notice = None;
        let speech = self.live.settings.speech();
        let next = selection.and_then(|source| {
            ensure!(
                speech.0.installed(),
                "Baixe o modelo local em Configurações → Voz antes de transcrever."
            );
            Job::start(
                source,
                self.notes.filter,
                speech,
                self.controller.actions.clone(),
            )
        });
        match next {
            Ok(job) => {
                self.notes.media = Import {
                    job: Some(job),
                    ..Default::default()
                };
                ui.ctx().request_repaint();
            }
            Err(err) => self.notes.media.notice = Some(err.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_single_local_file_can_be_dropped() {
        assert!(dropped(&[]).is_none());
        let file = egui::DroppedFile {
            path: Some("fala.mp4".into()),
            ..Default::default()
        };
        assert_eq!(
            dropped(std::slice::from_ref(&file)).unwrap().unwrap(),
            PathBuf::from("fala.mp4")
        );
        assert!(dropped(&[file.clone(), file]).unwrap().is_err());
        assert!(dropped(&[egui::DroppedFile::default()]).unwrap().is_err());
    }
}
