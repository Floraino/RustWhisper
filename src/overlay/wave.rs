use super::draw::{Canvas, Ink, fade};

// waveformMath.ts. O gravador fornece picos, não as amostras RMS da Web Audio.
#[derive(Default)]
pub struct Wave {
    bars: [f32; 20],
    offset: f32,
    pending: f32,
    floor: f32,
    peak: f32,
}

impl Wave {
    fn sample(&mut self, v: f32, dt: f32) -> f32 {
        self.floor = self.floor.max(0.0018);
        let level = if v.is_finite() { v.max(0.) } else { 0. };
        if level > 0. && level < (self.floor * 2.2).min(0.007) {
            let tau = if level < self.floor { 0.18 } else { 2.2 };
            self.floor =
                ((level - self.floor) * (1. - (-dt / tau).exp()) + self.floor).clamp(0.0018, 0.007);
        }
        let signal = (level - self.floor).max(0.);
        self.peak = (self.peak * (-dt / 3.2).exp()).max(0.012).max(signal);
        (signal / self.peak).powf(0.68)
    }

    pub fn update(&mut self, levels: &[f32; 21], dt: f32, motion: bool) {
        if self.peak == 0. || !motion {
            *self = Self::default();
            for (i, &v) in levels[1..].iter().enumerate() {
                self.bars[i] = self.sample(v, 0.04);
            }
            return;
        }
        self.pending = self.pending.max(levels[20]);
        self.offset += dt * 30.;
        if self.offset >= 4. {
            self.offset -= 4.;
            self.bars.rotate_left(1);
            self.bars[19] = self.sample(self.pending, 4. / 30.);
            self.pending = 0.;
        }
    }

    pub fn draw(&self, c: &mut Canvas<'_>, left: f32, y: f32, ink: Ink) {
        for (i, &v) in self.bars.iter().enumerate() {
            let dx = 1. + i as f32 * 4. - self.offset;
            let edge = (dx / 8.).min((74. - dx) / 6.).clamp(0., 1.);
            let opacity = if v <= 0.01 {
                0.42
            } else {
                0.42 + (v * 1.5).min(1.) * 0.48
            };
            if edge > 0. {
                c.rect(
                    [left + dx - 1., y - 1. - 10. * v, 2., 2. + 20. * v],
                    1.,
                    fade(ink, edge * opacity),
                    0.,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meter_ignores_noise_and_recovers_after_loud_input() {
        let mut wave = Wave::default();
        for v in [f32::NAN, 0., 0.0018] {
            assert_eq!(wave.sample(v, 0.1), 0.);
        }
        assert_eq!(wave.sample(1., 0.1), 1.);
        let quiet = wave.sample(0.01, 0.1);
        assert!(wave.sample(0.01, 3.) > quiet);
    }
}
