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

pub fn melody(bytes: &[u8]) -> Result<Vec<MelodyNote>, String> {
    let file = Smf::parse(bytes).map_err(|e| format!("keine gültige MIDI-Datei ({e})"))?;

    let mut parts: BTreeMap<(usize, u8), Part> = BTreeMap::new();
    // Tempo changes as tick -> microseconds per quarter note.
    let mut tempos = BTreeMap::new();
    for (index, track) in file.tracks.iter().enumerate() {
        let mut tick = 0u64;
        let mut named_melody = false;
        for event in track {
            tick += u64::from(event.delta.as_int());
            match event.kind {
                TrackEventKind::Meta(MetaMessage::Tempo(tempo)) => {
                    tempos.insert(tick, tempo.as_int());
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
    Ok(singable(&notes))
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
/// if the song is too fast to sing along.
fn singable(notes: &[(f64, u8, f32)]) -> Vec<MelodyNote> {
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
        return Vec::new();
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
    result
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
    fn follows_tempo_changes() {
        let slow = TrackEventKind::Meta(MetaMessage::Tempo(1_000_000.into()));
        let bytes = file(vec![vec![
            note_on(0, 0, 60),
            note_on(480, 0, 62), // one beat at 120 bpm: 0.5 s
            event(0, slow),
            note_on(480, 0, 64), // one beat at 60 bpm: 1 s
        ]]);
        let times: Vec<f32> = melody(&bytes).unwrap().iter().map(|n| n.seconds).collect();
        assert_eq!(times, [0.0, 0.5, 1.5]);
    }

    #[test]
    fn takes_the_upper_part_and_ignores_drums() {
        let bass = vec![note_on(0, 0, 36), note_on(480, 0, 38)];
        let tune = vec![note_on(0, 1, 72), note_on(480, 1, 74)];
        let drums = vec![note_on(0, DRUM_CHANNEL, 81), note_on(480, DRUM_CHANNEL, 81)];
        let notes = melody(&file(vec![bass, tune, drums])).unwrap();
        assert_eq!(pitches(&notes), [72, 74]);
    }

    #[test]
    fn a_track_named_melody_wins() {
        let name = TrackEventKind::Meta(MetaMessage::TrackName(b"Melody"));
        let high = vec![note_on(0, 0, 90)];
        let named = vec![event(0, name), note_on(0, 1, 60)];
        let notes = melody(&file(vec![high, named])).unwrap();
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
        assert_eq!(pitches(&melody(&file(vec![chord])).unwrap()), [67, 65]);
    }

    #[test]
    fn slows_down_fast_songs() {
        // Sixteenth notes at 120 bpm are 0.125 s apart.
        let fast = (0..8).map(|i| note_on(120, 0, 60 + i)).collect();
        let notes = melody(&file(vec![fast])).unwrap();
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
        let notes = melody(&file(vec![track])).unwrap();
        let beats: Vec<f32> = notes.iter().map(|n| n.beats).collect();
        assert_eq!(beats, [2.0, 0.5]);
    }

    #[test]
    fn rejects_other_files_and_empty_songs() {
        assert!(melody(b"not a midi file").is_err());
        assert!(melody(&file(vec![vec![]])).is_err());
    }

    #[test]
    fn reads_the_example_song() {
        let notes = melody(include_bytes!("../songs/bruder-jakob.mid")).unwrap();
        assert_eq!(notes.len(), 32);
        assert_eq!(pitches(&notes[..4]), [60, 62, 64, 60]);
    }
}
