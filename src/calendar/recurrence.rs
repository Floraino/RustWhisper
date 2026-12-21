use jiff::{Span, Zoned, civil::DateTime, tz::TimeZone};

const DAYS: [&str; 7] = ["MO", "TU", "WE", "TH", "FR", "SA", "SU"];

struct Rule {
    interval: i64,
    weekly: bool,
    days: [bool; 7],
    count: i64,
    until: i64,
}

impl Rule {
    fn parse(text: &str, start: &Zoned) -> Option<Self> {
        let mut rule = Self {
            interval: 1,
            weekly: false,
            days: [false; 7],
            count: i64::MAX,
            until: i64::MAX,
        };
        let mut freq = None;
        let mut monday = true;
        for part in text.split(';') {
            let (key, value) = part.split_once('=')?;
            match key {
                "FREQ" => freq = Some(value),
                "INTERVAL" => rule.interval = value.parse::<u16>().ok()?.into(),
                "COUNT" => rule.count = value.parse::<u32>().ok()?.into(),
                "UNTIL" => {
                    let (s, tz) = match value.strip_suffix('Z') {
                        Some(s) => (s, TimeZone::UTC),
                        None => (value, start.time_zone().clone()),
                    };
                    rule.until = DateTime::strptime("%Y%m%dT%H%M%S", s)
                        .ok()?
                        .to_zoned(tz)
                        .ok()?
                        .timestamp()
                        .as_second();
                }
                "WKST" if DAYS.contains(&value) => monday = value == "MO",
                "BYDAY" => {
                    for d in value.split(',') {
                        rule.days[DAYS.iter().position(|&day| day == d)?] = true;
                    }
                }
                _ => return None,
            }
        }
        if rule.interval == 0 || (!monday && rule.interval > 1 && freq == Some("WEEKLY")) {
            return None;
        }
        match freq? {
            "DAILY" if !rule.days.contains(&true) => {}
            "WEEKLY" => {
                rule.weekly = true;
                if !rule.days.contains(&true) {
                    rule.days[start.weekday().to_monday_zero_offset() as usize] = true;
                }
            }
            _ => return None,
        }
        Some(rule)
    }

    fn matches(&self, offset: i64, first_day: usize) -> bool {
        if !self.weekly {
            return offset % self.interval == 0 && offset / self.interval < self.count;
        }
        let position = offset + first_day as i64;
        let week = position / 7;
        let day = (position % 7) as usize;
        if week % self.interval != 0 || !self.days[day] {
            return false;
        }
        let total = |end: usize| self.days[..end].iter().filter(|&&v| v).count() as i64;
        week / self.interval * total(7) + total(day) - total(first_day) < self.count
    }
}

pub(super) fn starts(start: &Zoned, text: &str, now: i64, duration: i64) -> Vec<i64> {
    let first = start.timestamp().as_second();
    let Some(rule) = Rule::parse(text, start) else {
        return vec![first];
    };
    // A janela inclui uma folga para a mudança de fuso. Não percorrer os anos desde a criação da série.
    let lower = ((now - duration - first) / 86400 - 1).max(0);
    let upper = (now - first) / 86400 + 8;
    (lower..=upper)
        .filter(|&n| rule.matches(n, start.weekday().to_monday_zero_offset() as usize))
        .filter_map(|n| start.checked_add(Span::new().days(n)).ok())
        .map(|date| date.timestamp().as_second())
        .filter(|&t| t <= rule.until)
        .collect()
}
