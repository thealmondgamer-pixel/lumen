//! Turns sound into light: loudness, beats, and the loudness of four bands.
//! Sound is analysed in memory and never stored.

use realfft::{RealFftPlanner, RealToComplex};
use serde::Serialize;
use std::{collections::VecDeque, sync::Arc};

const SIZE: usize = 1024;
const HOP: usize = 512;
/// Band edges in Hz: sub-bass, bass, mids, highs.
const BANDS: [(f32, f32); 4] = [
    (20.0, 60.0),
    (60.0, 250.0),
    (250.0, 2_000.0),
    (2_000.0, 12_000.0),
];
/// Beats closer than this are dropped, so the light never flashes more than 3 times a second.
pub const MIN_BEAT_GAP: f32 = 0.34;
/// How long a beat glows, in seconds.
const PULSE_FADE: f32 = 0.15;
/// How much the low end must rise, compared with its loudness, to count as a beat.
const ONSET: f32 = 0.2;
/// Seconds of history for the beat threshold and the tempo.
const THRESHOLD_SECONDS: f32 = 1.0;
const TEMPO_SECONDS: f32 = 6.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Frame {
    /// Smoothed loudness, 0 to 1.
    pub energy: f32,
    /// 1 on a beat, then fades to 0.
    pub beat: f32,
    pub bands: [f32; 4],
    /// 0 when unknown.
    pub bpm: f32,
}

pub struct Analyzer {
    rate: f32,
    fft: Arc<dyn RealToComplex<f32>>,
    window: Vec<f32>,
    input: VecDeque<f32>,
    scratch: Vec<f32>,
    spectrum: Vec<realfft::num_complex::Complex<f32>>,
    previous: Vec<f32>,
    flux: VecDeque<f32>,
    peaks: [f32; 5],
    since_beat: f32,
    since_tempo: f32,
    frame: Frame,
}

impl Analyzer {
    pub fn new(sample_rate: u32) -> Self {
        let fft = RealFftPlanner::new().plan_fft_forward(SIZE);
        let window = (0..SIZE)
            .map(|i| 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / SIZE as f32).cos())
            .collect();
        Self {
            rate: sample_rate as f32,
            spectrum: fft.make_output_vec(),
            scratch: fft.make_input_vec(),
            fft,
            window,
            input: VecDeque::with_capacity(SIZE * 2),
            previous: vec![0.0; SIZE / 2 + 1],
            flux: VecDeque::new(),
            peaks: [1e-3; 5],
            since_beat: f32::MAX,
            since_tempo: 0.0,
            frame: Frame::default(),
        }
    }

    fn hop_seconds(&self) -> f32 {
        HOP as f32 / self.rate
    }

    /// Adds mono samples. Returns the newest frame.
    pub fn push(&mut self, samples: &[f32]) -> Frame {
        self.input.extend(samples);
        while self.input.len() >= SIZE {
            self.step();
            self.input.drain(..HOP);
        }
        self.frame
    }

    fn step(&mut self) {
        let hop = self.hop_seconds();
        for ((out, sample), weight) in self.scratch.iter_mut().zip(&self.input).zip(&self.window) {
            *out = sample * weight;
        }
        if self
            .fft
            .process(&mut self.scratch, &mut self.spectrum)
            .is_err()
        {
            return;
        }
        let bin_hz = self.rate / SIZE as f32;
        let magnitude: Vec<f32> = self
            .spectrum
            .iter()
            .map(|c| (c.norm() / SIZE as f32).ln_1p() * 20.0)
            .collect();

        // Rises in the low end make beats. Highs count a little, for songs without a kick drum.
        let mut flux = 0.0;
        let mut low = 0.0;
        for (bin, (now, before)) in magnitude.iter().zip(&self.previous).enumerate() {
            let rise = (now - before).max(0.0);
            if (bin as f32) * bin_hz < 250.0 {
                flux += rise;
                low += now;
            } else {
                flux += rise * 0.1;
            }
        }
        self.previous = magnitude.clone();

        // Each value is divided by its recent peak, so the result does not depend on the volume.
        let mut levels = [0.0; 5];
        for (i, (low, high)) in BANDS.iter().enumerate() {
            let start = ((low / bin_hz) as usize).max(1);
            // At 48 kHz one slot is 47 Hz wide, so a band may hold a single slot.
            let end = ((high / bin_hz) as usize).clamp(start + 1, magnitude.len());
            let range = start..end;
            let count = range.len().max(1) as f32;
            levels[i] = magnitude[range].iter().sum::<f32>() / count;
        }
        levels[4] = levels.iter().take(4).sum::<f32>() / 4.0;
        let fall = (-hop / 3.0).exp();
        for (level, peak) in levels.iter_mut().zip(&mut self.peaks) {
            *peak = (*peak * fall).max(*level).max(1e-3);
            *level = (*level / *peak).clamp(0.0, 1.0);
        }

        let history = (THRESHOLD_SECONDS / hop) as usize;
        let mean = self.flux.iter().rev().take(history).sum::<f32>()
            / history.min(self.flux.len()).max(1) as f32;
        let spread = (self
            .flux
            .iter()
            .rev()
            .take(history)
            .map(|f| (f - mean).powi(2))
            .sum::<f32>()
            / history.min(self.flux.len()).max(1) as f32)
            .sqrt();
        self.flux.push_back(flux);
        while self.flux.len() > (TEMPO_SECONDS / hop) as usize {
            self.flux.pop_front();
        }

        self.since_beat += hop;
        // Measured against the low end's own loudness, so quiet songs have beats
        // and the small wobble of a steady note does not.
        // Tests: a kick raises the low end by 0.3 to 0.9 of its loudness, a steady note by under 0.06.
        let loud_enough = levels[4] > 0.05 && low > 1e-6 && flux > ONSET * low;
        let beat = loud_enough
            && flux > mean + 1.5 * spread + 0.1 * mean
            && self.since_beat >= MIN_BEAT_GAP;
        self.frame.beat = if beat {
            self.since_beat = 0.0;
            1.0
        } else {
            self.frame.beat * (-hop / PULSE_FADE).exp()
        };

        let smooth = 1.0 - (-hop / 0.12).exp();
        self.frame.energy += (levels[4] - self.frame.energy) * smooth;
        for (band, level) in self.frame.bands.iter_mut().zip(levels) {
            *band += (level - *band) * smooth;
        }
        self.since_tempo += hop;
        if self.since_tempo >= 0.5 {
            self.since_tempo = 0.0;
            self.frame.bpm = tempo(self.flux.make_contiguous(), hop);
        }
    }
}

/// The tempo with the strongest repeat in the beat signal, 0 when none is clear.
fn tempo(flux: &[f32], hop: f32) -> f32 {
    if flux.len() as f32 * hop < TEMPO_SECONDS * 0.5 {
        return 0.0;
    }
    let mean = flux.iter().sum::<f32>() / flux.len() as f32;
    let centered: Vec<f32> = flux.iter().map(|f| f - mean).collect();
    let score = |lag: usize| -> f32 {
        centered
            .iter()
            .zip(&centered[lag..])
            .map(|(a, b)| a * b)
            .sum::<f32>()
            / (centered.len() - lag) as f32
    };
    let power = score(0);
    if power <= f32::EPSILON {
        return 0.0;
    }
    // A tempo also repeats at twice its beat length, so half tempo gets a small share of the score.
    let best = (70..=180)
        .map(|bpm| {
            let lag = |b: f32| ((60.0 / b) / hop).round() as usize;
            let value =
                score(lag(bpm as f32)) + 0.5 * score(lag(bpm as f32 / 2.0).min(centered.len() - 1));
            (bpm, value)
        })
        .max_by(|a, b| a.1.total_cmp(&b.1));
    match best {
        Some((bpm, value)) if value > 0.1 * power => bpm as f32,
        _ => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 48_000;

    /// A kick drum every `60 / bpm` seconds, with quiet hi-hats and a bass note.
    fn kicks(bpm: f32, seconds: f32, volume: f32) -> Vec<f32> {
        let gap = 60.0 / bpm;
        let mut noise = 1_u32;
        (0..(seconds * RATE as f32) as usize)
            .map(|i| {
                let t = i as f32 / RATE as f32;
                let since = t % gap;
                let kick = (std::f32::consts::TAU * (50.0 + 80.0 * (-since * 30.0).exp()) * since)
                    .sin()
                    * (-since * 18.0).exp();
                noise = noise.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let hat = ((noise >> 9) as f32 / (1 << 23) as f32 - 0.5) * 0.04;
                let bass = (std::f32::consts::TAU * 110.0 * t).sin() * 0.1;
                (kick * 0.8 + hat + bass) * volume
            })
            .collect()
    }

    /// Runs the analyser and returns the time of every beat.
    fn beats(samples: &[f32]) -> (Vec<f32>, Frame) {
        let mut analyzer = Analyzer::new(RATE);
        let mut times = Vec::new();
        let mut frame = Frame::default();
        for (i, chunk) in samples.chunks(HOP).enumerate() {
            frame = analyzer.push(chunk);
            if frame.beat == 1.0 {
                times.push(i as f32 * HOP as f32 / RATE as f32);
            }
        }
        (times, frame)
    }

    #[test]
    fn finds_kicks_and_tempo_at_any_volume() {
        for volume in [1.0, 0.05] {
            let (times, frame) = beats(&kicks(120.0, 10.0, volume));
            let after_start: Vec<_> = times.iter().filter(|t| **t > 2.0).collect();
            assert!(
                (15..=17).contains(&after_start.len()),
                "volume {volume}: {times:?}"
            );
            for pair in after_start.windows(2) {
                assert!(
                    (pair[1] - pair[0] - 0.5).abs() < 0.05,
                    "volume {volume}: {times:?}"
                );
            }
            assert!(
                (frame.bpm - 120.0).abs() <= 2.0,
                "volume {volume}: bpm {}",
                frame.bpm
            );
            assert!(
                frame.energy > 0.05 && frame.bands.iter().all(|b| *b > 0.05),
                "{frame:?}"
            );
        }
    }

    #[test]
    fn never_more_than_three_beats_a_second() {
        let (times, _) = beats(&kicks(480.0, 6.0, 1.0));
        assert!(!times.is_empty());
        for pair in times.windows(2) {
            assert!(pair[1] - pair[0] >= MIN_BEAT_GAP - 0.011, "{times:?}");
        }
    }

    #[test]
    fn silence_and_a_steady_tone_have_no_beats() {
        let (times, frame) = beats(&vec![0.0; RATE as usize * 4]);
        assert!(times.is_empty());
        assert_eq!(frame.bpm, 0.0);
        assert!(frame.energy < 0.01);
        let tone: Vec<f32> = (0..RATE as usize * 4)
            .map(|i| (std::f32::consts::TAU * 80.0 * i as f32 / RATE as f32).sin() * 0.5)
            .collect();
        let (times, _) = beats(&tone);
        assert!(times.iter().all(|t| *t < 0.1), "{times:?}");
    }
}
