//! The song being played: one of the built-in songs, or one loaded from a
//! MIDI file.

use std::path::Path;

use bevy::prelude::*;

use crate::midi::{self, MelodyNote};
use crate::songs::{self, BuiltIn};
use crate::voice::VoiceRange;

/// Time before the first note reaches the bird.
const LEAD_IN: f32 = 4.0;
/// Lowest and highest note that can be shown: the bird's flight span.
const LOWEST_SHOWN: u8 = 59;
const HIGHEST_SHOWN: u8 = 83;
/// Loaded songs are moved by octaves to sit around this note.
const STAFF_MIDDLE: f32 = 69.0;

/// A note of the level and the second at which it reaches the bird.
#[derive(Debug, Clone, Copy)]
pub struct LevelNote {
    pub midi: u8,
    pub time: f32,
    /// Length in quarter notes, which decides how it is drawn.
    pub beats: f32,
}

#[derive(Resource, Debug, Clone)]
pub struct Song {
    pub title: String,
    pub notes: Vec<LevelNote>,
}

impl Default for Song {
    fn default() -> Self {
        Self::built_in(&songs::ALL[0])
    }
}

impl Song {
    pub fn built_in(song: &BuiltIn) -> Self {
        let mut time = LEAD_IN;
        let notes = song
            .notes
            .iter()
            .map(|&(midi, beats)| {
                let note = LevelNote { midi, time, beats };
                time += beats * song.seconds_per_beat;
                note
            })
            .collect();
        Self {
            title: song.title.to_string(),
            notes,
        }
    }

    /// Loads a MIDI file; its name becomes the title.
    pub fn load(path: &Path) -> Result<Self, String> {
        let bytes = std::fs::read(path).map_err(|e| format!("Datei nicht lesbar ({e})"))?;
        let title = path.file_stem().unwrap_or_default().to_string_lossy();
        Ok(Self::from_melody(
            title.into_owned(),
            &midi::melody(&bytes)?,
        ))
    }

    fn from_melody(title: String, melody: &[MelodyNote]) -> Self {
        let (lowest, highest) = extremes(melody.iter().map(|n| n.midi));
        let middle = (f32::from(lowest) + f32::from(highest)) / 2.0;
        let octaves = ((STAFF_MIDDLE - middle) / 12.0).round() as i16 * 12;
        let notes = melody
            .iter()
            .map(|note| LevelNote {
                midi: fold(i16::from(note.midi) + octaves),
                time: LEAD_IN + note.seconds,
                beats: note.beats,
            })
            .collect();
        Self { title, notes }
    }

    /// How many semitones the player sings above (or below, if negative) the
    /// written notes, so that the song sits in the middle of their voice.
    pub fn transpose(&self, range: &VoiceRange) -> f32 {
        let (lowest, highest) = extremes(self.notes.iter().map(|n| n.midi));
        let song_middle = (f32::from(lowest) + f32::from(highest)) / 2.0;
        ((range.low + range.high) / 2.0 - song_middle).round()
    }
}

fn extremes(notes: impl Iterator<Item = u8> + Clone) -> (u8, u8) {
    let lowest = notes.clone().min().unwrap_or(60);
    (lowest, notes.max().unwrap_or(60))
}

/// Moves a note by octaves until it can be shown.
fn fold(mut midi: i16) -> u8 {
    while midi < i16::from(LOWEST_SHOWN) {
        midi += 12;
    }
    while midi > i16::from(HIGHEST_SHOWN) {
        midi -= 12;
    }
    midi as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_in_songs_can_be_shown_and_sung() {
        for built_in in songs::ALL {
            let song = Song::built_in(built_in);
            let title = &song.title;
            assert_eq!(song.notes[0].time, LEAD_IN);
            assert!(
                song.notes.windows(2).all(|p| p[1].time - p[0].time > 0.2),
                "{title}: notes too close together"
            );
            // An octave and a half is the most we ask of a voice.
            let (lowest, highest) = extremes(song.notes.iter().map(|n| n.midi));
            assert!(highest - lowest <= 18, "{title}: range too wide");
            for note in &song.notes {
                assert!(
                    (LOWEST_SHOWN..=HIGHEST_SHOWN).contains(&note.midi),
                    "{title}: {} cannot be shown",
                    note.midi
                );
            }
        }
    }

    #[test]
    fn songs_are_transposed_into_the_voice() {
        let song = Song::default();
        for (low, high) in [(40.0, 55.0), (60.0, 79.0), (72.0, 84.0)] {
            let shift = song.transpose(&VoiceRange { low, high });
            for note in &song.notes {
                let sung = f32::from(note.midi) + shift;
                assert!((low..=high).contains(&sung), "{sung} outside {low}..{high}");
            }
        }
    }

    #[test]
    fn loaded_songs_are_moved_onto_the_staff() {
        let melody = |keys: &[u8]| -> Vec<MelodyNote> {
            keys.iter()
                .map(|&midi| MelodyNote {
                    midi,
                    seconds: 0.0,
                    beats: 1.0,
                })
                .collect()
        };
        let low = Song::from_melody(String::new(), &melody(&[36, 40, 43]));
        let shown: Vec<u8> = low.notes.iter().map(|n| n.midi).collect();
        assert_eq!(shown, [72, 76, 79].map(|n| n - 12));

        // Wider than the staff: the outliers move by octaves.
        let wide = Song::from_melody(String::new(), &melody(&[40, 69, 100]));
        assert!(
            wide.notes
                .iter()
                .all(|n| (LOWEST_SHOWN..=HIGHEST_SHOWN).contains(&n.midi))
        );
    }
}
