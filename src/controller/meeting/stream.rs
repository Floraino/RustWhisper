use rustwhisper::engine::RATE;
use std::time::Duration;

#[derive(Default)]
pub(super) struct Track {
    samples: Vec<f32>,
    since: u64,
    last: Option<Duration>,
    pub level: f32,
    pub heard: bool,
}

impl Track {
    pub fn pending(&self) -> bool {
        self.last.is_some()
    }
    pub fn before(&self, at: u64) -> bool {
        self.pending() && self.since < at
    }
    pub fn append(&mut self, samples: Vec<f32>, now: Duration) {
        let rms = (samples.iter().map(|v| v * v).sum::<f32>() / samples.len().max(1) as f32).sqrt();
        self.level = (rms * 9.).min(1.);
        if rms >= 0.003 {
            if self.last.is_none() {
                self.since = now
                    .saturating_sub(Duration::from_secs_f64(samples.len() as f64 / RATE as f64))
                    .as_secs();
            }
            self.last = Some(now);
            self.heard = true;
        }
        self.samples.extend(samples);
    }

    pub fn push(&mut self, samples: Vec<f32>, now: Duration) -> Option<(u64, Vec<f32>)> {
        self.append(samples, now);
        if let Some(last) = self.last {
            if self.samples.len() >= RATE * 6
                || now.saturating_sub(last) >= Duration::from_millis(480)
            {
                return self.flush();
            }
        } else {
            // Preserva o início de uma sílaba baixa, sem acumular silêncio.
            let old = self.samples.len().saturating_sub(RATE / 5);
            self.samples.drain(..old);
        }
        None
    }
    pub fn flush(&mut self) -> Option<(u64, Vec<f32>)> {
        let samples = std::mem::take(&mut self.samples);
        self.last.take().map(|_| (self.since, samples))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_never_queues_and_gap_flushes_pc_even_without_packets() {
        let mut track = Track::default();
        for n in 0..120 {
            assert!(
                track
                    .push(vec![0.; 1600], Duration::from_millis(n * 100))
                    .is_none()
            );
        }
        assert!(
            track
                .push(vec![0.06; 8000], Duration::from_millis(12500))
                .is_none()
        );
        let (at, audio) = track.push(vec![], Duration::from_secs(13)).unwrap();
        assert!((11..=12).contains(&at));
        assert!(audio.ends_with(&[0.06; 8000]));
        assert!(audio.len() <= 12800);
        assert!(track.flush().is_none());
    }

    #[test]
    fn long_speech_is_bounded_and_final_partial_is_kept() {
        let mut track = Track::default();
        let mut total = 0;
        for n in 1..=6110 {
            if let Some((_, data)) = track.push(vec![0.05; 1600], Duration::from_millis(n * 100)) {
                assert!(data.len() <= RATE * 6);
                total += data.len();
            }
        }
        total += track.flush().unwrap().1.len();
        assert_eq!(total, RATE * 611);
    }
}
