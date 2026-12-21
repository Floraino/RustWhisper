use super::*;

const GOOGLE: &str =
    "https://calendar.google.com/calendar/ical/test%40example.invalid/private-synthetic/basic.ics";
const OUTLOOK: &str =
    "https://outlook.office365.com/owa/calendar/mock@example.invalid/fake/calendar.ics";

#[test]
fn only_accepts_published_ics_for_the_selected_provider() {
    for (provider, url) in [
        (Feed::Google, GOOGLE),
        (Feed::Outlook, OUTLOOK),
        (
            Feed::Outlook,
            "https://outlook.live.com/owa/calendar/test/value/calendar.ics",
        ),
    ] {
        provider.validate(url).unwrap();
    }
    assert!(Feed::Google.validate(OUTLOOK).is_err());
    assert!(Feed::Outlook.validate(GOOGLE).is_err());
    for address in [
        GOOGLE.replace("https:", "http:"),
        GOOGLE.replace(".com", ".com.evil.invalid"),
        GOOGLE.replace(".com", ".com:333"),
        GOOGLE.replace(".com", ".com@evil.invalid"),
        GOOGLE.replace("calendar.google", "user:pass@calendar.google"),
        GOOGLE.replace("calendar.google", "127.0.0.1"),
        GOOGLE.replace("private-synthetic", "public"),
        GOOGLE.replace("private-synthetic", "private-"),
        GOOGLE.replace("private-synthetic", "private-x%2Fy"),
        GOOGLE.replace("private-synthetic", "private-x/../private-y"),
        GOOGLE.replace("basic.ics", "basic.html"),
        format!("{GOOGLE}?redirect=now"),
        format!("{GOOGLE}#fragment"),
    ] {
        let error = Feed::Google.validate(&address).unwrap_err();
        assert!(!error.to_string().contains("example.invalid"));
    }
    assert!(
        Feed::Outlook
            .validate(&OUTLOOK.replace("calendar.ics", "calendar.html"))
            .is_err()
    );
}

#[cfg(windows)]
#[test]
fn vault_is_isolated_and_failed_validation_preserves_previous_link() -> Result<()> {
    let feed = Feed::Google;
    assert!(vault::target(feed).starts_with("RustWhisperTest/"));
    assert!(!feed.connected()?);
    assert!(
        feed.connect_with(OUTLOOK, |_| panic!("rede não autorizada"))
            .is_err()
    );
    feed.connect_with(GOOGLE, |_| {
        Ok(Zeroizing::new(
            b"BEGIN:VCALENDAR\nVERSION:2.0\nEND:VCALENDAR".to_vec(),
        ))
    })?;
    assert!(feed.connected()?);
    assert!(!Feed::Outlook.connected()?);
    let replacement = GOOGLE.replace("synthetic", "other");
    assert!(
        feed.connect_with(&replacement, |_| Ok(Zeroizing::new(b"HTML".to_vec())))
            .is_err()
    );
    assert!(vault::read(feed)?.is_some_and(|saved| *saved == GOOGLE));
    feed.disconnect()?;
    feed.disconnect()?;
    assert!(!feed.connected()?);
    Ok(())
}

fn second(value: &str) -> i64 {
    value.parse::<jiff::Timestamp>().unwrap().as_second()
}

fn events(body: &str) -> Vec<Event> {
    let feed = format!("BEGIN:VCALENDAR\nVERSION:2.0\n{body}\nEND:VCALENDAR");
    ics::parse(&feed, second("2026-12-21T10:30:00Z")).unwrap()
}

#[test]
fn rejects_bad_feeds_ignores_cancelled_past_and_untimed_events() {
    for value in [
        "<html>",
        "BEGIN:VCALENDAR\nBEGIN:VEVENT\nEND:VCALENDAR",
        "BEGIN:VCALENDAR\n",
    ] {
        assert!(ics::parse(value, 0).is_err());
    }
    let found = events(
        "BEGIN:VEVENT
DTSTART;TZID=E. South America Standard Time:20261221T100000
DTEND;TZID=America/Sao_Paulo:20261221T110000
SUMMARY:Teste\\, em duas
  partes
END:VEVENT
BEGIN:VEVENT
DTSTART:20261221T100000Z
DTEND:20261221T110000Z
SUMMARY:Em curso
BEGIN:VALARM
SUMMARY:Alarme
END:VALARM
END:VEVENT
BEGIN:VEVENT
DTSTART:20261221T100000Z
DTEND:20261221T110000Z
STATUS:CANCELLED
END:VEVENT
BEGIN:VEVENT
DTSTART:20261221T100000Z
DTEND:20261221T103000Z
END:VEVENT
BEGIN:VEVENT
DTSTART;VALUE=DATE:20261222
DTEND;VALUE=DATE:20261223
END:VEVENT
BEGIN:VEVENT
DTSTART;TZID=Unknown:20261221T150000
DTEND;TZID=Unknown:20261221T160000
END:VEVENT",
    );
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].title, "Em curso");
    assert_eq!(found[1].title, "Teste, em duas partes");
    assert_eq!(found[1].start, second("2026-12-21T13:00:00Z"));
    assert_eq!(found[1].end, second("2026-12-21T14:00:00Z"));
}

#[test]
fn expands_only_occurrences_in_window_and_applies_exclusions_and_overrides() {
    let found = events(
        "BEGIN:VEVENT
UID:one
DTSTART:20261207T120000Z
DTEND:20261207T123000Z
RRULE:FREQ=WEEKLY;BYDAY=MO,WE,FR
EXDATE:20261223T120000Z
END:VEVENT
BEGIN:VEVENT
UID:one
RECURRENCE-ID:20261225T120000Z
DTSTART:20261225T150000Z
DTEND:20261225T153000Z
END:VEVENT
BEGIN:VEVENT
UID:two
DTSTART:20261219T110000Z
DTEND:20261219T120000Z
RRULE:FREQ=DAILY;COUNT=3
END:VEVENT",
    );
    assert_eq!(
        found.iter().map(|e| e.start).collect::<Vec<_>>(),
        [
            "2026-12-21T11:00:00Z",
            "2026-12-21T12:00:00Z",
            "2026-12-25T15:00:00Z"
        ]
        .map(second)
    );
}

#[test]
fn recurring_events_keep_local_time_across_daylight_saving() {
    let calendar = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nDTSTART;TZID=Eastern Standard Time:20260306T100000\r\nDTEND;TZID=Eastern Standard Time:20260306T110000\r\nRRULE:FREQ=DAILY;INTERVAL=2;UNTIL=20260308T140000Z\r\nEND:VEVENT\r\nEND:VCALENDAR";
    let found = ics::parse(calendar, second("2026-03-06T10:00:00Z")).unwrap();
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].start, second("2026-03-06T15:00:00Z"));
    assert_eq!(found[1].start, second("2026-03-08T14:00:00Z"));
}

#[test]
fn rejects_malformed_feeds_and_excessive_exceptions_before_expanding() {
    let exceptions = "20261221T120000Z,".repeat(5000);
    let feed = format!(
        "BEGIN:VCALENDAR\nVERSION:2.0\nBEGIN:VEVENT\nEXDATE:{exceptions}\nEND:VEVENT\nEND:VCALENDAR"
    );
    assert!(ics::parse(&feed, 0).is_err());
    assert!(ics::parse("BEGIN:VCALENDAR\nVERSION:2.0\ninvalid\nEND:VCALENDAR", 0).is_err());
}

#[test]
fn weekly_sunday_boundary_and_long_multibyte_titles() {
    let items = events(&format!(
        "BEGIN:VEVENT\nUID:a\nDTSTART:20261207T120000Z\nDTEND:20261207T123000Z\nSUMMARY:{}\nRRULE:FREQ=WEEKLY;BYDAY=MO;WKST=SU\nEND:VEVENT",
        "青".repeat(115)
    ));
    assert_eq!(items.len(), 1);
    assert!(items[0].title.len() <= 320);
}
