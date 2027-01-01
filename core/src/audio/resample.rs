/// Streaming mono resampler. Averages when reducing the rate, which is enough filtering for speech,
/// and interpolates when raising it.
pub struct Resampler {
    step: f64,
    position: f64,
    previous: f32,
    sum: f64,
    weight: f64,
}

impl Resampler {
    pub fn new(from: u32, to: u32) -> Self {
        Self {
            step: f64::from(from) / f64::from(to),
            position: 0.0,
            previous: 0.0,
            sum: 0.0,
            weight: 0.0,
        }
    }

    pub fn push(&mut self, input: &[f32], out: &mut Vec<f32>) {
        for &sample in input {
            if self.step > 1.0 {
                self.average(sample, out);
            } else {
                self.interpolate(sample, out);
            }
        }
    }

    fn average(&mut self, sample: f32, out: &mut Vec<f32>) {
        let room = self.step - self.weight;
        if room > 1.0 {
            self.sum += f64::from(sample);
            self.weight += 1.0;
        } else {
            out.push(((self.sum + f64::from(sample) * room) / self.step) as f32);
            self.weight = 1.0 - room;
            self.sum = f64::from(sample) * self.weight;
        }
    }

    fn interpolate(&mut self, sample: f32, out: &mut Vec<f32>) {
        while self.position < 1.0 {
            let t = self.position as f32;
            out.push(self.previous + (sample - self.previous) * t);
            self.position += self.step;
        }
        self.position -= 1.0;
        self.previous = sample;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(from: u32, to: u32, hz: f32) -> Vec<f32> {
        let input: Vec<f32> = (0..from)
            .map(|i| (2.0 * std::f32::consts::PI * hz * i as f32 / from as f32).sin())
            .collect();
        let (mut r, mut out) = (Resampler::new(from, to), Vec::new());
        // Uneven chunks, as audio callbacks deliver them.
        input.chunks(317).for_each(|c| r.push(c, &mut out));
        out
    }

    #[test]
    fn keeps_duration_pitch_and_loudness() {
        for (from, to) in [(48_000, 16_000), (44_100, 16_000), (22_050, 48_000), (16_000, 16_000)] {
            let out = run(from, to, 300.0);
            assert!((out.len() as i64 - i64::from(to)).abs() <= 2, "{from}→{to}: {}", out.len());
            let crossings = out.windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count();
            assert!((299..=301).contains(&crossings), "{from}→{to}: {crossings}");
            let loudness = crate::audio::rms(&out);
            assert!((loudness - 0.707).abs() < 0.02, "{from}→{to}: {loudness}");
        }
    }
}
