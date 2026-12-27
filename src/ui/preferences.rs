use super::*;
use rustwhisper::platform::Shortcut;
use rustwhisper::tone::{APPS, Tone};
#[cfg(windows)]
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_F1, VK_RCONTROL};
#[cfg(target_os = "macos")]
const VK_F1: u16 = 0x70;

pub(super) const PRIVACY: usize = 5;
pub(super) const ECONOMY: usize = 6;

fn candidate(key: egui::Key, m: egui::Modifiers) -> anyhow::Result<Shortcut> {
    let name = key.name();
    let vk = if let Some(n) = name
        .strip_prefix('F')
        .and_then(|s| s.parse::<u16>().ok())
        .filter(|n| (1..=24).contains(n))
    {
        VK_F1 + n - 1
    } else if name.len() == 1 && name.as_bytes()[0].is_ascii_alphanumeric() {
        u16::from(name.as_bytes()[0])
    } else {
        0
    };
    Shortcut::new(m.ctrl, m.alt, m.shift, vk)
}

impl Panel {
    pub(super) fn finish_binding(&mut self, new: Option<Shortcut>) {
        self.binding = false;
        #[cfg(windows)]
        {
            self.right_ctrl = false;
        }
        let Some(h) = &self.controller.hotkey else {
            return;
        };
        let change = new.map(|key| h.change(key)).transpose();
        let resumed = h.suspend(false);
        self.feedback = match change.and(resumed) {
            Err(e) => e.to_string(),
            Ok(()) => {
                if let Some(key) = new {
                    self.send(Action::Shortcut(key));
                    "Atalho atualizado.".into()
                } else {
                    String::new()
                }
            }
        };
    }

    pub(super) fn capture(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| !i.focused || i.key_pressed(egui::Key::Escape)) {
            self.finish_binding(None);
            return;
        }
        ctx.request_repaint_after(Duration::from_millis(16));
        let old = self.controller.hotkey.as_ref().and_then(|h| h.recorded());
        let pressed = ctx.input(|i| {
            i.events.iter().find_map(|e| {
                if let egui::Event::Key {
                    key,
                    pressed: true,
                    repeat: false,
                    modifiers,
                    ..
                } = e
                {
                    Some(candidate(*key, *modifiers))
                } else {
                    None
                }
            })
        });
        #[cfg(target_os = "macos")]
        let key = old.map(Ok).or(pressed);
        #[cfg(windows)]
        let key = {
            let right = unsafe { GetAsyncKeyState(VK_RCONTROL.into()) } < 0;
            let old = old.filter(|shortcut| shortcut.code() >> 16 != u32::from(VK_RCONTROL));
            let key = pressed.or_else(|| old.map(Ok)).or_else(|| {
                (self.right_ctrl && !right).then(|| Shortcut::new(false, false, false, VK_RCONTROL))
            });
            self.right_ctrl = right && key.is_none();
            key
        };
        match key {
            Some(Ok(k)) => self.finish_binding(Some(k)),
            Some(Err(e)) => self.feedback = e.to_string(),
            None => {}
        }
    }

    pub(super) fn preferences(&mut self, ui: &mut Ui, height: f32) {
        let w = ui.available_width();
        let small = w < 740.;
        let stacked = w < 680.;
        let menu_height = if stacked { 88. } else { 58. };
        let (rect, _) = ui.allocate_exact_size(vec2(w, height), egui::Sense::hover());
        let left = if small {
            0.
        } else {
            (w * 0.23).clamp(202., 224.)
        };
        let menu = Rect::from_min_size(
            rect.min,
            if small {
                vec2(w, menu_height)
            } else {
                vec2(left, height)
            },
        );
        let radius = egui::CornerRadius {
            nw: 11,
            sw: if small { 0 } else { 11 },
            ne: if small { 11 } else { 0 },
            se: 0,
        };
        ui.painter().rect_filled(menu, radius, surface(ui));
        let labels = [
            if small { "Geral" } else { "Preferências" },
            "Atalhos",
            "Sistema",
            "Voz",
            "Nuvem",
            if small {
                "Dados"
            } else {
                "Privacidade e dados"
            },
            if small { "IA" } else { "IA e consumo" },
        ];
        if !small {
            let c = menu.left_top() + vec2(33., 36.);
            ui.painter().circle_filled(c, 14., selected(ui));
            ui.painter()
                .text(c, Align2::CENTER_CENTER, "RW", bold(10.), accent(ui));
            ui.painter().text(
                c + vec2(24., 0.),
                Align2::LEFT_CENTER,
                "RustWhisper",
                bold(14.),
                ui.visuals().text_color(),
            );
            ui.painter().text(
                menu.left_top() + vec2(17., 78.),
                Align2::LEFT_TOP,
                "Aplicativo",
                bold(12.),
                muted(ui),
            );
            ui.painter()
                .vline(menu.right(), rect.y_range(), Stroke::new(1_f32, border(ui)));
        }
        for (i, name) in labels.iter().enumerate() {
            let b = if small {
                let columns = if stacked { 4 } else { labels.len() };
                let width = (w - 62.) / columns as f32;
                Rect::from_min_size(
                    rect.min
                        + vec2(
                            10. + (i % columns) as f32 * width,
                            12. + (i / columns) as f32 * 34.,
                        ),
                    vec2(width, 32.),
                )
            } else {
                Rect::from_min_size(
                    rect.min + vec2(9., 104. + i as f32 * 34.),
                    vec2(left - 18., 30.),
                )
            };
            let r = control(ui, b, ("category", i), name);
            let k = motion(ui, r.id, r.hovered() || i == self.tab, 0.1);
            ui.painter()
                .rect_filled(b, 6., neutral(ui, 255, 0).gamma_multiply(k * 0.065));
            let active = i == self.tab;
            if !small {
                glyph(
                    ui,
                    [
                        Icon::Menu,
                        Icon::Key,
                        Icon::Settings,
                        Icon::Mic,
                        Icon::Cloud,
                        Icon::Folder,
                        Icon::Stats,
                    ][i],
                    b.left_center() + vec2(16., 0.),
                    if active { BLUE } else { muted(ui) },
                );
            }
            let (location, align) = if small {
                (b.center(), Align2::CENTER_CENTER)
            } else {
                (b.left_center() + vec2(32., 0.), Align2::LEFT_CENTER)
            };
            ui.painter().text(
                location,
                align,
                *name,
                bold(13.5),
                if active {
                    ui.visuals().text_color()
                } else {
                    neutral(ui, 192, 70)
                },
            );
            if r.clicked() && self.tab != i && !self.backup.busy() {
                if self.binding {
                    self.finish_binding(None);
                }
                self.cloud = Default::default();
                self.economy = Default::default();
                self.backup = Default::default();
                self.catalog.removing = None;
                self.catalog.disable = false;
                self.tab = i;
                self.reset = false;
                self.feedback.clear();
            }
        }
        if icon_button(
            ui,
            Rect::from_center_size(rect.right_top() + vec2(-26., 26.), vec2(32., 32.)),
            "Fechar configurações",
            Icon::Close,
        ) {
            self.open(Dialog::None);
            return;
        }
        let b = Rect::from_min_max(
            rect.min
                + vec2(
                    left + if small { 16. } else { 44. },
                    if small { menu_height + 12. } else { 27. },
                ),
            rect.max - vec2(if small { 16. } else { 48. }, 16.),
        );
        let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(b));
        inner.set_clip_rect(b);
        egui::ScrollArea::vertical().id_salt(("prefs",self.tab)).show(&mut inner,|ui|{
            ui.set_width(ui.available_width());
            ui.label(title(match self.tab { PRIVACY=>"Privacidade e dados",ECONOMY=>"IA e consumo",_=>labels[self.tab]},18.));
            hint(ui,["Ajuste o tema, a bolinha e o tom do ditado.","Escolha como começar e terminar um ditado.","Controle a inicialização e os dados deste computador.","Escolha o idioma da fala e o motor de voz deste dispositivo.","Escolha onde finalizar os ditados e gerencie suas chaves.", "Crie um arquivo protegido ou restaure um backup neste computador.","Acompanhe a memória e escolha o serviço de IA de texto."][self.tab]);
            ui.add_space(16.);
            if self.tab==ECONOMY {
                self.economy_panel(ui);
                return;
            }
            if self.tab>=2 && !self.live.meeting.can_start(self.live.stage){
                ui.label("Conclua o ditado ou a reunião antes de alterar estas opções.");
                return;
            }
            let settings=self.live.settings;
            match self.tab{
                0 if self.dev.browsing => dev::browse(ui, &mut self.dev),
                0=>{
                    group(ui,"Tema",|ui|{
                        if let Some(i)=selector(ui,"dark",&["Claro","Escuro"],usize::from(settings.dark)){
                            self.send(Action::Dark(i==1));
                        }
                    });
                    group(ui,"Posição da bolinha",|ui|{
                        let pos=[[0.,0.],[1.,0.],[0.,1.],[1.,1.]];
                        for (i,name) in ["Superior esquerdo","Superior direito","Inferior esquerdo","Inferior direito"].iter().enumerate(){
                            let (rect,_)=ui.allocate_exact_size(vec2(46.,34.),egui::Sense::hover());
                            let r=control(ui,rect,("corner",i),name).on_hover_text(*name);
                            if r.clicked(){self.send(Action::Position(pos[i]));}
                            let active=settings.pos==pos[i];
                            let color=if active || r.hovered(){BLUE}else{muted(ui)};
                            ui.painter().rect(rect,7.,if active{selected(ui)}else{surface(ui)},Stroke::new(1.3_f32,color),StrokeKind::Inside);
                            ui.painter().circle_filled(rect.shrink(9.).lerp_inside(vec2(pos[i][0],pos[i][1])),4.,color);
                        }
                    });
                    hint(ui,"Você também pode arrastar a bolinha pela tela.");
                    ui.add_space(17.);
                    self.dev_settings(ui);
                    self.tones(ui);
                }
                1=>self.shortcuts(ui),
                3=>self.models(ui),
                4=>self.providers(ui),
                PRIVACY => self.backup_panel(ui),
                _=>{
                    group(ui,"Iniciar com o sistema",|ui|{
                        if let Ok(enabled)=self.startup && toggle(ui, "autostart", "início com o sistema", enabled){
                            match startup::set(!enabled){
                                Ok(())=>{self.startup=Ok(!enabled);self.feedback.clear();}
                                Err(e)=>{
                                    self.startup = startup::enabled().map_err(|err|err.to_string());
                                    self.feedback=if self.startup.is_err(){String::new()}else{e.to_string()};
                                }
                            }
                        }
                    });
                    hint(ui,"Ao entrar, abrir em segundo plano com a bolinha visível e o microfone desligado.");
                    if let Err(e)=&self.startup{ui.label(e);}
                    ui.add_space(20.);
                    self.retention(ui);
                    group(ui,"Estatísticas",|ui|{
                        if ui.add_enabled(self.live.stage==Stage::Idle,egui::Button::new("Zerar estatísticas")).clicked(){self.reset=true;}
                    });
                    if self.reset{
                        ui.label("Zerar os totais, as sequências e o calendário? Os textos serão mantidos. Essa ação é permanente.");
                        ui.horizontal_wrapped(|ui|{
                            if ui.button("Cancelar").clicked(){self.reset=false;}
                            if ui.add_enabled(self.live.stage==Stage::Idle,egui::Button::new("Confirmar e zerar")).clicked(){
                                self.send(Action::ResetStats);self.reset=false;
                            }
                        });
                    }
                }
            }
            if !self.feedback.is_empty(){ui.label(&self.feedback);}
            if self.live.notice.starts_with("Preferência"){ui.label(&self.live.notice);}
        });
    }

    fn tones(&mut self, ui: &mut Ui) {
        ui.label(title("Tom por aplicativo", 15.));
        hint(
            ui,
            "Vale para a correção automática na nuvem. O serviço recebe o texto e o tom, sem o nome do aplicativo ou o título da janela. Sem alteração não envia nada.",
        );
        if ui.button("Abrir IA e consumo").clicked() {
            self.tab = ECONOMY;
        }
        ui.add_space(8.);
        let idle = self.live.stage == Stage::Idle;
        for (i, app) in APPS.iter().enumerate() {
            let saved = self.live.settings.tones.get(i);
            let mut tone = saved;
            group(ui, app.name, |ui| {
                ui.add_enabled_ui(idle, |ui| {
                    let combo = egui::ComboBox::from_id_salt(("tone", i))
                        .width(150.)
                        .selected_text(tone.name())
                        .show_ui(ui, |ui| {
                            for option in Tone::ALL {
                                ui.selectable_value(&mut tone, option, option.name());
                            }
                        });
                    ui.ctx().accesskit_node_builder(combo.response.id, |n| {
                        n.set_label(format!("Tom em {}", app.name))
                    });
                });
            });
            if tone != saved {
                self.send(Action::Tone(i, tone));
            }
        }
    }

    fn shortcuts(&mut self, ui: &mut Ui) {
        let settings = self.live.settings;
        let available = self.live.stage == Stage::Idle && self.controller.hotkey.is_some();
        group(ui, "Atalho de ditado", |ui| {
            ui.label(title(settings.shortcut.to_string(), 14.).color(accent(ui)));
            if ui
                .add_enabled(
                    available,
                    egui::Button::new(if self.binding {
                        "Cancelar"
                    } else {
                        "Alterar atalho"
                    }),
                )
                .clicked()
            {
                if self.binding {
                    self.finish_binding(None);
                } else if let Some(h) = &self.controller.hotkey {
                    match h.suspend(true) {
                        Ok(()) => {
                            self.binding = true;
                            self.feedback.clear();
                            ui.ctx().request_repaint();
                        }
                        Err(e) => self.feedback = e.to_string(),
                    }
                }
            }
        });
        if !self.binding
            && settings.shortcut != Shortcut::default()
            && ui
                .add_enabled(available, egui::Button::new("Restaurar padrão"))
                .clicked()
        {
            self.finish_binding(Some(Shortcut::default()));
        }
        let help = if self.binding {
            "Pressione o novo atalho. Esc cancela."
        } else if cfg!(target_os = "macos") && !self.registered() {
            "Libere o RustWhisper em Privacidade e Segurança → Acessibilidade e reabra o app. Você também pode usar a bolinha."
        } else if cfg!(target_os = "macos") {
            "Use Globo/Fn, F1 a F20 ou Ctrl ou Option com letra ou número. Se o Globo abrir emojis, selecione Não fazer nada nos ajustes de Teclado."
        } else if !self.registered() {
            "Atalho indisponível. Escolha outro ou use o botão Ditar."
        } else if settings.shortcut.code() >> 16 == 0xa3 {
            "Ctrl direito também grava ao copiar ou colar com essa tecla."
        } else {
            "Use Ctrl direito, F1 a F24 ou combine Ctrl ou Alt com uma letra ou número."
        };
        hint(ui, help);
        ui.add_space(17.);
        ui.add_enabled_ui(!self.binding && self.live.stage == Stage::Idle, |ui| {
            group(ui, "Como gravar", |ui| {
                if let Some(i) = selector(
                    ui,
                    "hold",
                    &["Alternar", "Segurar"],
                    usize::from(settings.hold),
                ) {
                    self.send(Action::Hold(i == 1));
                }
            });
            hint(
                ui,
                if settings.hold {
                    "Segure para ditar e solte para colar."
                } else {
                    "Pressione uma vez para ditar e outra para colar."
                },
            );
        });
    }

    pub(super) fn help(&mut self, ui: &mut Ui) {
        Frame::new().inner_margin(22).show(ui,|ui|{
            ui.set_width(ui.available_width());
            ui.horizontal(|ui|{
                ui.label(title("Como ditar",18.));
                ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
                    if ui.button("Fechar").clicked(){self.open(Dialog::None);}
                });
            });
            let key=self.live.settings.shortcut;
            for text in [format!("No seu editor, use {key} ou clique na bolinha para começar."),
                "O quadrado para a gravação para você revisar. O X da bolinha descarta o ditado.".into(),
                "Colar insere texto. Enviar também pressiona Enter. Confira o campo ativo antes de enviar.".into(),
                format!("Use Ctrl+{} para pesquisar. Fechar o painel mantém a bolinha. Clique com o botão direito na bolinha para abrir Reuniões. Para encerrar, escolha Sair no menu do RustWhisper.",search_key(key).name())]{
                ui.add_space(9.);
                ui.label(text);
            }
        });
    }
}

pub(super) fn hint(ui: &mut Ui, t: &str) {
    ui.label(RichText::new(t).size(14.).color(muted(ui)));
}

pub(super) fn group(ui: &mut Ui, name: &str, content: impl FnOnce(&mut Ui)) {
    card(ui)
        .corner_radius(9)
        .inner_margin(Margin::symmetric(16, 14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                let width = (ui.available_width() - 240.).max(149.);
                ui.allocate_ui_with_layout(
                    vec2(width, 34.),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.set_min_width(width);
                        ui.label(title(name, 14.));
                    },
                );
                content(ui);
            });
        });
    ui.add_space(6.);
}

pub(super) fn toggle(ui: &mut Ui, id: &str, name: &str, enabled: bool) -> bool {
    let (b, _) = ui.allocate_exact_size(vec2(43., 24.), egui::Sense::hover());
    let action = if enabled { "Desativar" } else { "Ativar" };
    let r = control(ui, b, id, &format!("{action} {name}"));
    let k = motion(ui, r.id, enabled, 0.18);
    ui.painter()
        .rect_filled(b, 12., if enabled { BLUE } else { neutral(ui, 63, 162) });
    ui.painter().circle_filled(
        b.left_center() + vec2(12. + 19. * k, 0.),
        8.,
        Color32::WHITE,
    );
    r.clicked()
}

pub(super) fn selector(ui: &mut Ui, id: &str, options: &[&str], selected: usize) -> Option<usize> {
    let width = if options.len() == 2 {
        99.
    } else {
        (ui.available_width() / options.len() as f32).clamp(70., 98.)
    };
    let (rect, _) = ui.allocate_exact_size(
        vec2(width * options.len() as f32, 38.),
        egui::Sense::hover(),
    );
    let mut picked = None;
    ui.painter().rect_filled(rect, 19., neutral(ui, 38, 232));
    let t = ui.style().animation_time;
    let x = if t > 0. {
        ui.ctx()
            .animate_value_with_time(ui.id().with(id), selected as f32, t)
    } else {
        selected as f32
    };
    ui.painter().rect_filled(
        Rect::from_min_size(rect.min + vec2(width * x, 0.), vec2(width, 38.)).shrink(4.),
        15.,
        ui.visuals().panel_fill,
    );
    for (i, name) in options.iter().enumerate() {
        let b = Rect::from_min_size(rect.min + vec2(width * i as f32, 0.), vec2(width, 38.));
        let r = control(ui, b, (id, i), name);
        if r.clicked() {
            picked = Some(i);
        }
        let fg = if i == selected || r.hovered() {
            ui.visuals().text_color()
        } else {
            muted(ui)
        };
        ui.painter()
            .text(b.center(), Align2::CENTER_CENTER, *name, bold(13.5), fg);
    }
    picked
}

#[test]
fn shortcut_keys_include_function_keys_and_digits_but_not_bare_letters() {
    use egui::{Key, Modifiers};
    assert_eq!(
        candidate(Key::F9, Modifiers::CTRL | Modifiers::ALT).unwrap(),
        Shortcut::new(true, true, false, 0x78).unwrap()
    );
    assert_eq!(
        candidate(Key::Num6, Modifiers::CTRL).unwrap().to_string(),
        "Ctrl+6"
    );
    assert!(candidate(Key::A, Modifiers::NONE).is_err());
    assert!(candidate(Key::F25, Modifiers::NONE).is_err());
}
