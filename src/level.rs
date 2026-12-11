//! The song being played: one of the built-in songs, or one loaded from a
//! MIDI file.

use std::path::Path;

use bevy::prelude::*;

use crate::calibration::spelled_note_name;
use crate::midi::{self, Melody};
use crate::songs::{self, BuiltIn};
use crate::voice::VoiceRange;

/// Time before the first note reaches the bird.
const LEAD_IN: f32 = 4.0;
/// Lowest and highest note that can be shown: the bird's flight span.
const LOWEST_SHOWN: u8 = 59;
const HIGHEST_SHOWN: u8 = 83;
/// Loaded songs are moved by octaves to sit around this note.
const STAFF_MIDDLE: f32 = 69.0;

/// A calibrated voice reaches this much beyond its two notes, in semitones.
const RANGE_SLACK: f32 = 0.5;

/// How a song is moved into the player's voice.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transposition {
    /// Semitones the player sings above (or below, if negative) the written
    /// notes.
    pub semitones: f32,
    /// Whether the whole song lies within the voice.
    fits: bool,
    /// The song's first note, to explain a shift with.
    first: u8,
    flats: bool,
}

impl Transposition {
    /// What to tell the player, unless they can simply sing the notes as
    /// written, give or take whole octaves.
    pub fn notice(&self) -> Option<String> {
        let note_name = |midi| spelled_note_name(midi, self.flats);
        let shifted = (self.semitones % 12.0 != 0.0).then(|| {
            let written = f32::from(self.first);
            format!(
                "Wo {} steht, singst du {}.",
                note_name(written),
                note_name(written + self.semitones)
            )
        });
        let problem = if self.fits {
            "Das Lied passt so nicht in deine Stimme und wurde verschoben."
        } else {
            "Das Lied ist größer als dein Stimmumfang, einige Töne werden schwierig."
        };
        match shifted {
            Some(shifted) => Some(format!("{problem}\n{shifted}")),
            None => (!self.fits).then(|| problem.to_string()),
        }
    }
}

/// A note of the level and the second at which it reaches the bird.
#[derive(Debug, Clone, Copy)]
pub struct LevelNote {
    pub midi: u8,
    pub time: f32,
    /// Length in quarter notes, which decides how it is drawn.
    pub beats: f32,
}

/// A rest and the second at which it passes the bird.
#[derive(Debug, Clone, Copy)]
pub struct LevelRest {
    pub time: f32,
    /// Length in quarter notes.
    pub beats: f32,
}

#[derive(Resource, Debug, Clone)]
pub struct Song {
    pub title: String,
    /// Whether black keys are written as flats.
    pub flats: bool,
    pub notes: Vec<LevelNote>,
    pub rests: Vec<LevelRest>,
    /// The words of each verse, one syllable per note. Empty without lyrics.
    pub verses: Vec<Vec<String>>,
    /// When each beat falls, from the count-in to the end.
    beats: Vec<f32>,
}

impl Default for Song {
    fn default() -> Self {
        Self::built_in(&songs::ALL[0])
    }
}

impl Song {
    pub fn built_in(song: &BuiltIn) -> Self {
        let mut time = LEAD_IN;
        let (mut notes, mut rests) = (Vec::new(), Vec::new());
        for &(midi, beats) in song.notes {
            if midi == songs::REST {
                rests.push(LevelRest { time, beats });
            } else {
                notes.push(LevelNote { midi, time, beats });
            }
            time += beats * song.seconds_per_beat;
        }
        // Up to where the last note ends.
        let count = ((time - LEAD_IN) / song.seconds_per_beat).ceil() as u32;
        let beats = (0..=count)
            .map(|beat| LEAD_IN + beat as f32 * song.seconds_per_beat)
            .collect();
        Self {
            title: song.title.to_string(),
            flats: song.flats,
            notes,
            rests,
            verses: song.verses.iter().map(|v| songs::syllables(v)).collect(),
            beats: with_count_in(beats),
        }
    }

    /// How many verses there are to sing; a song without words has one.
    pub fn verse_count(&self) -> usize {
        self.verses.len().max(1)
    }

    /// The number of the beat at `time`, and how far into it we are (0 to 1).
    pub fn beat_at(&self, time: f32) -> Option<(usize, f32)> {
        let next = self.beats.partition_point(|&beat| beat <= time);
        let (from, to) = (self.beats.get(next.checked_sub(1)?)?, self.beats.get(next)?);
        Some((next - 1, (time - from) / (to - from)))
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

    fn from_melody(title: String, melody: &Melody) -> Self {
        let (lowest, highest) = extremes(melody.notes.iter().map(|n| n.midi));
        let middle = (f32::from(lowest) + f32::from(highest)) / 2.0;
        let octaves = ((STAFF_MIDDLE - middle) / 12.0).round() as i16 * 12;
        let notes = melody
            .notes
            .iter()
            .map(|note| LevelNote {
                midi: fold(i16::from(note.midi) + octaves),
                time: LEAD_IN + note.seconds,
                beats: note.beats,
            })
            .collect();
        let beats = melody
            .beats
            .iter()
            .map(|beat| LEAD_IN + beat)
            .filter(|&beat| beat >= 0.0)
            .collect();
        let rests = melody
            .rests
            .iter()
            .map(|rest| LevelRest {
                time: LEAD_IN + rest.seconds,
                beats: rest.beats,
            })
            .collect();
        Self {
            title,
            flats: melody.flats,
            notes,
            rests,
            verses: if melody.lyrics.iter().all(String::is_empty) {
                Vec::new()
            } else {
                vec![melody.lyrics.clone()]
            },
            beats: with_count_in(beats),
        }
    }

    /// Moves the song by whole octaves, so that a written C is sung as a C. If
    /// no octave fits the voice, it is centred in the voice instead.
    pub fn transpose(&self, range: &VoiceRange) -> Transposition {
        let (lowest, highest) = extremes(self.notes.iter().map(|n| n.midi));
        let (lowest, highest) = (f32::from(lowest), f32::from(highest));
        let centred = (range.low + range.high) / 2.0 - (lowest + highest) / 2.0;
        let fits = |shift: f32| {
            lowest + shift >= range.low - RANGE_SLACK && highest + shift <= range.high + RANGE_SLACK
        };
        // If any octave fits, the one closest to the centre does.
        let octaves = (centred / 12.0).round() * 12.0;
        let semitones = if fits(octaves) {
            octaves
        } else {
            centred.round()
        };
        Transposition {
            semitones,
            fits: fits(semitones),
            first: self.notes.first().map_or(60, |n| n.midi),
            flats: self.flats,
        }
    }
}

/// Adds beats before the first one, back to the start of the level.
fn with_count_in(mut beats: Vec<f32>) -> Vec<f32> {
    if let &[first, second, ..] = beats.as_slice() {
        let length = second - first;
        if length > 0.0 {
            let earlier = ((first + 0.001) / length).floor() as u32;
            let count_in = (1..=earlier)
                .rev()
                .map(|beat| (first - beat as f32 * length).max(0.0));
            beats.splice(0..0, count_in);
        }
    }
    beats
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
    use crate::midi::MelodyNote;

    #[test]
    fn beats_start_with_a_count_in_and_land_on_notes() {
        for built_in in songs::ALL {
            let song = Song::built_in(built_in);
            let (beat, phase) = song.beat_at(LEAD_IN + 0.001).unwrap();
            assert!(phase < 0.01, "{}: {phase}", song.title);
            assert!(beat >= 4, "{}: count-in of {beat} beats", song.title);
            let last = song.notes[song.notes.len() - 1].time;
            assert!(song.beat_at(last).is_some(), "{}", song.title);
        }
    }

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

    /// A song from C to G.
    fn fifth() -> Song {
        let notes = [60, 64, 67].map(|midi| LevelNote {
            midi,
            time: 0.0,
            beats: 1.0,
        });
        Song {
            title: String::new(),
            flats: false,
            notes: notes.to_vec(),
            rests: Vec::new(),
            verses: Vec::new(),
            beats: Vec::new(),
        }
    }

    #[test]
    fn songs_move_by_whole_octaves_if_that_fits_the_voice() {
        for (low, high, expected) in [(60.0, 76.0, 0.0), (45.0, 57.0, -12.0), (71.8, 84.0, 12.0)] {
            let moved = fifth().transpose(&VoiceRange { low, high });
            assert_eq!(moved.semitones, expected);
            assert_eq!(moved.notice(), None);
        }
    }

    #[test]
    fn otherwise_they_are_shifted_into_the_voice_with_a_notice() {
        // F to D holds no C to G in any octave.
        let moved = fifth().transpose(&VoiceRange {
            low: 53.0,
            high: 62.0,
        });
        assert_eq!(moved.semitones, -6.0);
        assert!(moved.fits);
        let notice = moved.notice().unwrap_or_default();
        assert!(notice.contains("Wo C4 steht, singst du Fis3"), "{notice}");
    }

    #[test]
    fn songs_wider_than_the_voice_say_so() {
        let moved = fifth().transpose(&VoiceRange {
            low: 60.0,
            high: 64.0,
        });
        assert!(!moved.fits);
        assert!(moved.notice().is_some_and(|n| n.contains("größer")));
    }

    #[test]
    fn loaded_songs_are_moved_onto_the_staff() {
        let melody = |keys: &[u8]| Melody {
            notes: keys
                .iter()
                .map(|&midi| MelodyNote {
                    midi,
                    seconds: 0.0,
                    beats: 1.0,
                })
                .collect(),
            beats: Vec::new(),
            rests: Vec::new(),
            lyrics: Vec::new(),
            flats: false,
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
