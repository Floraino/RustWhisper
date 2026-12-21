mod list;
#[cfg(test)]
mod tests;
mod welcome;
use super::*;
use crate::controller::Edit;
use rustwhisper::history::vocabulary::{Kind, Rule};
use std::sync::Arc;

#[derive(Default)]
pub(super) struct Dictionary {
    pub rules: Arc<[Rule]>,
    pub saving: bool,
    pub error: String,
    snippets: bool,
    search: String,
    words: String,
    editing: Option<Rule>,
    deleting: Option<i64>,
    focus: bool,
}

fn matches(rule: &Rule, snippets: bool, query: &str) -> bool {
    (rule.kind == Kind::Snippet) == snippets
        && (query.is_empty()
            || rule.trigger.to_lowercase().contains(query)
            || rule.value.to_lowercase().contains(query))
}

impl Panel {
    pub(super) fn vocabulary(&mut self, ui: &mut Ui) {
        let idle = self.live.stage == Stage::Idle;
        if !idle {
            ui.label("Conclua o ditado antes de editar o dicionário.");
        }
        let d = &mut self.dictionary;
        let command = ui.add_enabled_ui(idle && !d.saving, |ui| d.show(ui)).inner;
        if let Some(edit) = command {
            d.saving = true;
            self.send(Action::Edit(edit));
        }
    }
}

impl Dictionary {
    pub fn cancel(&mut self) {
        self.editing = None;
        self.deleting = None;
        self.error.clear();
        self.focus = false;
    }
    pub fn saved(&mut self) {
        if self.deleting.is_none() {
            self.search.clear();
            if self.editing.is_none() {
                self.words.clear();
            }
        }
        self.cancel();
    }
    fn edit(&mut self, rule: Rule) {
        self.cancel();
        self.editing = Some(rule);
        self.focus = true;
    }
    fn create(&mut self) {
        self.edit(Rule {
            id: 0,
            kind: if self.snippets {
                Kind::Snippet
            } else {
                Kind::Replace
            },
            trigger: String::new(),
            value: String::new(),
        });
    }
    fn show(&mut self, ui: &mut Ui) -> Option<Edit> {
        let mut change = None;
        let editing = self.editing.is_some();
        ui.horizontal(|ui| {
            ui.add_enabled_ui(!editing, |ui| {
                if let Some(tab) = preferences::selector(
                    ui,
                    "vocab",
                    &["Dicionário", "Snippets"],
                    usize::from(self.snippets),
                ) && (tab == 1) != self.snippets
                {
                    self.snippets = tab == 1;
                    self.search.clear();
                    self.cancel();
                }
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if editing || (self.snippets && !self.rules.iter().any(|r| r.kind == Kind::Snippet))
                {
                    return;
                }
                let label = if self.snippets {
                    "+   Criar snippet"
                } else {
                    "+   Criar correção"
                };
                if ui.add(egui::Button::new(label).corner_radius(8.)).clicked() {
                    self.create();
                }
            });
        });
        ui.add_space(13.);
        if let Some(rule) = &mut self.editing {
            let mut cancel = false;
            card(ui).inner_margin(18).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.visuals_mut().selection.stroke = Stroke::new(1_f32, BLUE);
                let action = match rule.kind {
                    Kind::Word => "Editar palavra",
                    Kind::Replace => "Correção automática",
                    Kind::Snippet => "Atalho de voz",
                };
                ui.label(title(action, 18.));
                ui.add_space(8.);
                let label = match rule.kind {
                    Kind::Word => "Grafia correta",
                    Kind::Replace => "Quando o Whisper escrever",
                    Kind::Snippet => "Quando eu disser",
                };
                let name = ui.label(label);
                let input = ui
                    .add(
                        egui::TextEdit::singleline(&mut rule.trigger)
                            .desired_width(f32::INFINITY)
                            .char_limit(100)
                            .margin(9),
                    )
                    .labelled_by(name.id);
                if std::mem::take(&mut self.focus) {
                    input.request_focus();
                    input.scroll_to_me(Some(Align::Center));
                }
                let mut enter = input.lost_focus()
                    && ui.input(|i| i.key_pressed(egui::Key::Enter))
                    && rule.kind == Kind::Word;
                if rule.kind != Kind::Word {
                    ui.add_space(7.);
                    let snippet = rule.kind == Kind::Snippet;
                    let name = ui.label(if snippet {
                        "Inserir este texto"
                    } else {
                        "Substituir por"
                    });
                    let field = if snippet {
                        egui::TextEdit::multiline(&mut rule.value).desired_rows(5)
                    } else {
                        egui::TextEdit::singleline(&mut rule.value)
                    };
                    let r = ui
                        .add(field.desired_width(f32::INFINITY).margin(9))
                        .labelled_by(name.id);
                    if snippet {
                        ui.label(
                            RichText::new(
                                "Use {{data}} para o dia de hoje e {{hora}} para a hora local.",
                            )
                            .color(muted(ui)),
                        );
                        ui.label(
                            RichText::new(
                                "Se o campo não aceitar várias linhas, revise e use Copiar.",
                            )
                            .color(muted(ui)),
                        );
                    } else {
                        enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    }
                }
                ui.add_space(10.);
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(111., 36.), egui::Sense::hover());
                    if primary(ui, r, "Salvar") || enter {
                        change = Some(Edit::Put(
                            (rule.id > 0).then_some(rule.id),
                            rule.kind,
                            rule.trigger.clone(),
                            rule.value.clone(),
                        ));
                    }
                    cancel = ui.button("Cancelar").clicked();
                });
            });
            if cancel {
                self.cancel();
            }
        } else if !self.snippets {
            card(ui)
                .fill(surface(ui))
                .corner_radius(8)
                .inner_margin(Margin::symmetric(10, 5))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let r = ui.add(
                            egui::TextEdit::multiline(&mut self.words)
                                .return_key(None)
                                .desired_rows(1)
                                .desired_width(ui.available_width() - 108.)
                                .hint_text(
                                    RichText::new(if ui.available_width() < 480. {
                                        "Separe por vírgulas ou linhas"
                                    } else {
                                        "Adicione palavras separadas por vírgulas ou linhas"
                                    })
                                    .size(13.)
                                    .color(muted(ui)),
                                )
                                .frame(false)
                                .char_limit(262144),
                        );
                        if std::mem::take(&mut self.focus) {
                            r.request_focus();
                            r.scroll_to_me(None);
                        }
                        let enter = r.has_focus()
                            && ui.input_mut(|i| {
                                i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
                            });
                        if ui
                            .add_enabled(
                                !self.words.trim().is_empty(),
                                egui::Button::new("Adicionar").corner_radius(6.),
                            )
                            .clicked()
                            || enter
                        {
                            self.deleting = None;
                            change = Some(Edit::Words(self.words.clone()));
                        }
                    });
                });
        }
        if !self.error.is_empty() {
            ui.colored_label(ui.visuals().error_fg_color, &self.error);
        }
        ui.add_space(7.);
        if self.editing.is_some() {
            return change;
        }
        if !self.rules.iter().any(|r| matches(r, self.snippets, "")) {
            if welcome::empty(ui, self.snippets) {
                if self.snippets {
                    self.create();
                } else {
                    self.focus = true;
                }
                ui.ctx().request_repaint();
            }
            return change;
        }
        if let Some(edit) = self.list(ui) {
            return Some(edit);
        }
        change
    }
}
