use super::*;
use rustwhisper::calendar::Feed;

impl Panel {
    pub(super) fn upcoming(&mut self, ui: &mut Ui) {
        let now = jiff::Timestamp::now().as_second();
        let mut events = self
            .live
            .agenda
            .events
            .iter()
            .filter(|e| e.end > now)
            .peekable();
        if events.peek().is_none() {
            return;
        }
        ui.label(title("Na agenda", 16.));
        for event in events.take(if self.meetings.tab == 0 { 3 } else { 50 }) {
            ui.horizontal_wrapped(|ui| {
                if let Ok(t) = jiff::Timestamp::from_second(event.start) {
                    let t = t.to_zoned(jiff::tz::TimeZone::system());
                    ui.label(
                        RichText::new(t.strftime("%d/%m • %H:%M").to_string()).color(muted(ui)),
                    );
                }
                if ui
                    .link(&event.title)
                    .on_hover_text("Usar este título na reunião")
                    .clicked()
                {
                    self.meetings.title = event.title.clone();
                    self.meetings.tab = 0;
                    self.meetings.leave();
                }
            });
        }
        ui.add_space(12.);
    }
    pub(super) fn calendar_page(&mut self, ui: &mut Ui) {
        ui.label(title("Calendários", 19.));
        ui.label("Use um link privado iCalendar (.ics) para ver títulos e horários dos próximos sete dias. A agenda é opcional e a leitura é atualizada a cada 15 minutos.");
        ui.add_space(8.);
        ui.label(RichText::new("Quem tiver o link poderá ler a agenda. Guarde o link em segredo. O RustWhisper o salva no cofre do sistema. Desconectar remove o link deste dispositivo. Para revogar o acesso, use o provedor.").color(muted(ui)));
        ui.add_space(14.);
        let mut edit = None;
        for (i, feed) in agenda::FEEDS.into_iter().enumerate() {
            ui.push_id(i,|ui|{
                card(ui).inner_margin(16).show(ui,|ui|{
                    ui.set_width(ui.available_width());
                    let google=feed==Feed::Google;
                    let label=ui.label(title(if google{"Google Agenda"}else{"Microsoft Outlook"},16.));
                    ui.add_space(4.);
                    let connected=self.live.agenda.connected[i];
                    if connected{
                        ui.label("Conectado para leitura");
                    }else{
                        let tip = if google {
                            "Em Integrar agenda, copie o endereço secreto no formato iCal."
                        }else{
                            "Use um link ICS de leitura do Outlook somente se puder compartilhar a agenda."
                        };
                        ui.label(tip);
                        let mut field=egui::TextEdit::singleline(&mut *self.meetings.links[i]).password(true).margin(Margin::symmetric(10,8)).desired_width(f32::INFINITY).hint_text("Cole o link privado").char_limit(2048).show(ui);
                        field.state.clear_undoer();
                        field.response.labelled_by(label.id);
                    }
                    ui.add_space(6.);
                    if !self.live.agenda.errors[i].is_empty(){ui.label(&self.live.agenda.errors[i]);}
                    let can_edit=!self.meetings.connecting && (connected||!self.meetings.links[i].trim().is_empty());
                    if ui.add_enabled(can_edit,egui::Button::new(if connected{"Desconectar"}else{"Conectar calendário"})).clicked(){
                        edit=Some(if connected{agenda::Edit::Disconnect(feed)}else{agenda::Edit::Connect(feed,std::mem::take(&mut self.meetings.links[i]))});
                    }
                });
            });
            ui.add_space(12.);
        }
        if self.meetings.connecting {
            ui.spinner();
        } else if ui.button("Atualizar agora").clicked() {
            edit = Some(agenda::Edit::Refresh);
        }
        if let Some(edit) = edit {
            if self.controller.calendar.send(edit).is_ok() {
                self.meetings.connecting = true;
            } else {
                self.notify("Agenda indisponível. Reabra o aplicativo.");
            }
        }
        ui.add_space(16.);
        self.upcoming(ui);
    }
}
