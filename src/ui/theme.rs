use super::*;

pub(super) const BLUE: Color32 = Color32::from_rgb(69, 119, 233);
pub(super) const BLACK: Color32 = Color32::from_gray(15);
pub(super) const SIDE: Color32 = Color32::from_gray(26);

pub(super) fn tone(ui: &Ui, dark: Color32, light: Color32) -> Color32 {
    if ui.visuals().dark_mode { dark } else { light }
}
pub(super) fn neutral(ui: &Ui, dark: u8, light: u8) -> Color32 {
    tone(ui, Color32::from_gray(dark), Color32::from_gray(light))
}
pub(super) fn muted(ui: &Ui) -> Color32 {
    neutral(ui, 163, 91)
}
pub(super) fn border(ui: &Ui) -> Color32 {
    neutral(ui, 48, 219)
}
pub(super) fn surface(ui: &Ui) -> Color32 {
    neutral(ui, 26, 245)
}
pub(super) fn accent(ui: &Ui) -> Color32 {
    tone(
        ui,
        Color32::from_rgb(156, 190, 255),
        Color32::from_rgb(46, 88, 177),
    )
}
pub(super) fn selected(ui: &Ui) -> Color32 {
    tone(
        ui,
        Color32::from_rgb(30, 35, 46),
        Color32::from_rgb(229, 237, 255),
    )
}
pub(super) fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("Medium".into()))
}
pub(super) fn title(t: impl Into<String>, size: f32) -> RichText {
    RichText::new(t).font(if size >= 18. {
        FontId::new(size, FontFamily::Name("Bold".into()))
    } else {
        bold(size)
    })
}
pub(super) fn fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    for (name, data) in [
        (
            "Noto",
            include_bytes!("../../assets/NotoSans-Regular.ttf").as_slice(),
        ),
        (
            "Medium",
            include_bytes!("../../assets/NotoSans-Medium.ttf").as_slice(),
        ),
        (
            "Bold",
            include_bytes!("../../assets/NotoSans-Bold.ttf").as_slice(),
        ),
    ] {
        let source = egui::FontData::from_static(data);
        fonts.font_data.insert(name.into(), source.into());
        let mut family = fonts.families[&FontFamily::Proportional].clone();
        family.insert(0, name.into());
        fonts.families.insert(
            if name == "Noto" {
                FontFamily::Proportional
            } else {
                FontFamily::Name(name.into())
            },
            family,
        );
    }
    ctx.set_fonts(fonts);
}

pub(super) fn apply(ctx: &egui::Context, dark: bool, motion: bool) {
    ctx.set_theme(if dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    });
    let mut v = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    let gray = |d, l| Color32::from_gray(if dark { d } else { l });
    v.panel_fill = if dark { BLACK } else { Color32::WHITE };
    v.window_fill = v.panel_fill;
    v.override_text_color = Some(gray(255, 20));
    v.faint_bg_color = gray(26, 245);
    v.extreme_bg_color = gray(21, 255);
    v.widgets.inactive.weak_bg_fill = gray(32, 239);
    v.widgets.hovered.weak_bg_fill = gray(47, 225);
    v.widgets.active.weak_bg_fill = gray(52, 217);
    v.widgets.inactive.bg_stroke = Stroke::new(1_f32, gray(48, 218));
    v.widgets.hovered.bg_stroke = Stroke::new(1_f32, gray(70, 185));
    v.widgets.active.bg_stroke = Stroke::new(1_f32, BLUE);
    v.selection.bg_fill = Color32::from_rgb(46, 88, 177);
    v.selection.stroke = Stroke::new(1_f32, Color32::WHITE);
    for widget in [
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
    ] {
        widget.corner_radius = 7.into();
    }
    ctx.set_visuals(v);
    ctx.style_mut(|s| {
        s.animation_time = if motion { 0.15 } else { 0. };
        s.spacing.item_spacing = vec2(8., 5.);
        s.spacing.button_padding = vec2(13., 6.);
        s.text_styles
            .insert(egui::TextStyle::Body, FontId::proportional(14.));
        s.text_styles.insert(egui::TextStyle::Button, bold(14.));
    });
}

pub(super) fn motion(ui: &Ui, id: egui::Id, on: bool, seconds: f32) -> f32 {
    if ui.style().animation_time > 0. {
        ui.ctx().animate_bool_with_time(id, on, seconds)
    } else {
        f32::from(on)
    }
}

pub(super) fn control(
    ui: &mut Ui,
    rect: Rect,
    id: impl std::hash::Hash,
    name: &str,
) -> egui::Response {
    let r = ui
        .interact(rect, ui.id().with(id), egui::Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, r.enabled(), name));
    if r.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(1.),
            7.,
            Stroke::new(1.5_f32, BLUE),
            StrokeKind::Outside,
        );
    }
    r
}

pub(super) fn card(ui: &Ui) -> Frame {
    Frame::new()
        .stroke(Stroke::new(1_f32, neutral(ui, 38, 227)))
        .corner_radius(14)
}

pub(super) fn line(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.), egui::Sense::hover());
    ui.painter().hline(
        rect.x_range(),
        rect.center().y,
        Stroke::new(1_f32, neutral(ui, 38, 227)),
    );
}

/// Caixa de marcar única do aplicativo: a linha toda é clicável e o texto quebra sozinho.
pub(super) struct Check<'a> {
    on: &'a mut bool,
    text: egui::WidgetText,
}

impl<'a> Check<'a> {
    pub fn new(on: &'a mut bool, text: impl Into<egui::WidgetText>) -> Self {
        Self {
            on,
            text: text.into(),
        }
    }
}

impl egui::Widget for Check<'_> {
    fn ui(self, ui: &mut Ui) -> egui::Response {
        const BOX: f32 = 20.;
        const GAP: f32 = 10.;
        let name = self.text.text().to_owned();
        let width = (ui.available_width() - BOX - GAP).max(60.);
        let wrap = Some(egui::TextWrapMode::Wrap);
        let text = self
            .text
            .into_galley(ui, wrap, width, egui::TextStyle::Body);
        let row = text.rows.first().map_or(BOX, |r| r.height());
        let size = vec2(BOX + GAP + text.size().x, text.size().y.max(BOX) + 10.);
        let (rect, mut r) = ui.allocate_exact_size(size, egui::Sense::click());
        if r.clicked() {
            *self.on = !*self.on;
            r.mark_changed();
        }
        let on = *self.on;
        r.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::Checkbox, ui.is_enabled(), on, &name)
        });
        // Com várias linhas de texto, a caixa acompanha a primeira.
        let middle = rect.top() + 5. + row.max(BOX) / 2.;
        let mark = Rect::from_center_size(pos2(rect.left() + BOX / 2., middle), vec2(BOX, BOX));
        let edge = if r.hovered() || r.has_focus() {
            accent(ui)
        } else {
            neutral(ui, 130, 120)
        };
        let p = ui.painter();
        if on {
            p.rect_filled(mark, 6., BLUE);
            let at = |x, y| mark.min + vec2(x, y);
            let tick = vec![at(5.5, 10.3), at(8.8, 13.6), at(14.5, 6.9)];
            p.add(egui::Shape::line(tick, Stroke::new(2_f32, Color32::WHITE)));
        } else {
            p.rect_filled(mark, 6., ui.visuals().extreme_bg_color);
            p.rect_stroke(mark, 6., Stroke::new(1.5_f32, edge), StrokeKind::Inside);
        }
        if r.has_focus() {
            let ring = Stroke::new(2_f32, accent(ui));
            p.rect_stroke(mark.expand(2.), 8., ring, StrokeKind::Outside);
        }
        let top = middle - row / 2.;
        p.galley(
            pos2(mark.right() + GAP, top),
            text,
            ui.visuals().text_color(),
        );
        r.on_hover_cursor(egui::CursorIcon::PointingHand)
    }
}

pub(super) fn check(
    ui: &mut Ui,
    on: &mut bool,
    text: impl Into<egui::WidgetText>,
) -> egui::Response {
    ui.add(Check::new(on, text))
}

pub(super) fn primary(ui: &mut Ui, rect: Rect, text: &str) -> bool {
    let r = control(ui, rect, text, text);
    let k = motion(ui, r.id, r.hovered(), 0.15);
    let b = if r.is_pointer_button_down_on() {
        rect.shrink(1.)
    } else {
        rect
    };
    let p = ui.painter();
    let extra = (k * 6.) as u8;
    p.rect_filled(b, 20., Color32::from_rgb(52 - extra, 100 - extra, 214));
    for i in 0..10 {
        let step = i as f32 / 10.;
        let shape = Rect::from_min_max(
            b.min,
            pos2(b.right(), b.bottom() - step * b.height() * 0.56),
        );
        let stroke = p.with_clip_rect(shape);
        stroke.rect_filled(
            b,
            20.,
            Color32::from_rgba_unmultiplied(61 - extra, 111 - extra, 224, 45),
        );
    }
    p.rect_stroke(
        b,
        20.,
        Stroke::new(1_f32, Color32::from_white_alpha(75)),
        StrokeKind::Inside,
    );
    p.text(
        b.center(),
        Align2::CENTER_CENTER,
        text,
        bold(14.),
        Color32::WHITE,
    );
    r.clicked()
}
