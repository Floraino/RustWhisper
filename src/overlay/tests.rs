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
    capture(top, "review-lines7.png");
    bubble.frame(Event::Scroll(120), area(), &live);
    assert_eq!(bubble.scroll, 0);
}

#[test]
fn drag_saves_position_and_does_not_start_recording() {
    let mut bubble = Bubble::new(false).unwrap();
    let live = Live::default();
    bubble.frame(Event::Down(1248, 648), area(), &live);
    bubble.frame(Event::Move(45, 35), area(), &live);
    let (_, action) = bubble.frame(Event::Up(32, 32), area(), &live);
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
        for i in 0..=32 {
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
            if i == 24 {
                live = Live::default();
            }
            let (frame, _) = bubble.at(event, area(), &live, start + Duration::from_millis(i * 40));
            assert_eq!(frame.x + frame.width as i32, 1280);
            assert_eq!(frame.y + frame.height as i32, 680);
            if i >= 24 && frame.width > 64 {
                assert_eq!(bubble.previous.stage, Stage::Recording);
            }
            widths.push(frame.width);
            capture(frame, &format!("bubble-{motion}-{i:02}.png"));
        }
        assert_eq!(widths[0], 64);
        assert_eq!(widths[22], 440);
        assert_eq!(widths[32], 64);
        assert!(widths[4..=22].is_sorted());
        assert_eq!(widths[5] == 440, !motion);
        if motion {
            assert!(widths[7] < 190);
            assert_eq!(widths[12], 440);
        }
    }
}

#[test]
fn notices_expire_by_length_without_replaying_and_never_send() {
    for (length, alert, millis) in [
        (20, false, 3000),
        (90, true, 3000),
        (91, true, 4000),
        (180, true, 4000),
        (181, true, 5000),
    ] {
        let mut bubble = Bubble::new(false).unwrap();
        let now = bubble.born;
        let live = Live {
            notice: "x".repeat(length),
            alert,
            ..Default::default()
        };
        for (ms, visible) in [
            (0, true),
            (millis - 1, true),
            (millis, false),
            (6000, false),
        ] {
            let (frame, action) =
                bubble.at(Event::Draw, area(), &live, now + Duration::from_millis(ms));
            assert_eq!(frame.width > 80, visible);
            assert!(action.is_none());
        }
    }
}

#[test]
fn different_error_restarts_the_timer() {
    let mut bubble = Bubble::new(false).unwrap();
    let now = bubble.born;
    let mut live = Live {
        notice: "Falha local".into(),
        alert: true,
        ..Default::default()
    };
    bubble.at(Event::Draw, area(), &live, now);
    live.notice = "Outra falha".into();
    bubble.at(Event::Draw, area(), &live, now + Duration::from_secs(2));
    let (frame, _) = bubble.at(Event::Draw, area(), &live, now + Duration::from_secs(4));
    assert!(frame.width > 80);
}

#[test]
fn dismissing_a_notice_does_not_control_dictation() {
    for x in [0., 0.25, 0.75, 1.] {
        let mut bubble = Bubble::new(false).unwrap();
        let mut live = Live {
            notice: "Um aviso local.".into(),
            ..Default::default()
        };
        live.settings.pos = [x, 1.];
        let (frame, _) = bubble.frame(Event::Draw, area(), &live);
        let close = frame.x + if x < 0.5 { 72 } else { 16 };
        let y = frame.y + 16;
        bubble.frame(Event::Down(close, y), area(), &live);
        let (_, action) = bubble.frame(Event::Up(close, y), area(), &live);
        assert!(action.is_none());
        let (idle, _) = bubble.frame(Event::Draw, area(), &live);
        assert_eq!(idle.width, 64);
        assert_eq!(idle.x + 32, frame.x + if x < 0.5 { 32 } else { 408 });
    }
}

#[test]
fn note_action_clicks_always_save_without_sending_enter() {
    for offset in [240, 291, 295, 350] {
        let mut bubble = Bubble::new(false).unwrap();
        let live = Live {
            stage: Stage::Recording,
            note: Some(7),
            ..Default::default()
        };
        let (frame, _) = bubble.frame(Event::Draw, area(), &live);
        let x = frame.x + offset;
        let y = frame.y + 154;
        bubble.frame(Event::Down(x, y), area(), &live);
        let (_, action) = bubble.frame(Event::Up(x, y), area(), &live);
        assert!(
            matches!(action, Some(Action::Finish(Choice::Save))),
            "posição {offset}"
        );
    }
}

#[test]
fn cannot_send_before_the_button_is_ready() {
    let mut bubble = Bubble::new(true).unwrap();
    let start = bubble.born;
    let live = Live {
        stage: Stage::Recording,
        can_insert: true,
        ..Default::default()
    };
    for i in 0..15 {
        bubble.at(
            Event::Draw,
            area(),
            &live,
            start + Duration::from_millis(i * 40),
        );
    }
    bubble.at(
        Event::Down(1196, 644),
        area(),
        &live,
        start + Duration::from_millis(570),
    );
    for i in 15..=17 {
        bubble.at(
            Event::Draw,
            area(),
            &live,
            start + Duration::from_millis(i * 40),
        );
    }
    let (_, action) = bubble.at(
        Event::Up(1196, 644),
        area(),
        &live,
        start + Duration::from_millis(690),
    );
    assert!(action.is_none());
}

#[test]
fn toast_animation_is_anchored_and_expires_in_both_modes() {
    for motion in [true, false] {
        let mut bubble = Bubble::new(motion).unwrap();
        let live = Live {
            notice: "Ditado salvo no histórico.".into(),
            ..Default::default()
        };
        for ms in [0, 80, 200, 1500, 2800, 2920, 3000] {
            let (frame, _) = bubble.at(
                Event::Draw,
                area(),
                &live,
                bubble.born + Duration::from_millis(ms),
            );
            assert_eq!(frame.x + frame.width as i32, 1280);
            assert_eq!(frame.y + frame.height as i32, 680);
            assert_eq!(frame.width > 64, ms < 3000);
            capture(frame, &format!("notice-{motion}-{ms}.png"));
        }
    }
}

#[test]
fn a_real_confirmation_waits_for_the_panel_to_fold() {
    let mut bubble = Bubble::new(true).unwrap();
    let mut live = Live {
        stage: Stage::Recording,
        ..Default::default()
    };
    let start = bubble.born;
    for i in 0..=30 {
        if i == 20 {
            live = Live {
                notice: "Ditado cancelado.".into(),
                ..Default::default()
            };
        }
        let (frame, _) = bubble.at(
            Event::Draw,
            area(),
            &live,
            start + Duration::from_millis(i * 40),
        );
        if i == 20 {
            assert!(bubble.expanded > 0.);
        }
        if i == 30 {
            assert_eq!(frame.width, 440);
            assert_eq!(bubble.expanded, 0.);
        }
        capture(frame, &format!("finish-{i:02}.png"));
    }
}

fn capture(frame: Frame, name: &str) {
    if let Some(dir) = std::env::var_os("RW_ART") {
        let file = std::fs::File::create(std::path::PathBuf::from(dir).join(name)).unwrap();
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

#[test]
fn notices_keep_their_corner_and_respect_reduced_motion() {
    for dark in [true, false] {
        let mut bubble = Bubble::new(false).unwrap();
        let now = bubble.born;
        let mut live = Live {
            notice: if dark {
                "Não consegui iniciar o microfone. Verifique o dispositivo de entrada.".into()
            } else {
                "Ditado salvo no histórico.".into()
            },
            alert: dark,
            ..Default::default()
        };
        live.settings.dark = dark;
        live.settings.pos = if dark { [1., 1.] } else { [0., 0.] };
        let (frame, _) = bubble.at(Event::Draw, area(), &live, now);
        let (next, _) = bubble.at(Event::Draw, area(), &live, now + Duration::from_secs(2));
        assert_eq!(frame.rgba, next.rgba);
        if dark {
            assert_eq!(frame.y + frame.height as i32, 680);
        } else {
            assert_eq!((frame.x, frame.y), (0, 0));
        }
        capture(frame, &format!("toast-{dark}.png"));
    }
}
