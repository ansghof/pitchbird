//! How well a note was sung: points for how close the pitch was, and combos
//! for several notes in tune in a row.

use crate::tuner::IN_TUNE;

/// Further off than this, in semitones, the note is missed.
const MISS: f32 = 2.0;
/// Fewer measurements than this are a click or a cough, not a sung note.
const FEWEST_SAMPLES: usize = 4;
/// `(semitones off, points)`: full points close to the note, falling steeply.
/// In between, points change evenly.
const CURVE: [(f32, f32); 4] = [(0.1, 100.0), (IN_TUNE, 60.0), (1.0, 20.0), (MISS, 5.0)];

/// The judgement on a note that was hit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Verdict {
    /// Before the combo multiplier.
    pub points: u32,
    pub word: &'static str,
    /// Within the green zone of the tuner, which keeps a combo going.
    pub in_tune: bool,
}

/// Judges a note from how many semitones off the voice was, measured while the
/// note passed. Only the better half counts, so that sliding into the note or
/// on to the next one costs nothing.
pub fn judge(errors: &[f32]) -> Option<Verdict> {
    if errors.len() < FEWEST_SAMPLES {
        return None;
    }
    let mut sorted = errors.to_vec();
    sorted.sort_by(f32::total_cmp);
    let better = &sorted[..sorted.len().div_ceil(2)];
    let off = better.iter().sum::<f32>() / better.len() as f32;
    if off > MISS {
        return None;
    }
    let word = match off {
        d if d <= 0.15 => "Perfekt!",
        d if d <= 0.3 => "Super!",
        d if d <= IN_TUNE => "Gut",
        d if d <= 1.0 => "Knapp",
        _ => "Schief",
    };
    Some(Verdict {
        points: points(off),
        word,
        in_tune: off <= IN_TUNE,
    })
}

fn points(off: f32) -> u32 {
    let mut before = CURVE[0];
    if off <= before.0 {
        return before.1 as u32;
    }
    for after in CURVE {
        if off <= after.0 {
            let along = (off - before.0) / (after.0 - before.0);
            return (before.1 + along * (after.1 - before.1)).round() as u32;
        }
        before = after;
    }
    before.1 as u32
}

/// What points are multiplied by after `combo` notes in tune in a row.
pub fn multiplier(combo: u32) -> u32 {
    match combo {
        0..=2 => 1,
        3..=5 => 2,
        6..=9 => 3,
        _ => 4,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn steady(off: f32) -> Option<Verdict> {
        judge(&[off; 10])
    }

    #[test]
    fn closer_pitch_gives_more_points() {
        let points: Vec<u32> = [0.0, 0.25, 0.5, 0.75, 1.0, 1.5, 2.0]
            .iter()
            .map(|&off| steady(off).unwrap().points)
            .collect();
        assert_eq!(points[0], 100);
        assert!(points.windows(2).all(|p| p[0] > p[1]), "{points:?}");
        assert_eq!(steady(2.1), None);
    }

    #[test]
    fn in_tune_means_the_green_zone() {
        assert!(steady(IN_TUNE).unwrap().in_tune);
        assert!(!steady(IN_TUNE + 0.05).unwrap().in_tune);
    }

    #[test]
    fn sliding_into_a_note_costs_nothing() {
        let slide = [3.0, 2.0, 1.0, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        assert_eq!(judge(&slide).unwrap().points, 100);
    }

    #[test]
    fn passing_through_the_note_is_not_in_tune() {
        // A voice sweeping straight across the pitch.
        let sweep: Vec<f32> = (-10..=10).map(|i| (i as f32 * 0.3).abs()).collect();
        assert!(!judge(&sweep).is_some_and(|v| v.in_tune));
    }

    #[test]
    fn a_blip_is_not_a_note() {
        assert_eq!(judge(&[0.0; FEWEST_SAMPLES - 1]), None);
        assert_eq!(judge(&[]), None);
    }

    #[test]
    fn longer_combos_multiply_more() {
        assert_eq!([1, 3, 6, 10, 50].map(multiplier), [1, 2, 3, 4, 4]);
    }
}
