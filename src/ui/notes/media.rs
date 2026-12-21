use super::*;
use crate::controller::media::{Event, Job};
use std::path::PathBuf;

#[derive(Default)]
pub(in crate::ui) struct Import {
    job: Option<Job>,
    completed: Option<i64>,
    notice: Option<String>,
    fraction: Option<f32>,
    paused: bool,
}

impl Import {
    pub(in crate::ui) fn busy(&self) -> bool {
        self.job.is_some()
    }

    fn poll(&mut self, ctx: &egui::Context) -> Option<Result<i64>> {
        let job = self.job.as_ref()?;
        let result = loop {
            match job.events.try_recv() {
                Ok(Event::Progress(fraction)) => {
                    self.paused = false;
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
                if !job.saving() && !job.cancelled() && ui.button("Cancelar transcrição").clicked()
                {
                    job.cancel();
                }
            });
            if let Some(progress) = self.notes.media.fraction {
                ui.add(egui::ProgressBar::new(progress).show_percentage());
            }
            return;
        }

        let chosen = ui
            .horizontal_wrapped(|ui| {
                let clicked = ui.button("Transcrever arquivo…").clicked();
                ui.label(
                    RichText::new("Ou arraste um áudio ou vídeo para esta página.")
                        .color(muted(ui)),
                );
                clicked
            })
            .inner;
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
        if self.dialog != Dialog::None || self.transfer.writing || self.backup.busy() {
            return;
        }
        let selection = if chosen {
            crate::desktop::choose_media(self.controller.desktop.panel).transpose()
        } else {
            ui.input(|i| dropped(&i.raw.dropped_files))
        };
        let Some(selection) = selection else { return };
        self.notes.media.notice = None;
        let model = self.live.settings.model;
        let next = selection.and_then(|path| {
            ensure!(
                model.installed(),
                "Baixe o modelo local em Configurações → Voz antes de transcrever."
            );
            Job::start(
                path,
                self.notes.filter,
                model,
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
