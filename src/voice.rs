//! The player's voice as seen by the game.
//!
//! The pitch comes from the microphone. The keyboard (arrow keys / W,S, space)
//! overrides it, so the game stays playable without one. Everything downstream
//! only reads [`VoicePitch`].

use std::collections::VecDeque;

use bevy::prelude::*;

use crate::AppState;
use crate::mic::Microphone;
use crate::pitch;
use crate::storage;

/// Lowest and highest note the player can sing, set during calibration.
#[derive(Resource, Debug, Clone, Copy)]
pub struct VoiceRange {
    /// Lowest comfortable pitch, as a (fractional) MIDI note number.
    pub low: f32,
    /// Highest comfortable pitch, as a (fractional) MIDI note number.
    pub high: f32,
}

/// Where the range is kept between runs.
const RANGE_KEY: &str = "voice_range";
/// Anything narrower than this is no range, but a mistake.
const NARROWEST: f32 = 2.0;

impl VoiceRange {
    fn to_text(self) -> String {
        format!("{} {}", self.low, self.high)
    }

    fn parse(text: &str) -> Option<Self> {
        let (low, high) = text.trim().split_once(' ')?;
        let (low, high): (f32, f32) = (low.parse().ok()?, high.parse().ok()?);
        (low.is_finite() && high.is_finite() && high - low >= NARROWEST && low > 0.0)
            .then_some(Self { low, high })
    }

    /// Remembers this range for the next run.
    pub fn store(self) {
        storage::save(RANGE_KEY, &self.to_text());
    }

    /// The range from an earlier run, if the player calibrated once.
    fn stored() -> Option<Self> {
        Self::parse(&storage::load(RANGE_KEY)?)
    }
}

/// Whether the player has set their range, now or in an earlier run. Songs
/// are only playable then.
#[derive(Resource, Debug, Clone, Copy)]
pub struct Calibrated(pub bool);

impl Default for VoiceRange {
    fn default() -> Self {
        // C4 to G5, roughly the treble staff, until the player calibrates.
        Self {
            low: 60.0,
            high: 79.0,
        }
    }
}

/// The pitch the player is currently producing, if any.
#[derive(Resource, Debug, Default, Clone, Copy)]
pub struct VoicePitch {
    /// Current pitch as a fractional MIDI note number; `None` while silent.
    pub midi: Option<f32>,
}

/// Whether the microphone can be used, and whether it is being listened to.
#[derive(Resource, Debug, Default)]
pub struct MicStatus {
    pub error: Option<String>,
    /// Set while the game itself makes sound that must not count as singing.
    pub muted: bool,
}

/// How fast the keyboard stand-in changes pitch, in semitones per second.
const KEYBOARD_SEMITONES_PER_SECOND: f32 = 12.0;

pub struct VoicePlugin;

impl Plugin for VoicePlugin {
    fn build(&self, app: &mut App) {
        let stored = VoiceRange::stored();
        app.insert_resource(stored.unwrap_or_default())
            .insert_resource(Calibrated(stored.is_some()))
            .init_resource::<VoicePitch>()
            .init_resource::<MicStatus>()
            // Opened on leaving the menu: the browser only allows it after a
            // click, and nobody is asked for access before they need it.
            .add_systems(OnEnter(AppState::Calibration), open_microphone)
            .add_systems(OnEnter(AppState::Playing), open_microphone)
            .add_systems(PreUpdate, update_pitch.after(bevy::input::InputSystems));
    }
}

fn open_microphone(world: &mut World) {
    if world.get_non_send::<Microphone>().is_some() {
        return;
    }
    let error = match Microphone::open() {
        Ok(microphone) => {
            world.insert_non_send(microphone);
            None
        }
        Err(error) => {
            warn!("microphone unavailable: {error}");
            Some(error)
        }
    };
    world.resource_mut::<MicStatus>().error = error;
}

/// Smooths raw detections: a short median removes single octave jumps, and
/// brief dropouts do not count as silence.
#[derive(Default)]
struct Smoother {
    recent: VecDeque<f32>,
    misses: u32,
}

impl Smoother {
    const HISTORY: usize = 5;
    const MAX_MISSES: u32 = 4;

    fn push(&mut self, detected: Option<f32>) -> Option<f32> {
        match detected {
            Some(midi) => {
                self.misses = 0;
                self.recent.push_back(midi);
                if self.recent.len() > Self::HISTORY {
                    self.recent.pop_front();
                }
            }
            None => {
                self.misses += 1;
                if self.misses > Self::MAX_MISSES {
                    self.recent.clear();
                }
            }
        }
        median(self.recent.iter().copied())
    }
}

/// State of the microphone analysis between frames.
#[derive(Default)]
struct Listener {
    samples: Vec<f32>,
    smoother: Smoother,
}

/// Middle value of `values`, or `None` if there are none.
pub fn median(values: impl Iterator<Item = f32>) -> Option<f32> {
    let mut sorted: Vec<f32> = values.collect();
    sorted.sort_by(f32::total_cmp);
    sorted.get(sorted.len() / 2).copied()
}

fn update_pitch(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    range: Res<VoiceRange>,
    microphone: Option<NonSend<Microphone>>,
    mut status: ResMut<MicStatus>,
    mut listener: Local<Listener>,
    mut voice: ResMut<VoicePitch>,
) {
    let mut heard = None;
    if let Some(microphone) = microphone {
        if let Some(error) = microphone.error() {
            status.error = Some(error);
        }
        if microphone.read_latest(&mut listener.samples) {
            heard =
                pitch::detect(&listener.samples, microphone.sample_rate()).map(pitch::hz_to_midi);
        }
    }
    let heard = if status.muted {
        // Forget what came before, so nothing lingers once listening resumes.
        listener.smoother = Smoother::default();
        None
    } else {
        listener.smoother.push(heard)
    };

    let up = keys.any_pressed([KeyCode::ArrowUp, KeyCode::KeyW]);
    let down = keys.any_pressed([KeyCode::ArrowDown, KeyCode::KeyS]);
    if !(up || down || keys.pressed(KeyCode::Space)) {
        voice.midi = heard;
        return;
    }

    let current = voice.midi.unwrap_or((range.low + range.high) / 2.0);
    let direction = f32::from(u8::from(up)) - f32::from(u8::from(down));
    let next = current + direction * KEYBOARD_SEMITONES_PER_SECOND * time.delta_secs();
    voice.midi = Some(next.clamp(range.low - 2.0, range.high + 2.0));
}

#[cfg(test)]
mod tests {
    use super::VoiceRange;

    #[test]
    fn a_stored_range_reads_back() {
        let range = VoiceRange {
            low: 52.25,
            high: 71.5,
        };
        let back = VoiceRange::parse(&range.to_text()).unwrap();
        assert_eq!((back.low, back.high), (52.25, 71.5));
    }

    #[test]
    fn nonsense_is_not_a_range() {
        for text in [
            "", "60", "a b", "70 60", "60 61", "NaN 70", "0 70", "60 70 80",
        ] {
            assert!(VoiceRange::parse(text).is_none(), "{text:?}");
        }
    }

    use super::Smoother;

    #[test]
    fn smoother_ignores_a_single_octave_jump() {
        let mut smoother = Smoother::default();
        for midi in [60.0, 60.0, 60.0] {
            smoother.push(Some(midi));
        }
        assert_eq!(smoother.push(Some(72.0)), Some(60.0));
    }

    #[test]
    fn smoother_bridges_short_dropouts_but_not_silence() {
        let mut smoother = Smoother::default();
        smoother.push(Some(60.0));
        for _ in 0..Smoother::MAX_MISSES {
            assert_eq!(smoother.push(None), Some(60.0));
        }
        assert_eq!(smoother.push(None), None);
    }
}
