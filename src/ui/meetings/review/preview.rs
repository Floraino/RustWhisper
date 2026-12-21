use super::*;
use std::sync::atomic::AtomicBool;

#[derive(PartialEq)]
pub(super) struct Pending {
    preview: notes::Preview,
    lines: Option<Vec<usize>>,
    template: String,
}

impl Pending {
    pub(super) fn send(self, query: String, template: String, flag: &AtomicBool) -> Result<Output> {
        let notes::Preview {
            route,
            mut messages,
            ..
        } = self.preview;
        if let Some(lines) = self.lines {
            let raw = complete(route, messages.remove(0), flag)?;
            let answer = meeting_chat::parse_content(&raw, &lines)?;
            Ok(Output::Question(query, answer))
        } else {
            let summary = minutes::summarize_parts(messages, |pair| complete(route, pair, flag))?;
            Ok(Output::Summary(template, summary))
        }
    }
}

impl Review {
    fn prepare(
        &self,
        question: bool,
        route: Route,
        record: &Record,
        templates: &[(String, String)],
    ) -> Result<Pending> {
        let body = &record.note.body;
        let text = record.transcript();
        let (lines, messages) = if question {
            let (lines, pair) =
                meeting_chat::messages(self.question.trim(), &text, body, &record.summary)?;
            ensure!(
                !lines.is_empty(),
                "Sem falas para responder. Nada foi enviado."
            );
            (Some(lines), vec![pair])
        } else {
            let hint = templates
                .iter()
                .find(|t| t.0 == self.template)
                .map_or("", |t| t.1.as_str());
            (None, minutes::messages(body, &text, &self.template, hint)?)
        };
        Ok(Pending {
            preview: notes::Preview {
                id: record.note.id,
                route,
                messages,
            },
            lines,
            template: self.template.clone(),
        })
    }

    pub(super) fn preview(&mut self, question: bool, route: Route) -> Result<()> {
        ensure!(
            !self.busy() && self.preview.is_none(),
            "Conclua a operação anterior."
        );
        let record = self.record.as_ref().context("Reunião indisponível.")?;
        self.preview = Some(self.prepare(question, route, record, &self.templates)?);
        Ok(())
    }

    pub(super) fn confirm(&mut self, db: &History, selected: Option<Route>) -> Result<Pending> {
        let pending = self
            .preview
            .take()
            .context("Confira a prévia da reunião.")?;
        let record = self.record.as_ref().context("Reunião indisponível.")?;
        let current = db.insight(record.note.id)?;
        let route = pending.preview.route;
        ensure!(
            selected == Some(route)
                && record.note.body == current.note.body
                && record.transcript() == current.transcript()
                && record.summary == current.summary
                && pending
                    == self.prepare(pending.lines.is_some(), route, &current, &db.templates()?)?,
            "A reunião, a pergunta ou o destino mudou. Confira uma nova prévia."
        );
        Ok(pending)
    }

    pub(super) fn review_cloud(&mut self, ui: &mut Ui, db: &History) -> Result<()> {
        let Some(pending) = &self.preview else {
            return Ok(());
        };
        let question = pending.lines.is_some();
        let label = if question {
            "Confira a pergunta e as falas"
        } else {
            if self.record.as_ref().is_some_and(|r| !r.summary.is_empty()) {
                ui.label("O novo resumo vai substituir o atual e as marcações das tarefas.");
            }
            "Confira o texto para o resumo"
        };
        match pending.preview.show(ui, label, question) {
            Some(true) => {
                let grant = self.confirm(db, Route::selected()?)?;
                self.launch(ui.ctx(), question, Some(grant));
            }
            Some(false) => self.preview = None,
            None => {}
        }
        Ok(())
    }
}
