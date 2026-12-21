use super::*;

#[test]
fn physical_work_area_excludes_taskbar_and_preserves_origin() {
    let work = RECT {
        left: 64,
        top: 12,
        right: 1920,
        bottom: 1040,
    };
    let area = Area::new(work, 144);
    assert_eq!(
        (area.x, area.y, area.width, area.height),
        (64, 12, 1856, 1028)
    );
    assert_eq!(area.scale, 1.5);
}

#[test]
fn release_outside_ends_drag_only_once() {
    let mut pointer = Pointer::default();
    assert_eq!(pointer.event(WM_LBUTTONUP, 4, 8), None);
    assert_eq!(pointer.event(WM_LBUTTONDOWN, 4, 8), Some(Event::Down(4, 8)));
    assert_eq!(pointer.event(WM_MOUSELEAVE, 0, 0), None);
    assert_eq!(
        pointer.event(WM_MOUSEMOVE, -40, 1050),
        Some(Event::Move(-40, 1050))
    );
    assert_eq!(pointer.event(WM_MOUSEMOVE, -40, 1050), None);
    assert_eq!(
        pointer.event(WM_LBUTTONUP, -40, 1050),
        Some(Event::Up(-40, 1050))
    );
    assert_eq!(pointer.event(WM_LBUTTONUP, 4, 8), None);
    assert_eq!(pointer.event(WM_MOUSELEAVE, 0, 0), Some(Event::Leave));
    assert_eq!(pointer.event(WM_RBUTTONUP, 1, 1), Some(Event::Meeting));
}

#[test]
fn preserve_alpha_and_reject_invalid_buffers() {
    let mut rgba = [1, 17, 24, 40, 0, 0, 0, 0];
    pixels::to_bgra(&mut rgba, 2, 1).unwrap();
    assert_eq!(rgba, [24, 17, 1, 40, 0, 0, 0, 0]);
    for (width, height) in [(0, 0), (1, 1), (3, 1), (u32::MAX, u32::MAX)] {
        assert!(pixels::to_bgra(&mut rgba, width, height).is_err());
    }
}

#[test]
fn window_can_be_shared_with_the_panel() {
    fn check<T: Send + Sync>() {}
    check::<Window>();
}
