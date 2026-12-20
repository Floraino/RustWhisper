use super::*;

fn area() -> Area {
    Area {
        x: 0,
        y: 0,
        width: 1280,
        height: 680,
        scale: 1.,
    }
}

#[test]
fn review_scrolls_in_place_and_clamps() {
    let mut bubble = Bubble::new(false).unwrap();
    let live = Live {
        stage: Stage::Review,
        text: "linha 1\nlinha 2\nlinha 3\nlinha 4\nlinha 5".into(),
        ..Default::default()
    };
    let (top, _) = bubble.frame(Event::Draw, area(), &live);
    let (next, action) = bubble.frame(Event::Scroll(-120), area(), &live);
    assert!(action.is_none());
    assert_eq!(bubble.scroll, 1);
    assert_ne!(top.rgba, next.rgba);
    bubble.frame(Event::Scroll(120), area(), &live);
    assert_eq!(bubble.scroll, 0);
}

#[test]
fn drag_saves_position_and_does_not_start_recording() {
    let mut bubble = Bubble::new(false).unwrap();
    let live = Live::default();
    bubble.frame(Event::Down(1246, 646), area(), &live);
    bubble.frame(Event::Move(45, 35), area(), &live);
    let (_, action) = bubble.frame(Event::Up(34, 34), area(), &live);
    assert!(matches!(action, Some(Action::Position([0., 0.]))));
}

#[test]
fn send_requires_matching_press_release_and_live_destination() {
    let mut bubble = Bubble::new(false).unwrap();
    let mut live = Live {
        stage: Stage::Recording,
        ..Default::default()
    };
    for (down, enabled, send) in [
        (1196, false, false),
        (1119, true, false),
        (1196, true, true),
    ] {
        live.can_insert = enabled;
        bubble.frame(Event::Draw, area(), &live);
        bubble.frame(Event::Down(down, 644), area(), &live);
        let (_, action) = bubble.frame(Event::Up(1196, 644), area(), &live);
        assert_eq!(matches!(action, Some(Action::Finish(Choice::Send))), send);
        if !send {
            assert!(action.is_none());
        }
    }
}

#[test]
fn opens_and_closes_from_the_corner_with_or_without_motion() {
    for motion in [true, false] {
        let mut bubble = Bubble::new(motion).unwrap();
        let start = bubble.born;
        let mut live = Live::default();
        let mut widths = vec![];
        for i in 0..=18 {
            let event = if i == 1 {
                Event::Move(1246, 646)
            } else {
                Event::Draw
            };
            if i == 5 {
                live.stage = Stage::Recording;
                live.text="A reunião começa amanhã às nove horas. Preciso revisar o relatório e enviar uma mensagem para a equipe.".into();
                live.can_insert = true;
                live.levels = std::array::from_fn(|n| ((n * 7 % 13) as f32 / 13.).powi(2));
            }
            if i == 12 {
                live = Live::default();
            }
            let (frame, _) = bubble.at(event, area(), &live, start + Duration::from_millis(i * 40));
            assert_eq!(frame.x + frame.width as i32, 1280);
            assert_eq!(frame.y + frame.height as i32, 680);
            widths.push(frame.width);
            if let Some(dir) = std::env::var_os("RW_ART") {
                let file = std::fs::File::create(
                    std::path::PathBuf::from(dir).join(format!("bubble-{motion}-{i:02}.png")),
                )
                .unwrap();
                let mut encoder = png::Encoder::new(file, frame.width, frame.height);
                encoder.set_color(png::ColorType::Rgba);
                let mut data = frame.rgba;
                for px in data.as_chunks_mut::<4>().0 {
                    let a = u16::from(px[3]);
                    for (c, b) in px.iter_mut().zip([133u16, 145, 165]) {
                        *c = (*c as u16 + b * (255 - a) / 255).min(255) as u8;
                    }
                    px[3] = 255;
                }
                encoder
                    .write_header()
                    .unwrap()
                    .write_image_data(&data)
                    .unwrap();
            }
        }
        assert_eq!(widths[0], 68);
        assert_eq!(widths[11], 440);
        assert_eq!(widths[18], 68);
        assert!(widths[4..=11].is_sorted());
        assert_eq!(widths[5] == 440, !motion);
    }
}
