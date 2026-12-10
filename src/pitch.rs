//! Monophonic pitch detection with the YIN algorithm
//! (de Cheveigné & Kawahara, 2002).

/// Lowest and highest frequency we look for, roughly C2 to C6.
const MIN_HZ: f32 = 65.0;
const MAX_HZ: f32 = 1100.0;
/// Quieter signals (RMS) count as silence.
const SILENCE_RMS: f32 = 0.01;
/// How periodic a signal must be to count as a tone (lower is stricter).
const THRESHOLD: f32 = 0.15;

/// Number of samples to analyse at once: at least 40 ms, so that two periods
/// of the lowest note fit in.
pub fn window_len(sample_rate: u32) -> usize {
    (sample_rate as usize / 25).next_power_of_two()
}

/// Fundamental frequency of `samples` in Hz, or `None` for silence and noise.
pub fn detect(samples: &[f32], sample_rate: u32) -> Option<f32> {
    let rate = sample_rate as f32;
    let min_lag = (rate / MAX_HZ).floor() as usize;
    let max_lag = (rate / MIN_HZ).ceil() as usize;
    if min_lag < 2 || samples.len() < 2 * max_lag {
        return None;
    }
    let energy: f32 = samples.iter().map(|s| s * s).sum();
    if (energy / samples.len() as f32).sqrt() < SILENCE_RMS {
        return None;
    }

    // Cumulative mean normalised difference: near 0 where the signal repeats.
    let window = samples.len() - max_lag;
    let mut normalised = vec![1.0_f32; max_lag + 1];
    let mut sum = 0.0;
    for lag in 1..=max_lag {
        let difference: f32 = samples[..window]
            .iter()
            .zip(&samples[lag..lag + window])
            .map(|(a, b)| (a - b) * (a - b))
            .sum();
        sum += difference;
        if sum > 0.0 {
            normalised[lag] = difference * lag as f32 / sum;
        }
    }

    // Take the first dip below the threshold, not the deepest one, which would
    // often be an octave too low.
    let mut lag = (min_lag..max_lag).find(|&lag| normalised[lag] < THRESHOLD)?;
    while lag + 1 < max_lag && normalised[lag + 1] < normalised[lag] {
        lag += 1;
    }

    // Parabolic interpolation between neighbouring lags.
    let (left, mid, right) = (normalised[lag - 1], normalised[lag], normalised[lag + 1]);
    let curve = left - 2.0 * mid + right;
    let offset = if curve > 0.0 {
        0.5 * (left - right) / curve
    } else {
        0.0
    };
    Some(rate / (lag as f32 + offset))
}

/// Frequency in Hz to a fractional MIDI note number (A4 = 440 Hz = 69).
pub fn hz_to_midi(hz: f32) -> f32 {
    69.0 + 12.0 * (hz / 440.0).log2()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;

    /// A tone made of the given `(harmonic, amplitude)` parts.
    fn tone(hz: f32, rate: u32, parts: &[(f32, f32)]) -> Vec<f32> {
        (0..window_len(rate))
            .map(|i| {
                let t = i as f32 / rate as f32;
                parts
                    .iter()
                    .map(|(harmonic, amplitude)| amplitude * (TAU * hz * harmonic * t).sin())
                    .sum()
            })
            .collect()
    }

    fn assert_detects(hz: f32, rate: u32, parts: &[(f32, f32)]) {
        let found = detect(&tone(hz, rate, parts), rate)
            .unwrap_or_else(|| panic!("nothing found for {hz} Hz at {rate}"));
        let cents = 1200.0 * (found / hz).log2();
        assert!(cents.abs() < 20.0, "{hz} Hz at {rate}: got {found}");
    }

    #[test]
    fn finds_sine_tones_across_the_singing_range() {
        for rate in [16_000, 44_100, 48_000, 96_000] {
            for hz in [70.0, 110.0, 220.0, 440.0, 880.0, 1046.5] {
                assert_detects(hz, rate, &[(1.0, 0.5)]);
            }
        }
    }

    #[test]
    fn strong_overtones_do_not_cause_octave_errors() {
        assert_detects(196.0, 48_000, &[(1.0, 0.2), (2.0, 0.4), (3.0, 0.2)]);
    }

    #[test]
    fn silence_and_noise_have_no_pitch() {
        assert_eq!(detect(&vec![0.0; 2048], 48_000), None);
        assert_eq!(detect(&tone(440.0, 48_000, &[(1.0, 0.001)]), 48_000), None);
        let mut state = 1u32;
        let noise: Vec<f32> = (0..2048)
            .map(|_| {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (state >> 16) as f32 / 65_536.0 - 0.5
            })
            .collect();
        assert_eq!(detect(&noise, 48_000), None);
    }

    #[test]
    fn converts_to_midi_numbers() {
        assert_eq!(hz_to_midi(440.0), 69.0);
        assert!((hz_to_midi(261.63) - 60.0).abs() < 0.01);
    }
}
