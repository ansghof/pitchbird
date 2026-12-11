//! Turns a MIDI file into a melody one voice can sing: one part, one note at a
//! time, at a manageable speed.

use std::collections::BTreeMap;

use midly::{MetaMessage, MidiMessage, Smf, Timing, TrackEventKind};

/// MIDI channel 10 (counted from zero) is reserved for drums.
const DRUM_CHANNEL: u8 = 9;
/// Notes starting this close together count as a chord.
const CHORD_SECONDS: f64 = 0.03;
/// Songs are slowed down until all but their fastest notes are this far apart.
const COMFORTABLE_GAP: f64 = 0.3;
const MAX_SLOWDOWN: f64 = 4.0;
/// Notes closer than this would overlap on screen; the later one is dropped.
const MIN_GAP: f64 = 0.2;
/// Track names that give away the melody.
const MELODY_NAMES: [&str; 6] = ["melod", "vocal", "voice", "gesang", "lead", "sing"];

/// A note of the melody: its pitch, when it starts (in seconds after the first
/// note) and how long it is written (in quarter notes).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MelodyNote {
    pub midi: u8,
    pub seconds: f32,
    pub beats: f32,
}

/// The tune of a file and its beat.
#[derive(Debug)]
pub struct Melody {
    pub notes: Vec<MelodyNote>,
    /// When each quarter note starts, in seconds after the first note (so the
    /// ones before it are negative).
    pub beats: Vec<f32>,
    pub rests: Vec<Rest>,
    /// The syllable sung on each note; empty where the file has none.
    pub lyrics: Vec<String>,
    /// Whether the file's key is written with flats.
    pub flats: bool,
}

/// A silence in the melody: when it starts, in seconds after the first note,
/// and which rest it is written as (its length in quarter notes).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rest {
    pub seconds: f32,
    pub beats: f32,
}

/// The rests there are, longest first: whole down to sixteenth.
const REST_VALUES: [f32; 5] = [4.0, 2.0, 1.0, 0.5, 0.25];
/// Silences shorter than this, in quarter notes, are just articulation.
const SHORTEST_REST: f32 = 0.24;
/// So are those shorter than this part of the note before: players release
/// long notes a bit early.
const RELEASE: f32 = 0.15;

/// Without a limit, a broken file could ask for billions of beats.
const MAX_BEATS: u64 = 20_000;

/// A note as it stands in the file.
struct RawNote {
    tick: u64,
    key: u8,
    /// Zero until the note has ended.
    ticks: u64,
}

/// The notes of one channel in one track.
#[derive(Default)]
struct Part {
    notes: Vec<RawNote>,
    named_melody: bool,
}

impl Part {
    fn average_pitch(&self) -> f64 {
        let sum: f64 = self.notes.iter().map(|n| f64::from(n.key)).sum();
        sum / self.notes.len() as f64
    }
}

pub fn melody(bytes: &[u8]) -> Result<Melody, String> {
    let file = Smf::parse(bytes).map_err(|e| format!("keine gültige MIDI-Datei ({e})"))?;

    let mut parts: BTreeMap<(usize, u8), Part> = BTreeMap::new();
    // Tempo changes as tick -> microseconds per quarter note.
    let mut tempos = BTreeMap::new();
    // Karaoke files carry their words as tick -> syllable.
    let mut words = BTreeMap::new();
    let mut flats = false;
    for (index, track) in file.tracks.iter().enumerate() {
        let mut tick = 0u64;
        let mut named_melody = false;
        for event in track {
            tick += u64::from(event.delta.as_int());
            match event.kind {
                TrackEventKind::Meta(MetaMessage::Tempo(tempo)) => {
                    tempos.insert(tick, tempo.as_int());
                }
                TrackEventKind::Meta(MetaMessage::Lyric(text)) => {
                    words.insert(tick, String::from_utf8_lossy(text).trim().to_string());
                }
                // The number of sharps in the key; negative means flats.
                TrackEventKind::Meta(MetaMessage::KeySignature(sharps, _)) => {
                    flats = sharps < 0;
                }
                TrackEventKind::Meta(MetaMessage::TrackName(name)) => {
                    let name = String::from_utf8_lossy(name).to_lowercase();
                    named_melody = MELODY_NAMES.iter().any(|m| name.contains(m));
                }
                TrackEventKind::Midi {
                    channel,
                    message: MidiMessage::NoteOn { key, vel },
                } if vel.as_int() > 0 && channel.as_int() != DRUM_CHANNEL => {
                    let part = parts.entry((index, channel.as_int())).or_default();
                    part.named_melody = named_melody;
                    part.notes.push(RawNote {
                        tick,
                        key: key.as_int(),
                        ticks: 0,
                    });
                }
                // A note ends with "note off", or "note on" at velocity zero.
                TrackEventKind::Midi {
                    channel,
                    message: MidiMessage::NoteOff { key, .. } | MidiMessage::NoteOn { key, .. },
                } => {
                    if let Some(part) = parts.get_mut(&(index, channel.as_int()))
                        && let Some(note) = part
                            .notes
                            .iter_mut()
                            .rev()
                            .find(|n| n.key == key.as_int() && n.ticks == 0)
                    {
                        note.ticks = tick - note.tick;
                    }
                }
                _ => {}
            }
        }
    }

    let part = pick_melody(parts.into_values().collect()).ok_or("die Datei enthält keine Noten")?;
    let timing = file.header.timing;
    let last_tick = part.notes.iter().map(|n| n.tick).max().unwrap_or(0);
    let silences = match timing {
        Timing::Metrical(per_quarter) => silences(&part.notes, per_quarter.as_int().max(1)),
        // Without beats there are no note values to write.
        Timing::Timecode(..) => Vec::new(),
    };
    let mut notes: Vec<(f64, u8, f32)> = part
        .notes
        .iter()
        .map(|note| {
            let beats = match timing {
                _ if note.ticks == 0 => 1.0,
                Timing::Metrical(per_quarter) => {
                    note.ticks as f32 / f32::from(per_quarter.as_int().max(1))
                }
                // No beats in this format; assume 120 per minute.
                Timing::Timecode(..) => 2.0 * seconds_at(note.ticks, timing, &tempos) as f32,
            };
            (seconds_at(note.tick, timing, &tempos), note.key, beats)
        })
        .collect();
    // By time, and the highest note of a chord first.
    notes.sort_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)));
    let (notes_sung, start, slowdown) = singable(&notes);

    // The beat follows the file's tempo changes, and slows down with the notes.
    let beat_seconds = |beat: u64| match timing {
        Timing::Metrical(per_quarter) => seconds_at(
            beat * u64::from(per_quarter.as_int().max(1)),
            timing,
            &tempos,
        ),
        Timing::Timecode(..) => beat as f64 / 2.0,
    };
    let end = seconds_at(last_tick, timing, &tempos);
    let mut beats = Vec::new();
    for beat in 0..MAX_BEATS {
        let at = beat_seconds(beat);
        beats.push(((at - start) * slowdown) as f32);
        // A few beats beyond the last note.
        if at > end + 2.0 {
            break;
        }
    }
    // Each syllable goes to the note that starts with it.
    let mut lyrics = vec![String::new(); notes_sung.len()];
    for (tick, syllable) in words {
        let at = ((seconds_at(tick, timing, &tempos) - start) * slowdown) as f32;
        let nearest = notes_sung
            .iter()
            .position(|note| (note.seconds - at).abs() < 0.05);
        if let Some(index) = nearest {
            lyrics[index] += &syllable;
        }
    }
    let rests = silences
        .into_iter()
        .map(|(tick, length)| Rest {
            seconds: ((seconds_at(tick, timing, &tempos) - start) * slowdown) as f32,
            beats: length,
        })
        .collect();
    Ok(Melody {
        notes: notes_sung,
        beats,
        rests,
        lyrics,
        flats,
    })
}

/// Where no note of the part sounds, as `(tick, rest value)`. A long silence
/// becomes several rests in a row.
fn silences(notes: &[RawNote], per_quarter: u16) -> Vec<(u64, f32)> {
    let per_quarter = f32::from(per_quarter);
    let mut spans: Vec<(u64, u64)> = notes
        .iter()
        .map(|note| {
            // A note without an end is taken to be a quarter.
            let ticks = if note.ticks == 0 {
                per_quarter as u64
            } else {
                note.ticks
            };
            (note.tick, note.tick + ticks)
        })
        .collect();
    spans.sort_unstable();

    let mut rests = Vec::new();
    // The end of what has sounded so far, and the length of the note there.
    let (mut end, mut last_length) = (u64::MAX, 0.0);
    for (from, to) in spans {
        if from > end {
            let gap = (from - end) as f32 / per_quarter;
            if gap >= SHORTEST_REST.max(RELEASE * last_length) {
                let (mut tick, mut left) = (end, gap);
                for value in REST_VALUES {
                    // A little short still counts.
                    while left >= value * 0.9 && rests.len() < MAX_BEATS as usize {
                        rests.push((tick, value));
                        tick += (value * per_quarter) as u64;
                        left -= value;
                    }
                }
            }
        }
        if end == u64::MAX || to > end {
            end = to;
            last_length = (to - from) as f32 / per_quarter;
        }
    }
    rests
}

/// A part named like a melody wins. Otherwise it is the highest of the parts
/// that have a reasonable number of notes.
fn pick_melody(mut parts: Vec<Part>) -> Option<Part> {
    if parts.iter().any(|p| p.named_melody) {
        parts.retain(|p| p.named_melody);
        return parts.into_iter().max_by_key(|p| p.notes.len());
    }
    let most = parts.iter().map(|p| p.notes.len()).max()?;
    parts.retain(|p| p.notes.len() * 4 >= most);
    parts
        .into_iter()
        .max_by(|a, b| a.average_pitch().total_cmp(&b.average_pitch()))
}

fn seconds_at(tick: u64, timing: Timing, tempos: &BTreeMap<u64, u32>) -> f64 {
    match timing {
        Timing::Metrical(per_quarter) => {
            let per_quarter = f64::from(per_quarter.as_int().max(1));
            // 120 beats per minute until the file says otherwise.
            let (mut since, mut tempo, mut seconds) = (0, 500_000, 0.0);
            for (&at, &next) in tempos.range(..tick) {
                seconds += (at - since) as f64 * f64::from(tempo) / per_quarter / 1e6;
                (since, tempo) = (at, next);
            }
            seconds + (tick - since) as f64 * f64::from(tempo) / per_quarter / 1e6
        }
        Timing::Timecode(fps, per_frame) => {
            tick as f64 / (f64::from(fps.as_f32()) * f64::from(per_frame.max(1)))
        }
    }
}

/// Reduces sorted `(seconds, pitch, beats)` notes to one note at a time, slowed down
/// if the song is too fast to sing along. Also returns when the first note
/// starts in the file and by how much the song was slowed down.
fn singable(notes: &[(f64, u8, f32)]) -> (Vec<MelodyNote>, f64, f64) {
    let mut single: Vec<(f64, u8, f32)> = Vec::new();
    for &(time, key, beats) in notes {
        if single
            .last()
            .is_none_or(|last| time - last.0 > CHORD_SECONDS)
        {
            single.push((time, key, beats));
        }
    }
    let Some(&(start, ..)) = single.first() else {
        return (Vec::new(), 0.0, 1.0);
    };

    let mut gaps: Vec<f64> = single.windows(2).map(|p| p[1].0 - p[0].0).collect();
    gaps.sort_by(f64::total_cmp);
    let slowdown = gaps
        .get(gaps.len() / 10)
        .map_or(1.0, |gap| (COMFORTABLE_GAP / gap).clamp(1.0, MAX_SLOWDOWN));

    let mut result: Vec<MelodyNote> = Vec::new();
    for (time, midi, beats) in single {
        let seconds = ((time - start) * slowdown) as f32;
        // A little slack for rounding.
        if result
            .last()
            .is_none_or(|last| f64::from(seconds - last.seconds) >= MIN_GAP - 0.001)
        {
            result.push(MelodyNote {
                midi,
                seconds,
                beats,
            });
        }
    }
    (result, start, slowdown)
}

#[cfg(test)]
mod tests {
    use super::*;
    use midly::{Format, Header, TrackEvent};

    const TICKS: u16 = 480;

    fn event(delta: u32, kind: TrackEventKind<'static>) -> TrackEvent<'static> {
        TrackEvent {
            delta: delta.into(),
            kind,
        }
    }

    fn note_on(delta: u32, channel: u8, key: u8) -> TrackEvent<'static> {
        event(
            delta,
            TrackEventKind::Midi {
                channel: channel.into(),
                message: MidiMessage::NoteOn {
                    key: key.into(),
                    vel: 90.into(),
                },
            },
        )
    }

    fn file(tracks: Vec<Vec<TrackEvent<'static>>>) -> Vec<u8> {
        let header = Header::new(Format::Parallel, Timing::Metrical(TICKS.into()));
        let mut bytes = Vec::new();
        Smf { header, tracks }.write_std(&mut bytes).unwrap();
        bytes
    }

    fn pitches(notes: &[MelodyNote]) -> Vec<u8> {
        notes.iter().map(|n| n.midi).collect()
    }

    #[test]
    fn beats_follow_the_tempo() {
        let slow = TrackEventKind::Meta(MetaMessage::Tempo(1_000_000.into()));
        // The first note comes one beat into the file.
        let track = vec![note_on(480, 0, 60), event(0, slow), note_on(960, 0, 62)];
        let beats = melody(&file(vec![track])).unwrap().beats;
        assert_eq!(beats[..4], [-0.5, 0.0, 1.0, 2.0]);
    }

    #[test]
    fn reads_karaoke_lyrics() {
        let word = |text: &'static [u8]| TrackEventKind::Meta(MetaMessage::Lyric(text));
        let track = vec![
            event(0, word(b"Hal-")),
            note_on(0, 0, 60),
            event(480, word(b"lo ")),
            note_on(0, 0, 62),
            note_on(480, 0, 64),
        ];
        let lyrics = melody(&file(vec![track])).unwrap().lyrics;
        assert_eq!(lyrics, ["Hal-", "lo", ""]);
    }

    #[test]
    fn follows_tempo_changes() {
        let slow = TrackEventKind::Meta(MetaMessage::Tempo(1_000_000.into()));
        let bytes = file(vec![vec![
            note_on(0, 0, 60),
            note_on(480, 0, 62), // one beat at 120 bpm: 0.5 s
            event(0, slow),
            note_on(480, 0, 64), // one beat at 60 bpm: 1 s
        ]]);
        let times: Vec<f32> = melody(&bytes)
            .unwrap()
            .notes
            .iter()
            .map(|n| n.seconds)
            .collect();
        assert_eq!(times, [0.0, 0.5, 1.5]);
    }

    #[test]
    fn takes_the_upper_part_and_ignores_drums() {
        let bass = vec![note_on(0, 0, 36), note_on(480, 0, 38)];
        let tune = vec![note_on(0, 1, 72), note_on(480, 1, 74)];
        let drums = vec![note_on(0, DRUM_CHANNEL, 81), note_on(480, DRUM_CHANNEL, 81)];
        let notes = melody(&file(vec![bass, tune, drums])).unwrap().notes;
        assert_eq!(pitches(&notes), [72, 74]);
    }

    #[test]
    fn a_track_named_melody_wins() {
        let name = TrackEventKind::Meta(MetaMessage::TrackName(b"Melody"));
        let high = vec![note_on(0, 0, 90)];
        let named = vec![event(0, name), note_on(0, 1, 60)];
        let notes = melody(&file(vec![high, named])).unwrap().notes;
        assert_eq!(pitches(&notes), [60]);
    }

    #[test]
    fn keeps_only_the_top_note_of_a_chord() {
        let chord = vec![
            note_on(0, 0, 60),
            note_on(0, 0, 67),
            note_on(0, 0, 64),
            note_on(480, 0, 65),
        ];
        assert_eq!(
            pitches(&melody(&file(vec![chord])).unwrap().notes),
            [67, 65]
        );
    }

    #[test]
    fn slows_down_fast_songs() {
        // Sixteenth notes at 120 bpm are 0.125 s apart.
        let fast = (0..8).map(|i| note_on(120, 0, 60 + i)).collect();
        let notes = melody(&file(vec![fast])).unwrap().notes;
        assert_eq!(notes.len(), 8);
        assert!((notes[1].seconds - COMFORTABLE_GAP as f32).abs() < 0.001);
    }

    #[test]
    fn reads_note_lengths() {
        let off = |delta, key: u8| {
            event(
                delta,
                TrackEventKind::Midi {
                    channel: 0.into(),
                    message: MidiMessage::NoteOff {
                        key: key.into(),
                        vel: 0.into(),
                    },
                },
            )
        };
        let track = vec![
            note_on(0, 0, 60),
            off(960, 60),
            note_on(0, 0, 62),
            off(240, 62),
        ];
        let notes = melody(&file(vec![track])).unwrap().notes;
        let beats: Vec<f32> = notes.iter().map(|n| n.beats).collect();
        assert_eq!(beats, [2.0, 0.5]);
    }

    #[test]
    fn silences_become_rests() {
        let note = |tick, ticks| RawNote {
            tick,
            key: 60,
            ticks,
        };
        let q = u64::from(TICKS);
        let notes = [
            note(0, q),
            note(2 * q, q),          // after a quarter rest
            note(3 * q, q * 9 / 10), // released early: no rest
            note(4 * q, q / 2),
            note(11 * q + q / 2, q), // after seven beats
        ];
        let values: Vec<f32> = silences(&notes, TICKS).iter().map(|r| r.1).collect();
        assert_eq!(values, [1.0, 4.0, 2.0, 1.0]);
        assert_eq!(silences(&notes, TICKS)[0].0, q);
    }

    #[test]
    fn rejects_other_files_and_empty_songs() {
        assert!(melody(b"not a midi file").is_err());
        assert!(melody(&file(vec![vec![]])).is_err());
    }

    #[test]
    fn reads_the_example_song() {
        let notes = melody(include_bytes!("../songs/bruder-jakob.mid"))
            .unwrap()
            .notes;
        assert_eq!(notes.len(), 32);
        assert_eq!(pitches(&notes[..4]), [60, 62, 64, 60]);
    }
}
