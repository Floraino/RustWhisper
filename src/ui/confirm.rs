//! Sobreposição que confere a mensagem do Modo Dev antes de enviar.
use super::*;
use rustwhisper::dev::Proposal;
#[cfg(windows)]
use rustwhisper::windows::backdrop;

pub(super) const TITLE: &str = "Conferir mensagem • RustWhisper";
// Um Enter digitado para outra janela não pode virar envio.
const ENTER_DELAY: Duration = Duration::from_millis(500);

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Reply {
    Send,
    Hide,
}

pub(super) struct Overlay {
    #[cfg(windows)]
    pub(super) area: Option<backdrop::Area>,
    texture: Option<egui::TextureHandle>,
    size: egui::Vec2,
    pub(super) focused: Option<Instant>,
    #[cfg(windows)]
    raises: u8,
}

impl Overlay {
    /// Fotografa o fundo antes de a janela existir.
    pub fn open(#[cfg_attr(not(windows), allow(unused_variables))] ctx: &egui::Context) -> Self {
        #[cfg(windows)]
        return Self::on(ctx, backdrop::front_monitor());
        #[cfg(not(windows))]
        Self {
            texture: None,
            size: vec2(1024., 700.),
            focused: None,
        }
    }

    #[cfg(windows)]
    pub(super) fn on(ctx: &egui::Context, area: Option<backdrop::Area>) -> Self {
        let texture = area.and_then(backdrop::capture).map(|(size, pixels)| {
            ctx.load_texture(
                "dev-backdrop",
                egui::ColorImage::from_rgba_premultiplied(size, &pixels),
                egui::TextureOptions::LINEAR,
            )
        });
        let size = area.map_or(vec2(1024., 700.), |a| {
            vec2(a.width as f32, a.height as f32) / ctx.pixels_per_point()
        });
        Self {
            area,
            texture,
            size,
            focused: None,
            raises: 0,
        }
    }

    pub fn show(
        &mut self,
        ctx: &egui::Context,
        form: &mut dev::Form,
        proposal: &Proposal,
        can_insert: bool,
    ) -> Option<Reply> {
        let builder = egui::ViewportBuilder::default()
            .with_title(TITLE)
            .with_decorations(false)
            .with_taskbar(false)
            .with_resizable(false)
            .with_always_on_top()
            .with_inner_size(self.size);
        ctx.show_viewport_immediate(
            egui::ViewportId::from_hash_of("dev-confirm"),
            builder,
            |ctx, _| {
                #[cfg(windows)]
                if let (Some(window), Some(area)) = (backdrop::own_window(TITLE), self.area) {
                    backdrop::cover(window, area);
                    if self.focused.is_none() && self.raises < 3 {
                        self.raises += 1;
                        rustwhisper::windows::raise(window);
                    }
                }
                if self.focused.is_none() && ctx.input(|i| i.viewport().focused == Some(true)) {
                    self.focused = Some(Instant::now());
                }
                let reply = self.contents(ctx, form, proposal, can_insert);
                if reply.is_some() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
                }
                reply
            },
        )
    }

    pub(super) fn contents(
        &self,
        ctx: &egui::Context,
        form: &mut dev::Form,
        proposal: &Proposal,
        can_insert: bool,
    ) -> Option<Reply> {
        let screen = ctx.content_rect();
        egui::CentralPanel::default()
            .frame(Frame::new().fill(ctx.style().visuals.panel_fill))
            .show(ctx, |ui| {
                if let Some(texture) = &self.texture {
                    let uv = Rect::from_min_max(pos2(0., 0.), pos2(1., 1.));
                    ui.painter().image(texture.id(), screen, uv, Color32::WHITE);
                }
                // O véu separa a mensagem de um fundo muito claro ou colorido.
                ui.painter()
                    .rect_filled(screen, 0., Color32::from_black_alpha(110));
            });
        let field = egui::Id::new("dev-message");
        let ready = can_insert && !form.request.trim().is_empty();
        let mut reply = None;
        let limit = card_size(screen.size());
        egui::Area::new("dev-card".into())
            .anchor(Align2::CENTER_CENTER, vec2(0., 0.))
            .order(egui::Order::Foreground)
            // O cartão não pode ser uma parada invisível do Tab.
            .sense(egui::Sense::hover())
            .show(ctx, |ui| {
                card(ui)
                    .fill(surface(ui))
                    .inner_margin(MARGIN)
                    .show(ui, |ui| {
                        ui.set_width(limit.x - 2. * f32::from(MARGIN));
                        // Sem isto a altura cresce aos poucos e o cartão abre fora do centro.
                        ui.set_max_height(limit.y);
                        ui.label(title("Conferir antes de enviar", 20.));
                        if !proposal.notice.is_empty() {
                            ui.label(RichText::new(proposal.notice).color(accent(ui)));
                        }
                        ui.add_space(8.);
                        egui::ScrollArea::vertical()
                            .max_height((limit.y - 190.).max(80.))
                            .show(ui, |ui| message(ui, field, form, proposal));
                        ui.add_space(12.);
                        if !can_insert {
                            preferences::hint(
                                ui,
                                "O destino não está mais disponível. Selecione o texto e use Ctrl+C.",
                            );
                        }
                        ui.add_enabled_ui(ready, |ui| {
                            let size = vec2(ui.available_width(), 44.);
                            let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                            if primary(ui, rect, "Enviar") {
                                reply = Some(Reply::Send);
                            }
                            let id = ui.id().with("Enviar");
                            ring(ui, rect, ui.memory(|m| m.has_focus(id)));
                        });
                        ui.add_space(4.);
                        preferences::hint(
                            ui,
                            "Enter envia · Tab muda de item · Esc esconde sem perder o texto",
                        );
                    });
            });
        // Sem item em foco, a pessoa não saberia para onde vai o que digita.
        // O Tab passa sozinho do último item para a mensagem no quadro seguinte.
        if ctx.memory(|m| m.focused().is_none()) && !ctx.input(|i| i.key_pressed(egui::Key::Tab)) {
            ctx.memory_mut(|m| m.request_focus(field));
        }
        let settled = self.focused.is_some_and(|at| at.elapsed() >= ENTER_DELAY);
        if reply.is_none() && ready && settled && enter(ctx, field) {
            reply = Some(Reply::Send);
        }
        if reply.is_none()
            && ctx.input(|i| i.key_pressed(egui::Key::Escape) || i.viewport().close_requested())
        {
            reply = Some(Reply::Hide);
        }
        reply
    }
}

const MARGIN: i8 = 24;

/// O painel oculto não recebe pedidos de desenho do Windows, e esta janela depende dele até para
/// ler o teclado. Avisa o painel enquanto a sobreposição existir.
pub(super) fn keep_drawing(wake: impl Fn() + Send + 'static) -> std::sync::Arc<()> {
    let alive = std::sync::Arc::new(());
    let open = std::sync::Arc::downgrade(&alive);
    std::thread::spawn(move || {
        while open.strong_count() > 0 {
            wake();
            std::thread::sleep(Duration::from_millis(33));
        }
    });
    alive
}

/// Metade do monitor, dentro de uma largura boa de ler, sem encostar nas bordas.
pub(super) fn card_size(screen: egui::Vec2) -> egui::Vec2 {
    vec2(
        (screen.x * 0.5).clamp(520., 860.).min(screen.x - 32.),
        (screen.y * 0.8).min(screen.y - 32.),
    )
}

/// Com um botão ou uma caixa em foco, o Enter pertence a esse item.
fn enter(ctx: &egui::Context, field: egui::Id) -> bool {
    ctx.memory(|m| m.has_focus(field))
        && ctx.input(|i| {
            i.events.iter().any(|e| {
                matches!(e, egui::Event::Key { key: egui::Key::Enter, pressed: true, repeat: false, modifiers, .. } if modifiers.is_none())
            })
        })
}

fn ring(ui: &Ui, rect: Rect, focused: bool) {
    if focused {
        ui.painter().rect_stroke(
            rect.expand(2.),
            9.,
            Stroke::new(2_f32, accent(ui)),
            StrokeKind::Outside,
        );
    }
}

fn message(ui: &mut Ui, field: egui::Id, form: &mut dev::Form, proposal: &Proposal) {
    // Espaço para o contorno de foco não ser cortado pela rolagem.
    Frame::new().inner_margin(4).show(ui, |ui| {
        let label = ui.label(title("Mensagem", 14.));
        let edit = ui
            .add(
                egui::TextEdit::multiline(&mut form.request)
                    .id(field)
                    .desired_rows(3)
                    // A mensagem sai em uma linha, então o Enter não quebra o texto.
                    .return_key(None)
                    .font(FontId::proportional(18.))
                    .margin(Margin::symmetric(14, 10))
                    .desired_width(f32::INFINITY),
            )
            .labelled_by(label.id);
        ring(ui, edit.rect, edit.has_focus());
        if !form.picks.is_empty() {
            ui.add_space(10.);
            ui.label(title("Sugestões que vão junto", 14.));
            for (text, on) in &mut form.picks {
                ui.horizontal_wrapped(|ui| {
                    let r = ui.checkbox(on, text.as_str());
                    ring(ui, r.rect, r.has_focus());
                });
            }
        }
        ui.add_space(8.);
        let speech = egui::CollapsingHeader::new("O que você falou")
            .id_salt("dev-speech")
            .show(ui, |ui| ui.label(&proposal.speech));
        ring(
            ui,
            speech.header_response.rect,
            speech.header_response.has_focus(),
        );
    });
}

#[cfg(test)]
mod tests;
