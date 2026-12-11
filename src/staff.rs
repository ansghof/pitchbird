//! Geometry of the five-line staff and the mapping from MIDI pitches to it.

/// Vertical distance between two adjacent staff lines, in world units.
pub const LINE_SPACING: f32 = 48.0;

/// Number of lines on the staff.
pub const LINE_COUNT: usize = 5;

/// Diatonic step of each pitch class within an octave (C=0, D=1, ... B=6).
/// Sharps share the step of the natural below them.
const DIATONIC_STEP: [i32; 12] = [0, 0, 1, 1, 2, 3, 3, 4, 4, 5, 5, 6];

/// Diatonic index of a MIDI note: 7 steps per octave, C-1 = 0.
pub fn diatonic_index(midi: u8) -> i32 {
    let midi = i32::from(midi);
    (midi / 12) * 7 + DIATONIC_STEP[(midi % 12) as usize]
}

/// Diatonic index of the bottom line of a treble staff (E4, MIDI 64).
pub fn bottom_line_index() -> i32 {
    diatonic_index(64)
}

/// Y position of a staff line, counted from the bottom (0..LINE_COUNT).
pub fn line_y(line: usize) -> f32 {
    (line as f32 - (LINE_COUNT as f32 - 1.0) / 2.0) * LINE_SPACING
}

/// Y position of a note head for the given MIDI pitch on a treble staff.
/// Each diatonic step moves half a line spacing; notes outside the staff
/// simply continue above or below it (ledger lines are drawn separately).
pub fn note_y(midi: u8) -> f32 {
    let steps_from_bottom = diatonic_index(midi) - bottom_line_index();
    line_y(0) + steps_from_bottom as f32 * LINE_SPACING / 2.0
}

/// Like [`note_y`] for a fractional pitch, moving smoothly between the natural
/// notes, so that a voice slightly off a note lands slightly off its position.
pub fn pitch_y(midi: f32) -> f32 {
    // Pitch classes of the naturals, plus the next C.
    const NATURALS: [f32; 8] = [0.0, 2.0, 4.0, 5.0, 7.0, 9.0, 11.0, 12.0];
    let midi = midi.clamp(0.0, 127.0);
    let octave = (midi / 12.0).floor();
    let class = midi - octave * 12.0;
    let step = NATURALS
        .iter()
        .rposition(|&n| n <= class)
        .unwrap_or(0)
        .min(6);
    let fraction = (class - NATURALS[step]) / (NATURALS[step + 1] - NATURALS[step]);
    let index = octave * 7.0 + step as f32 + fraction;
    line_y(0) + (index - bottom_line_index() as f32) * LINE_SPACING / 2.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn treble_lines_are_e_g_b_d_f() {
        for (line, midi) in [64u8, 67, 71, 74, 77].into_iter().enumerate() {
            assert_eq!(note_y(midi), line_y(line), "line {line}");
        }
    }

    #[test]
    fn sharps_sit_on_the_natural_below() {
        assert_eq!(note_y(61), note_y(60)); // C#4 on C4
        assert_eq!(note_y(66), note_y(65)); // F#4 on F4
    }

    #[test]
    fn pitch_positions_agree_with_notes_and_interpolate() {
        for midi in [60u8, 62, 64, 65, 71, 72] {
            assert_eq!(pitch_y(f32::from(midi)), note_y(midi));
        }
        assert_eq!(pitch_y(61.0), (note_y(60) + note_y(62)) / 2.0);
        assert_eq!(pitch_y(71.5), (note_y(71) + note_y(72)) / 2.0);
    }

    #[test]
    fn middle_c_is_one_ledger_line_below() {
        assert_eq!(note_y(60), line_y(0) - LINE_SPACING);
    }
}
