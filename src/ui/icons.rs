use super::*;
use egui::Pos2;

#[derive(Copy, Clone)]
pub(super) enum Icon {
    Home,
    Meeting,
    Chat,
    Stats,
    Book,
    Note,
    Folder,
    Settings,
    Help,
    Search,
    Menu,
    Mic,
    Cloud,
    Stop,
    Key,
    Clock,
    Flame,
    Words,
    Copy,
    Trash,
    Close,
    Check,
    Right,
}

pub(super) fn glyph(ui: &Ui, icon: Icon, c: Pos2, color: Color32) {
    let p = ui.painter();
    let ink = Stroke::new(1.35_f32, color);
    let path = |points: &[(i8, i8)]| {
        let v = points
            .iter()
            .map(|&(x, y)| c + vec2(x as f32, y as f32))
            .collect();
        p.add(egui::Shape::line(v, ink));
    };
    let rect = |x: f32, y: f32, w: f32, h: f32| {
        p.rect_stroke(
            Rect::from_center_size(c + vec2(x, y), vec2(w, h)),
            2.,
            ink,
            StrokeKind::Middle,
        );
    };
    match icon {
        Icon::Meeting => {
            rect(-2., 0., 10., 9.);
            path(&[(3, -1), (7, -4), (7, 4), (3, 1)]);
        }
        Icon::Stop => rect(0., 0., 9., 9.),
        Icon::Cloud => path(&[
            (-4, 5),
            (-6, 4),
            (-7, 2),
            (-7, 0),
            (-6, -2),
            (-4, -3),
            (-3, -5),
            (-1, -6),
            (1, -6),
            (3, -5),
            (4, -3),
            (4, -2),
            (6, -1),
            (7, 1),
            (7, 3),
            (5, 5),
            (-4, 5),
        ]),
        Icon::Chat => path(&[
            (-6, -5),
            (6, -5),
            (7, -4),
            (7, 3),
            (6, 4),
            (-1, 4),
            (-5, 7),
            (-5, 4),
            (-6, 4),
            (-7, 3),
            (-7, -4),
            (-6, -5),
        ]),
        Icon::Home => path(&[
            (-6, 6),
            (-6, -1),
            (0, -6),
            (6, -1),
            (6, 6),
            (2, 6),
            (2, 1),
            (-2, 1),
            (-2, 6),
            (-6, 6),
        ]),
        Icon::Folder => path(&[
            (-7, 5),
            (-7, -5),
            (-2, -5),
            (0, -3),
            (7, -3),
            (7, 5),
            (-7, 5),
        ]),
        Icon::Note => {
            rect(0., 0., 11., 14.);
            path(&[(-3, -3), (3, -3)]);
            path(&[(-3, 0), (3, 0)]);
            path(&[(-3, 3), (1, 3)]);
        }
        Icon::Book => {
            path(&[
                (-7, 6),
                (-7, -5),
                (-4, -6),
                (0, -5),
                (4, -6),
                (7, -5),
                (7, 6),
                (4, 5),
                (0, 6),
                (-4, 5),
                (-7, 6),
            ]);
            path(&[(0, -5), (0, 6)]);
        }
        Icon::Stats => {
            for (x, h) in [(-5., 6.), (0., 13.), (5., 9.)] {
                rect(x, 6. - h / 2., 2.5, h);
            }
        }
        Icon::Search => {
            p.circle_stroke(c - vec2(1., 1.), 4.8, ink);
            path(&[(3, 3), (6, 6)]);
        }
        Icon::Menu => {
            rect(0., 0., 14., 12.);
            path(&[(-2, -6), (-2, 6)]);
        }
        Icon::Clock => {
            p.circle_stroke(c, 6.5, ink);
            path(&[(0, -4), (0, 0), (3, 2)]);
        }
        Icon::Help => {
            p.circle_stroke(c, 6.5, ink);
            path(&[(-2, -2), (-1, -3), (1, -3), (2, -2), (2, -1), (0, 1)]);
            p.circle_filled(c + vec2(0., 3.5), 0.9, color);
        }
        Icon::Settings => {
            p.circle_stroke(c, 2.2, ink);
            p.circle_stroke(c, 5.2, ink);
            for i in 0..8 {
                let v = egui::Vec2::angled(i as f32 * std::f32::consts::FRAC_PI_4);
                p.line_segment([c + v * 5., c + v * 7.2], Stroke::new(2_f32, color));
            }
        }
        Icon::Mic => {
            rect(0., -2., 5., 9.);
            path(&[(-5, -1), (-5, 1), (-3, 4), (0, 5), (3, 4), (5, 1), (5, -1)]);
            path(&[(0, 5), (0, 7)]);
        }
        Icon::Key => {
            rect(0., 0., 15., 10.);
            for x in -2..=2 {
                p.circle_filled(c + vec2(x as f32 * 2.5, -1.5), 0.75, color);
            }
            path(&[(-3, 2), (3, 2)]);
        }
        Icon::Words => {
            p.circle_stroke(c + vec2(2., -2.), 4., ink);
            path(&[(-1, 1), (-6, 6)]);
        }
        Icon::Flame => {
            path(&[
                (0, -7),
                (-5, 0),
                (-5, 3),
                (-3, 6),
                (0, 7),
                (3, 6),
                (5, 3),
                (5, 0),
                (0, -7),
            ]);
            p.circle_stroke(c + vec2(0., 3.), 2., ink);
        }
        Icon::Copy => {
            rect(1.5, 1.5, 9., 10.);
            path(&[(-5, 3), (-6, 3), (-6, -6), (2, -6), (2, -5)]);
        }
        Icon::Trash => {
            path(&[(-6, -4), (6, -4)]);
            path(&[(-2, -4), (-2, -6), (2, -6), (2, -4)]);
            path(&[(-5, -3), (-4, 6), (4, 6), (5, -3)]);
            for x in [-2, 2] {
                path(&[(x, -1), (x, 4)]);
            }
        }
        Icon::Close => {
            path(&[(-5, -5), (5, 5)]);
            path(&[(-5, 5), (5, -5)]);
        }
        Icon::Check => path(&[(-6, 0), (-2, 4), (6, -4)]),
        Icon::Right => path(&[(-2, -5), (3, 0), (-2, 5)]),
    }
}

pub(super) fn icon_button(ui: &mut Ui, rect: Rect, name: &str, icon: Icon) -> bool {
    let r = control(ui, rect, name, name).on_hover_text(name);
    let k = motion(ui, r.id, r.hovered(), 0.15);
    ui.painter()
        .rect_filled(rect, 7., neutral(ui, 255, 0).gamma_multiply(0.075 * k));
    glyph(
        ui,
        icon,
        rect.center(),
        if r.hovered() {
            ui.visuals().text_color()
        } else {
            muted(ui)
        },
    );
    r.clicked()
}
