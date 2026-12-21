use super::*;
use rustwhisper::history::openwhispr::{self, Batch};
use std::path::PathBuf;

struct Preview {
    data: Batch,
    new_folders: usize,
}

#[derive(Default)]
pub(in crate::ui) struct Transfer {
    reading: Option<Receiver<anyhow::Result<Preview>>>,
    preview: Option<Preview>,
    pub(in crate::ui) writing: bool,
    error: String,
}

impl Panel {
    pub(in crate::ui) fn import_dialog(&mut self, ui: &mut Ui, height: f32) {
        Frame::new().inner_margin(20).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(title("Importar do OpenWhispr", 18.));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("Fechar").clicked() {
                        self.open(Dialog::None);
                    }
                });
            });
            ui.add_space(8.);
            egui::ScrollArea::vertical()
                .max_height(height - 72.)
                .show(ui, |ui| self.preview_import(ui));
        });
    }

    fn preview_import(&mut self, ui: &mut Ui) {
        ui.set_width(ui.available_width());
        if self.transfer.writing {
            ui.spinner();
            ui.label("Salvando no RustWhisper…");
            return;
        }
        if let Some(rx) = &self.transfer.reading {
            match rx.try_recv() {
                Ok(result) => {
                    ui.ctx().request_repaint();
                    self.transfer.reading = None;
                    match result {
                        Ok(p) => self.transfer.preview = Some(p),
                        Err(e) => self.transfer.error = e.to_string(),
                    }
                }
                Err(TryRecvError::Empty) => {
                    ui.spinner();
                    ui.label("Conferindo a cópia…");
                    return;
                }
                Err(_) => {
                    self.transfer.reading = None;
                    self.transfer.error = "Não consegui ler a cópia.".into();
                }
            }
        }
        if !self.transfer.error.is_empty() {
            ui.colored_label(ui.visuals().error_fg_color, &self.transfer.error);
        }
        if let Some(p) = &self.transfer.preview {
            let b = &p.data;
            ui.label(title("Confira antes de importar", 15.));
            let count = |n: usize, one: &str, many: &str| {
                format!("{n} {}", if n == 1 { one } else { many })
            };
            ui.label(format!(
                "{}  ·  {}  ·  {}",
                count(p.new_folders, "pasta nova", "pastas novas"),
                count(b.notes.len(), "nota", "notas"),
                count(b.dictations.len(), "ditado", "ditados")
            ));
            ui.label(format!(
                "{}  ·  {}",
                count(
                    b.notes.iter().filter(|n| !n.enhanced.is_empty()).count(),
                    "resumo",
                    "resumos"
                ),
                count(
                    b.notes.iter().filter(|n| !n.transcript.is_empty()).count(),
                    "transcrição",
                    "transcrições"
                )
            ));
            if b.skipped > 0 {
                let excluded = count(b.skipped, "item ignorado", "itens ignorados");
                ui.label(
                    RichText::new(format!(
                        "{excluded} por repetição ou por ficar fora da seleção pessoal."
                    ))
                    .color(muted(ui)),
                );
            }
            ui.add_space(6.);
            for n in b.notes.iter().take(3) {
                ui.add(egui::Label::new(format!("• {}", display(&n.title))).truncate());
            }
            for d in b.dictations.iter().take(2) {
                ui.add(
                    egui::Label::new(format!("• {}", d.text.chars().take(72).collect::<String>()))
                        .truncate(),
                );
            }
            ui.add_space(8.);
            line(ui);
            ui.label("As edições locais e as estatísticas ficam como estão. Nenhum áudio, conta ou chave será importado.");
            let ready = p.new_folders + b.notes.len() + b.dictations.len() > 0;
            if !ready {
                ui.label("Não há itens novos para importar.");
            }
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(
                        ready && self.failure.is_none() && self.live.stage == Stage::Idle,
                        egui::Button::new(
                            RichText::new("Confirmar importação").color(Color32::WHITE),
                        )
                        .fill(Color32::from_rgb(49, 95, 205)),
                    )
                    .clicked()
                {
                    let batch = self.transfer.preview.take().unwrap().data;
                    self.transfer.writing = true;
                    self.send(Action::Import(Box::new(batch)));
                }
                if ui.button("Cancelar").clicked() {
                    self.open(Dialog::None);
                }
            });
        } else {
            ui.label(title(
                "Traga suas notas e ditados para este dispositivo",
                16.,
            ));
            ui.label("Encerre o OpenWhispr. Vamos fazer uma cópia temporária em memória, sem alterar o arquivo original.");
            ui.add_space(6.);
            ui.label(RichText::new("Só entram itens de uma área pessoal identificável. Você confere a seleção antes de salvar.").color(muted(ui)));
            ui.add_space(12.);
            ui.horizontal_wrapped(|ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(194., 36.), egui::Sense::hover());
                if primary(ui, rect, "Conferir neste dispositivo") {
                    #[cfg(windows)]
                    let folder = std::env::var_os("APPDATA").map(PathBuf::from);
                    #[cfg(target_os = "macos")]
                    let folder = std::env::var_os("HOME")
                        .map(|h| PathBuf::from(h).join("Library/Application Support"));
                    if let Some(folder) = folder {
                        self.transfer
                            .read(folder.join("open-whispr/transcriptions.db"), ui.ctx());
                    } else {
                        self.transfer.error =
                            "Pasta indisponível. Selecione o arquivo manualmente.".into();
                    }
                }
                if ui.button("Escolher arquivo…").clicked() {
                    match crate::desktop::choose_database(self.controller.desktop.panel) {
                        Ok(Some(path)) => self.transfer.read(path, ui.ctx()),
                        Ok(None) => {}
                        Err(_) => {
                            self.transfer.error = "Não consegui abrir o seletor de arquivos.".into()
                        }
                    }
                }
            });
            ui.add_space(6.);
            ui.label(
                RichText::new(if cfg!(target_os = "macos") {
                    "Arquivo padrão em ~/Library/Application Support/open-whispr/transcriptions.db"
                } else {
                    r"Arquivo padrão em %APPDATA%\open-whispr\transcriptions.db"
                })
                .size(12.)
                .color(muted(ui)),
            );
        }
    }
}

impl Transfer {
    fn read(&mut self, path: PathBuf, ctx: &egui::Context) {
        let (tx, rx) = mpsc::channel();
        self.error.clear();
        self.reading = Some(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = openwhispr::read(&path).and_then(|mut data| {
                let new_folders = database()
                    .and_then(|db| db.filter_import(&mut data))
                    .map_err(|_| anyhow::anyhow!("Não consegui verificar os itens anteriores."))?;
                Ok(Preview { data, new_folders })
            });
            let _ = tx.send(result);
            ctx.request_repaint();
        });
    }
}
