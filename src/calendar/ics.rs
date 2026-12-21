use super::Event;
use anyhow::{Result, anyhow, ensure};
use jiff::{Zoned, civil::DateTime, tz::TimeZone};
use std::collections::HashSet;

const INVALID: &str = "O link não retornou uma agenda iCalendar válida.";
const WEEK: i64 = 7 * 86400;

#[derive(Default)]
struct Entry<'a> {
    title: &'a str,
    id: &'a str,
    start: Option<Zoned>,
    end: Option<i64>,
    rule: Option<&'a str>,
    excluded: HashSet<i64>,
    original: Option<i64>,
    cancelled: bool,
}

fn zone(key: &str) -> Option<TimeZone> {
    let Some(id) = key.split(';').find_map(|p| p.strip_prefix("TZID=")) else {
        return Some(TimeZone::system());
    };
    let name = match id.trim_matches('"') {
        "E. South America Standard Time" => "America/Sao_Paulo",
        "SA Eastern Standard Time" => "America/Cayenne",
        "SA Western Standard Time" => "America/La_Paz",
        "Central Brazilian Standard Time" => "America/Cuiaba",
        "Eastern Standard Time" => "America/New_York",
        "Pacific Standard Time" => "America/Los_Angeles",
        "Mountain Standard Time" => "America/Denver",
        "Central Standard Time" => "America/Chicago",
        "GMT Standard Time" => "Europe/London",
        "W. Europe Standard Time" => "Europe/Berlin",
        "Romance Standard Time" => "Europe/Paris",
        other => other,
    };
    TimeZone::get(name).ok()
}

fn time(key: &str, value: &str) -> Option<Zoned> {
    let (value, tz) = if let Some(utc) = value.strip_suffix('Z') {
        (utc, TimeZone::UTC)
    } else {
        (value, zone(key)?)
    };
    DateTime::strptime("%Y%m%dT%H%M%S", value)
        .ok()?
        .to_zoned(tz)
        .ok()
}

fn second(key: &str, value: &str) -> Option<i64> {
    Some(time(key, value)?.timestamp().as_second())
}

fn title(raw: &str) -> String {
    let mut chars = raw.chars();
    let mut out = String::new();
    for _ in 0..120 {
        let Some(mut c) = chars.next() else { break };
        if c == '\\' {
            c = match chars.next() {
                Some('n' | 'N') => ' ',
                Some(c) => c,
                None => break,
            };
        }
        if !c.is_control() && !matches!(c,'\u{202A}'..='\u{202E}'|'\u{2066}'..='\u{2069}') {
            if out.len() + c.len_utf8() > 320 {
                break;
            }
            out.push(c)
        }
    }
    if out.trim().is_empty() {
        "Reunião".to_string()
    } else {
        out.trim().to_owned()
    }
}

impl<'a> Entry<'a> {
    fn property(&mut self, key: &str, value: &'a str) {
        match key.split(';').next().unwrap_or_default() {
            "UID" => self.id = value,
            "SUMMARY" => self.title = value,
            "DTSTART" => self.start = time(key, value),
            "DTEND" => self.end = second(key, value),
            "STATUS" if value == "CANCELLED" => self.cancelled = true,
            "RRULE" => self.rule = Some(value),
            "RECURRENCE-ID" => self.original = second(key, value),
            "EXDATE" => self
                .excluded
                .extend(value.split(',').filter_map(|v| second(key, v))),
            _ => {}
        }
    }
}

fn entries(body: &str) -> Result<Vec<Entry<'_>>> {
    let mut lines = body.trim_start_matches('\u{feff}').trim().lines();
    ensure!(
        lines.next() == Some("BEGIN:VCALENDAR") && lines.next_back() == Some("END:VCALENDAR"),
        INVALID
    );
    let mut items = Vec::new();
    let mut current = None;
    let mut stack = Vec::new();
    let mut version = false;
    let mut exceptions = 0;
    for line in lines {
        if line.is_empty() {
            continue;
        }
        let (key, value) = line.split_once(':').ok_or_else(|| anyhow!(INVALID))?;
        if key.starts_with("EXDATE") {
            exceptions += value.split(',').count();
            ensure!(key.len() <= 256 && exceptions <= 4096, INVALID);
        }
        match key {
            "BEGIN" => {
                ensure!(stack.len() < 8 && value != "VCALENDAR", INVALID);
                if value == "VEVENT" {
                    ensure!(stack.is_empty() && items.len() < 20000, INVALID);
                    current = Some(Entry::default());
                }
                stack.push(value);
            }
            "END" => {
                ensure!(stack.pop() == Some(value), INVALID);
                if value == "VEVENT" {
                    items.push(current.take().ok_or_else(|| anyhow!(INVALID))?);
                }
            }
            "VERSION" if stack.is_empty() => version = value == "2.0",
            _ if stack.len() == 1
                && let Some(ref mut item) = current =>
            {
                item.property(key, value)
            }
            _ => {}
        }
    }
    ensure!(version && stack.is_empty(), INVALID);
    Ok(items)
}

pub(super) fn parse(text: &str, now: i64) -> Result<Vec<Event>> {
    let body = text
        .replace("\r\n", "\n")
        .replace("\n ", "")
        .replace("\n\t", "");
    let items = entries(&body)?;
    let overrides: HashSet<_> = items
        .iter()
        .filter_map(|item| Some((item.id, item.original?)))
        .collect();
    let mut output = Vec::new();
    for item in items {
        let (Some(first), Some(end)) = (item.start, item.end) else {
            continue;
        };
        let start = first.timestamp().as_second();
        let duration = end - start;
        if item.cancelled || duration <= 0 || start >= now + WEEK {
            continue;
        }
        let occurrences = match item.rule {
            Some(rule) if duration <= WEEK => {
                super::recurrence::starts(&first, rule, now, duration)
            }
            _ => vec![start],
        };
        for stamp in occurrences {
            if stamp >= now + WEEK
                || stamp + duration <= now
                || item.excluded.contains(&stamp)
                || (item.original.is_none() && overrides.contains(&(item.id, stamp)))
            {
                continue;
            }
            ensure!(
                output.len() < 4096,
                "Agenda com muitas reuniões nesta semana."
            );
            output.push(Event {
                title: title(item.title),
                start: stamp,
                end: stamp + duration,
            });
        }
    }
    output.sort_by_key(|e| e.start);
    Ok(output)
}
