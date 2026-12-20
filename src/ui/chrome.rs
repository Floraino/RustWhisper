use super::*;
use egui::{CursorIcon, ResizeDirection as Dir, ViewportCommand as Command};

impl Panel {
    pub(super) fn header(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        let small = ui.available_width() < 645.;
        let (bar, _) = ui.allocate_exact_size(
            vec2(ui.available_width(), if small { 99. } else { 63. }),
            egui::Sense::hover(),
        );
        let y = bar.top() + if small { 23. } else { 31. };
        let brand = pos2(bar.left() + 34., y);
        let p = ui.painter();
        p.image(
            self.mark.id(),
            Rect::from_center_size(brand, vec2(27., 27.)),
            Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)),
            Color32::WHITE,
        );
        p.text(
            brand + vec2(23., -1.),
            Align2::LEFT_CENTER,
            "RustWhisper",
            bold(19.),
            ui.visuals().text_color(),
        );
        p.hline(
            bar.x_range(),
            bar.bottom() - 1.,
            Stroke::new(1_f32, border(ui)),
        );
        let drag = ui.interact(
            Rect::from_min_max(bar.min + vec2(5., 5.), pos2(bar.right() - 138., y * 2.)),
            ui.id().with("move"),
            egui::Sense::click_and_drag(),
        );
        if drag.double_clicked() {
            ctx.send_viewport_cmd(Command::Maximized(!max));
        } else if drag.drag_started_by(egui::PointerButton::Primary) {
            ctx.send_viewport_cmd(Command::StartDrag);
        }

        let mid = bar.center().x + if small { 0. } else { 12. };
        let mut selected = (0., 0.);
        for (page, name, dx, width) in [
            (Page::Dictation, "Ditado", -112., 74.),
            (Page::History, "Histórico", -16., 89.),
            (Page::Settings, "Preferências", 100., 114.),
        ] {
            let c = pos2(mid + dx, if small { bar.bottom() - 26. } else { y });
            let rect = Rect::from_center_size(c, vec2(width, 36.));
            let r = control(ui, rect, name, name);
            if r.clicked() {
                self.navigate(page);
            }
            let active = self.page == page;
            if active {
                selected = (c.x, width - 18.);
            }
            let fg = if active {
                accent(ui)
            } else if r.hovered() {
                ui.visuals().text_color()
            } else {
                muted(ui)
            };
            ui.painter()
                .text(c, Align2::CENTER_CENTER, name, bold(16.), fg);
        }
        let speed = ui.style().animation_time;
        let slide = |id, v| {
            if speed > 0. {
                ctx.animate_value_with_time(ui.id().with(id), v, speed)
            } else {
                v
            }
        };
        let center = pos2(slide("tab", selected.0), bar.bottom() - 2.);
        ui.painter().rect_filled(
            Rect::from_center_size(center, vec2(slide("tab_width", selected.1), 3.)),
            2.,
            accent(ui),
        );
        let close = if self.controller.desktop.can_hide() {
            "Ocultar na bandeja"
        } else {
            "Fechar"
        };
        for (idx, name) in [
            "Minimizar",
            if max { "Restaurar" } else { "Maximizar" },
            close,
        ]
        .iter()
        .enumerate()
        {
            let c = pos2(bar.right() - 113. + idx as f32 * 42., y);
            let rect = Rect::from_center_size(c, vec2(39., 33.));
            let r = control(ui, rect, idx, name).on_hover_text(*name);
            let amount = if speed > 0. {
                ctx.animate_bool_with_time(r.id, r.hovered(), 0.12)
            } else {
                f32::from(r.hovered())
            };
            let color = if idx == 2 {
                Color32::from_rgb(190, 49, 60)
            } else {
                border(ui)
            };
            ui.painter()
                .rect_filled(rect, 7., color.gamma_multiply(amount));
            let stroke = Stroke::new(
                1.35_f32,
                if idx == 2 && r.hovered() {
                    Color32::WHITE
                } else {
                    muted(ui)
                },
            );
            let diagonal = |h: f32| {
                ui.painter()
                    .line_segment([c + vec2(-5., -h), c + vec2(5., h)], stroke)
            };
            match idx {
                0 => {
                    diagonal(0.);
                }
                1 => {
                    let rect = Rect::from_center_size(c, vec2(11., 11.));
                    if max {
                        ui.painter().rect_stroke(
                            rect.translate(vec2(2., -2.)),
                            2.,
                            stroke,
                            StrokeKind::Inside,
                        );
                        ui.painter().rect_filled(
                            rect.translate(vec2(-1., 1.)),
                            2.,
                            ui.visuals().panel_fill,
                        );
                    }
                    ui.painter()
                        .rect_stroke(rect, 2., stroke, StrokeKind::Inside);
                }
                _ => {
                    diagonal(5.);
                    diagonal(-5.);
                }
            }
            if r.clicked() {
                if self.binding {
                    self.finish_binding(None);
                }
                match idx {
                    0 => ctx.send_viewport_cmd(Command::Minimized(true)),
                    1 => ctx.send_viewport_cmd(Command::Maximized(!max)),
                    _ => self.controller.desktop.close(&ctx),
                }
            }
        }
    }
}

pub(super) fn resize(ui: &mut Ui) {
    let rect = ui.max_rect();
    let Some(pt) = ui.input(|i| i.pointer.hover_pos()) else {
        return;
    };
    if ui.input(|i| i.viewport().maximized == Some(true)) {
        return;
    }
    let side = |a: f32, b: f32| {
        if a < 6. {
            -1
        } else if b < 6. {
            1
        } else {
            0
        }
    };
    let (dir, cursor) = match (
        side(pt.x - rect.left(), rect.right() - pt.x),
        side(pt.y - rect.top(), rect.bottom() - pt.y),
    ) {
        (-1, -1) => (Dir::NorthWest, CursorIcon::ResizeNwSe),
        (-1, 1) => (Dir::SouthWest, CursorIcon::ResizeNeSw),
        (1, -1) => (Dir::NorthEast, CursorIcon::ResizeNeSw),
        (1, 1) => (Dir::SouthEast, CursorIcon::ResizeNwSe),
        (-1, 0) => (Dir::West, CursorIcon::ResizeHorizontal),
        (1, 0) => (Dir::East, CursorIcon::ResizeHorizontal),
        (0, -1) => (Dir::North, CursorIcon::ResizeVertical),
        (0, 1) => (Dir::South, CursorIcon::ResizeVertical),
        _ => return,
    };
    ui.ctx().set_cursor_icon(cursor);
    if ui.input(|i| i.pointer.primary_pressed()) {
        ui.ctx().send_viewport_cmd(Command::BeginResize(dir));
    }
}
