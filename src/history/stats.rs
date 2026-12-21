use super::{History, Totals};
use anyhow::Result;

#[derive(Debug)]
pub struct Day {
    pub date: String,
    pub words: u64,
}

#[derive(Default, Debug)]
pub struct Stats {
    pub today: String,
    /// Hoje, semana local (segunda a domingo), mês, desde o início.
    pub periods: [Totals; 4],
    pub streak: u32,
    pub best: u32,
    pub first_weekday: usize,
    pub days: Vec<Day>,
}

impl Totals {
    pub fn wpm(&self) -> u64 {
        if self.duration_ms == 0 {
            return 0;
        }
        (self.words as f64 * 60_000. / self.duration_ms as f64).round() as u64
    }

    pub fn saved_minutes(&self) -> u64 {
        // A referência usa a velocidade arredondada exibida no painel.
        let wpm = self.wpm();
        let words = self.words as f64;
        if wpm <= 40 {
            return 0;
        }
        (words / 40. - words / wpm as f64).round() as u64
    }
}

impl History {
    pub fn reset_stats(&self) -> Result<()> {
        self.0.execute("DELETE FROM daily_totals", [])?;
        Ok(())
    }

    pub fn today(&self) -> Result<String> {
        Ok(self
            .0
            .query_row("SELECT date('now','localtime')", [], |row| row.get(0))?)
    }

    pub fn stats(&self) -> Result<Stats> {
        self.stats_on(&self.today()?)
    }

    fn stats_on(&self, today: &str) -> Result<Stats> {
        let mut stats = Stats {
            today: today.to_owned(),
            first_weekday: self.0.query_row(
                "SELECT CAST(strftime('%w',?1,'start of month','-5 months') AS INTEGER)",
                [today],
                |r| r.get(0),
            )?,
            ..Stats::default()
        };
        // Diferenças entre datas civis preservam a sequência até em dias de 23 ou 25 horas.
        let mut stmt = self.0.prepare(
            "SELECT CAST(julianday(?1)-julianday(day) AS INTEGER),
                    day>=date(?1,'weekday 0','-6 days'), day>=date(?1,'start of month'),
                    words,dictations,duration_ms
             FROM daily_totals WHERE day<=?1 ORDER BY day",
        )?;
        let mut rows = stmt.query([today])?;
        let mut previous = None;
        while let Some(row) = rows.next()? {
            let ago: u32 = row.get(0)?;
            let periods = [ago == 0, row.get(1)?, row.get(2)?, true];
            let words: u64 = row.get(3)?;
            let dictations: u64 = row.get(4)?;
            let duration_ms: u64 = row.get(5)?;
            for (total, in_period) in stats.periods.iter_mut().zip(periods) {
                if in_period {
                    total.words += words;
                    total.dictations += dictations;
                    total.duration_ms += duration_ms;
                }
            }
            stats.streak = if previous == Some(ago + 1) {
                stats.streak + 1
            } else {
                1
            };
            stats.best = stats.best.max(stats.streak);
            previous = Some(ago);
        }
        // Até hoje terminar, a sequência que chegou a ontem ainda vale.
        if previous.is_some_and(|ago| ago > 1) {
            stats.streak = 0;
        }

        let mut calendar = self.0.prepare(
            "WITH RECURSIVE dates(day) AS (
                 SELECT date(?1,'start of month','-5 months')
                 UNION ALL SELECT date(day,'+1 day') FROM dates WHERE day<?1
             )
             SELECT day, coalesce(words,0)
             FROM dates LEFT JOIN daily_totals USING(day) ORDER BY day",
        )?;
        stats.days = calendar
            .query_map([today], |row| {
                Ok(Day {
                    date: row.get(0)?,
                    words: row.get(1)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
        Ok(stats)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn sample(dates: &[&str]) -> Result<History> {
        let db = History::open(Path::new(":memory:"))?;
        for day in dates {
            db.0.execute(
                "INSERT INTO daily_totals(day,words,dictations,duration_ms) VALUES (?1,80,2,60000)",
                [day],
            )?;
        }
        Ok(db)
    }

    #[test]
    fn empty_history_and_leap_day_are_visible() -> Result<()> {
        let db = sample(&[])?;
        let s = db.stats_on("2024-03-01")?;
        assert_eq!(s.today, "2024-03-01");
        assert_eq!(s.first_weekday, 0);
        assert_eq!(db.stats_on("2024-07-01")?.first_weekday, 4);
        assert_eq!(s.days.first().unwrap().date, "2023-10-01");
        assert_eq!(s.days[151].date, "2024-02-29");
        assert_eq!(s.days.last().unwrap().date, s.today);
        assert_eq!(s.days.len(), 153);
        assert!(s.days.iter().all(|d| d.words == 0));
        assert_eq!((s.streak, s.best), (0, 0));
        assert!(s.periods.iter().all(|t| *t == Totals::default()));
        assert_eq!(s.periods[3].wpm(), 0);
        assert_eq!(s.periods[3].saved_minutes(), 0);
        Ok(())
    }

    #[test]
    fn periods_and_streaks_cross_years_and_use_local_monday() -> Result<()> {
        let h = sample(&[
            "2020-02-28",
            "2020-02-29",
            "2020-03-01",
            "2020-03-02",
            "2020-03-03",
            "2024-12-29",
            "2024-12-30",
            "2024-12-31",
            "2025-01-01",
        ])?;
        let s = h.stats_on("2025-01-01")?;
        assert_eq!(s.periods.each_ref().map(|p| p.words), [80, 240, 80, 720]);
        assert_eq!(s.periods[1].dictations, 6);
        assert_eq!(s.periods[1].duration_ms, 180_000);
        assert_eq!(s.days.last().unwrap().words, 80);
        assert_eq!((s.streak, s.best), (4, 5));
        assert_eq!(h.stats_on("2025-01-02")?.streak, 4);
        assert_eq!(h.stats_on("2025-01-03")?.streak, 0);
        assert_eq!(h.stats_on("2025-01-05")?.periods[1].words, 240);
        assert_eq!(h.stats_on("2025-01-06")?.periods[1].words, 0);
        Ok(())
    }

    #[test]
    fn pace_and_saved_time_match_openwhispr_and_never_go_negative() {
        let mut t = Totals {
            words: 599,
            dictations: 17,
            duration_ms: 266_000,
        };
        assert_eq!(t.wpm(), 135);
        assert_eq!(t.saved_minutes(), 11);
        t.duration_ms = 4_000_000;
        assert_eq!(t.saved_minutes(), 0);
        t.duration_ms = 0;
        assert_eq!(t.wpm(), 0);
        assert_eq!(t.saved_minutes(), 0);
    }

    #[test]
    fn reset_removes_only_activity_and_new_saves_start_from_zero() -> Result<()> {
        let mut h = sample(&[])?;
        h.save("um dois", 1000)?;
        assert_eq!(h.stats()?.periods[3], h.totals()?);
        h.reset_stats()?;
        assert_eq!(h.stats()?.periods[3], Totals::default());
        assert_eq!(h.recent()?[0].text, "um dois");
        h.save("novo", 2000)?;
        h.delete(h.recent()?[0].id)?;
        assert_eq!(
            h.stats()?.periods[3],
            Totals {
                words: 1,
                dictations: 1,
                duration_ms: 2000
            }
        );
        Ok(())
    }
}
