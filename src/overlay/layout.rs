#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

pub fn layout([w, h]: [i32; 2], pos: [f32; 2], scale: f32, t: f32) -> Rect {
    // voicePillPresentation.js — capsule, footer, then transcript.
    let ms = t * 645.;
    let pill = phase(ms, 0., 90.);
    let width =
        (((64. + 112. * pill + 264. * phase(ms, 105., 160.)) * scale).round() as i32).clamp(1, w);
    let height =
        (((64. + 24. * pill + 102. * phase(ms, 325., 160.)) * scale).round() as i32).clamp(1, h);
    Rect {
        x: ((w - width) as f32 * pos[0]).round() as i32,
        y: ((h - height) as f32 * pos[1]).round() as i32,
        w: width,
        h: height,
    }
}

// Inverte x da curva CSS cubic-bezier(0.2, 0, 0, 1) para obter y.
pub fn phase(ms: f32, start: f32, duration: f32) -> f32 {
    let x = ((ms - start) / duration).clamp(0., 1.);
    if x == 0. || x == 1. {
        return x;
    }
    let (mut lo, mut hi) = (0., 1.);
    for _ in 0..12 {
        let t = (lo + hi) * 0.5;
        if 0.6 * t * (1. - t) * (1. - t) + t * t * t < x {
            lo = t;
        } else {
            hi = t;
        }
    }
    super::ease((lo + hi) * 0.5)
}

pub fn place([w, h]: [i32; 2], r: Rect) -> [f32; 2] {
    [
        (r.x as f32 / (w - r.w).max(1) as f32).clamp(0., 1.),
        (r.y as f32 / (h - r.h).max(1) as f32).clamp(0., 1.),
    ]
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Hit {
    Orb,
    Stop,
    Cancel,
    Copy,
    Paste,
    Send,
    Fold,
}

pub fn hit(w: f32, h: f32, x: f32, y: f32) -> Option<Hit> {
    if w < 80. {
        return ((x - w * 0.5).hypot(y - h * 0.5) <= 20.).then_some(Hit::Orb);
    }
    if (y - (h - 36.)).abs() > 18. {
        return None;
    }
    [
        (42., 0., 17., Hit::Stop),
        (155., 0., 16., Hit::Cancel),
        (w - 240., 0., 18., Hit::Copy),
        (w - 184., 16., 16., Hit::Paste),
        (w - 104., 27., 16., Hit::Send),
        (w - 42., 0., 18., Hit::Fold),
    ]
    .into_iter()
    .find(|(cx, flat, radius, _)| ((x - cx).abs() - flat).max(0.).hypot(y - (h - 36.)) <= *radius)
    .map(|(_, _, _, control)| control)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grows_inwards_in_each_corner_and_respects_taskbar() {
        for pos in [[0., 0.], [0., 1.], [1., 1.], [1., 0.]] {
            let idle = layout([1600, 860], pos, 1.25, 0.);
            let open = layout([1600, 860], pos, 1.25, 1.);
            assert!(open.w > idle.w && open.h > idle.h);
            for area in [idle, open] {
                assert!(
                    area.x >= 0 && area.y >= 0 && area.x + area.w <= 1600 && area.y + area.h <= 860
                );
                assert_eq!(place([1600, 860], area), pos);
            }
        }
    }

    #[test]
    fn drag_clamps_to_visible_edges() {
        let mut r = layout([1240, 800], [0., 1.], 1., 0.);
        r.x = -45;
        r.y = 901;
        assert_eq!(place([1240, 800], r), [0., 1.]);
    }

    #[test]
    fn sending_requires_the_exact_button() {
        assert_eq!(hit(440., 190., 356., 154.), Some(Hit::Send));
        assert_eq!(hit(440., 190., 270., 154.), Some(Hit::Paste));
        assert_eq!(hit(440., 190., 294., 139.), None);
        assert_eq!(hit(440., 190., 356., 122.), None);
        assert_eq!(hit(440., 190., 356., 183.), None);
        assert_eq!(hit(440., 190., 397., 154.), Some(Hit::Fold));
    }
}
