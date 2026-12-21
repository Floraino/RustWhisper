use super::*;
use rustwhisper::calendar::{Event, Feed};
use zeroize::Zeroizing;

pub const FEEDS: [Feed; 2] = [Feed::Google, Feed::Outlook];

#[derive(Default)]
pub struct Agenda {
    pub connected: [bool; 2],
    pub errors: [String; 2],
    pub events: Vec<Event>,
}

impl Agenda {
    pub fn imminent(&self, now: i64) -> Option<&Event> {
        self.events
            .iter()
            .filter(|e| e.start <= now + 60 && now < e.end)
            .min_by_key(|e| now.abs_diff(e.start))
    }
    fn remind(&self, now: i64, allowed: bool, seen: &mut Option<i64>) -> bool {
        if !allowed {
            return false;
        }
        let Some(event) = self.imminent(now).filter(|e| now < e.start + 60) else {
            return false;
        };
        if *seen == Some(event.start) {
            return false;
        }
        *seen = Some(event.start);
        true
    }
}

pub enum Edit {
    Connect(Feed, Zeroizing<String>),
    Disconnect(Feed),
    Refresh,
}

pub fn worker(actions: Sender<Action>) -> Sender<Edit> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut edit = Edit::Refresh;
        let mut calendars: [Vec<Event>; 2] = Default::default();
        let mut connected = [false; 2];
        let mut errors: [String; 2] = Default::default();
        loop {
            for (i, feed) in FEEDS.into_iter().enumerate() {
                let result = match &edit {
                    Edit::Connect(f, link) if *f == feed => feed.connect(link.trim()),
                    Edit::Disconnect(f) if *f == feed => feed.disconnect().map(|_| vec![]),
                    Edit::Refresh => feed
                        .connected()
                        .and_then(|yes| if yes { feed.refresh() } else { Ok(vec![]) }),
                    _ => continue,
                };
                connected[i] = feed.connected().unwrap_or(true);
                match result {
                    Ok(events) => {
                        calendars[i] = events;
                        errors[i].clear();
                    }
                    Err(error) => {
                        calendars[i].clear();
                        errors[i] = error.to_string();
                    }
                }
            }
            drop(edit);
            let mut events: Vec<_> = calendars.iter().flatten().cloned().collect();
            events.sort_by_key(|e| e.start);
            let agenda = Agenda {
                connected,
                errors: errors.clone(),
                events,
            };
            if actions.send(Action::Agenda(Arc::new(agenda))).is_err() {
                break;
            }
            edit = match rx.recv_timeout(Duration::from_secs(900)) {
                Ok(edit) => edit,
                Err(RecvTimeoutError::Timeout) => Edit::Refresh,
                _ => break,
            };
        }
    });
    tx
}

pub fn watch(state: std::sync::Weak<Mutex<Live>>, actions: Sender<Action>) {
    use rustwhisper::detection::{Detector, external_mic};
    std::thread::spawn(move || {
        let mut detector = Detector::default();
        let mut dismissed = None;
        let mut last_event = None;
        loop {
            std::thread::sleep(Duration::from_secs(1));
            let Some(shared) = state.upgrade() else { break };
            let (enabled, blocked, active, skip, agenda) = {
                let live = shared.lock().unwrap();
                let v = &live.meeting;
                (
                    live.settings.detect,
                    !v.can_start(live.stage),
                    v.id.is_some() && !v.paused && !v.finishing && v.enabled[1] && !v.muted[1],
                    v.dismissed,
                    live.agenda.clone(),
                )
            };
            if let Some(skip) = skip
                && dismissed != Some(skip)
            {
                detector.dismiss(skip);
                dismissed = Some(skip);
            }
            let external = if enabled && (!blocked || active) {
                external_mic()
            } else {
                None
            };
            let detected = detector.observe(Instant::now(), external, blocked || !enabled);
            let time = jiff::Timestamp::now().as_second();
            let available = !blocked
                && enabled
                && dismissed.is_none_or(|t| t.elapsed() >= Duration::from_secs(300));
            let reminder = agenda.remind(time, available, &mut last_event);
            let command = if active {
                Command::Monitor(external)
            } else if detected || reminder {
                Command::Detect(reminder)
            } else {
                continue;
            };
            if actions.send(Action::Meeting(command)).is_err() {
                break;
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overlapping_events_and_blocked_notifications() {
        let a = Agenda {
            events: vec![
                Event {
                    title: "A".into(),
                    start: 10,
                    end: 400,
                },
                Event {
                    title: "B".into(),
                    start: 200,
                    end: 260,
                },
            ],
            ..Default::default()
        };
        let mut seen = None;
        assert_eq!(a.imminent(150).unwrap().title, "B");
        assert!(!a.remind(150, false, &mut seen));
        assert!(a.remind(151, true, &mut seen));
        assert!(!a.remind(152, true, &mut seen));
    }

    #[test]
    fn reminders_have_a_one_minute_lead_and_never_use_past_events() {
        let a = Agenda {
            events: vec![Event {
                title: "Oficina".into(),
                start: 100,
                end: 200,
            }],
            ..Default::default()
        };
        assert!(a.imminent(39).is_none());
        assert_eq!(a.imminent(40).unwrap().title, "Oficina");
        assert!(a.imminent(199).is_some());
        assert!(a.imminent(200).is_none());
    }
}
