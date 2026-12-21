use super::*;

pub(super) fn empty(ui: &mut Ui, snippets: bool) -> bool {
    let mut clicked = false;
    let width = ui.available_width();
    let wide = width >= 765.;
    let mut panel = card(ui)
        .fill(surface(ui))
        .inner_margin(24)
        .corner_radius(24)
        .begin(ui);
    let body = &mut panel.content_ui;
    body.set_min_width(width - 50.);
    body.set_min_height(if wide { 206. } else { 160. });
    body.vertical(|ui|{
        ui.set_max_width(if wide { (width-365.).min(530.) } else {width-50.});
        let (heading,detail,button)=if snippets {
            ("Crie seu primeiro snippet","Diga uma frase curta para inserir um texto inteiro, como uma assinatura ou uma resposta frequente.","+   Criar snippet")
        }else{
            ("Adicione palavras ao seu dicionário","Ensine ao RustWhisper a grafia de nomes, ferramentas e siglas que você usa nos ditados.","+   Adicionar primeira palavra")
        };
        ui.label(title(heading,20.));
        ui.add_space(5.);
        ui.label(RichText::new(detail).size(16.).color(neutral(ui,189,76)));
        ui.add_space(19.);
        let (b,_)=ui.allocate_exact_size(vec2(if snippets{165.}else{250.},40.),egui::Sense::hover());
        clicked=primary(ui,b,button);
    });
    let rect = panel.end(ui).rect;
    if wide {
        illustration(ui, rect, snippets);
    }
    clicked
}

fn illustration(ui: &Ui, rect: Rect, snippets: bool) {
    let p = ui.painter().with_clip_rect(rect.shrink(4.));
    let c = rect.right_center() - vec2(120., 0.);
    for (radius, count) in [(152., 32), (92., 19)] {
        let step = std::f32::consts::TAU / count as f32;
        for i in 0..count {
            let dot = |t: f32| c + egui::Vec2::angled((i as f32 + t) * step) * radius;
            p.line_segment(
                [dot(0.), dot(0.46)],
                Stroke::new(1.8_f32, BLUE.gamma_multiply(0.32)),
            );
        }
    }
    p.circle_filled(c, 36., BLUE.gamma_multiply(0.19));
    let pen = Stroke::new(2_f32, BLUE);
    p.rect_stroke(
        Rect::from_center_size(c, vec2(19., 23.)),
        2.,
        pen,
        StrokeKind::Middle,
    );
    if snippets {
        p.vline(c.x + 3., (c.y - 11.)..=(c.y + 11.), pen);
    } else {
        for y in [-6., 0., 6.] {
            p.line_segment([c + vec2(-13., y), c + vec2(-7., y)], pen);
        }
        p.rect_stroke(
            Rect::from_center_size(c + vec2(6., 0.), vec2(7., 8.)),
            2.,
            pen,
            StrokeKind::Middle,
        );
    }
    let samples = if snippets {
        [("“assinatura”", "Até logo!"), ("“dia de hoje”", "{{data}}")]
    } else {
        [("rust whisper", "RustWhisper"), ("horizonte", "Horizonte")]
    };
    for (i, (a, b)) in samples.into_iter().enumerate() {
        let center = if i == 0 {
            c + vec2(-94., -79.)
        } else {
            c + vec2(22., 79.)
        };
        let first = p.layout_no_wrap(a.into(), FontId::proportional(14.), muted(ui));
        let last = p.layout_no_wrap(
            b.into(),
            bold(14.),
            tone(ui, Color32::from_rgb(103, 151, 255), accent(ui)),
        );
        let tag = Rect::from_center_size(center, vec2(first.size().x + last.size().x + 40., 42.));
        p.rect(
            tag,
            21.,
            surface(ui),
            Stroke::new(1_f32, border(ui)),
            StrokeKind::Inside,
        );
        let start = tag.left_center() + vec2(16., 0.);
        if !snippets {
            p.line_segment(
                [start, start + vec2(first.size().x, 0.)],
                Stroke::new(1_f32, muted(ui)),
            );
        }
        p.galley(start - vec2(0., first.size().y / 2.), first, muted(ui));
        p.galley(
            tag.right_center() - vec2(16. + last.size().x, last.size().y / 2.),
            last,
            BLUE,
        );
    }
}
