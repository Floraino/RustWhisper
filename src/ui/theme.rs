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

pub(super) fn primary(ui: &mut Ui, rect: Rect, text: &str) -> bool {
    let r = control(ui, rect, text, text);
    let k = motion(ui, r.id, r.hovered(), 0.15);
    let b = if r.is_pointer_button_down_on() {
        rect.shrink(1.)
    } else {
        rect
    };
    let p = ui.painter();
    let extra = (k * 14.) as u8;
    p.rect_filled(b, 20., Color32::from_rgb(52 + extra, 102 + extra, 226));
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
            Color32::from_rgba_unmultiplied(85 + extra, 136 + extra, 240, 45),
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
