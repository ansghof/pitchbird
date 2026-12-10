//! The built-in songs, all traditional.

/// A song as `(MIDI note, length in quarter notes)`.
pub struct BuiltIn {
    pub title: &'static str,
    pub seconds_per_beat: f32,
    pub notes: &'static [(u8, f32)],
}

impl BuiltIn {
    pub fn is_fast(&self) -> bool {
        self.seconds_per_beat <= 0.55
    }
}

const C: u8 = 60;
const D: u8 = 62;
const E: u8 = 64;
const F: u8 = 65;
const FIS: u8 = 66;
const G: u8 = 67;
const A: u8 = 69;
const H: u8 = 71;
const C2: u8 = 72;
const D2: u8 = 74;
const E2: u8 = 76;

/// Ordered from easy to hard.
#[rustfmt::skip]
pub const ALL: &[BuiltIn] = &[
    BuiltIn {
        title: "Alle meine Entchen",
        seconds_per_beat: 0.8,
        notes: &[
            (C, 1.0), (D, 1.0), (E, 1.0), (F, 1.0), (G, 2.0), (G, 2.0),
            (A, 1.0), (A, 1.0), (A, 1.0), (A, 1.0), (G, 4.0),
            (A, 1.0), (A, 1.0), (A, 1.0), (A, 1.0), (G, 4.0),
            (F, 1.0), (F, 1.0), (F, 1.0), (F, 1.0), (E, 2.0), (E, 2.0),
            (G, 1.0), (G, 1.0), (G, 1.0), (G, 1.0), (C, 4.0),
        ],
    },
    BuiltIn {
        title: "Hänschen klein",
        seconds_per_beat: 0.7,
        notes: &[
            (G, 1.0), (E, 1.0), (E, 2.0), (F, 1.0), (D, 1.0), (D, 2.0),
            (C, 1.0), (D, 1.0), (E, 1.0), (F, 1.0), (G, 1.0), (G, 1.0), (G, 2.0),
            (G, 1.0), (E, 1.0), (E, 2.0), (F, 1.0), (D, 1.0), (D, 2.0),
            (C, 1.0), (E, 1.0), (G, 1.0), (G, 1.0), (C, 4.0),
            (D, 1.0), (D, 1.0), (D, 1.0), (D, 1.0), (D, 1.0), (E, 1.0), (F, 2.0),
            (E, 1.0), (E, 1.0), (E, 1.0), (E, 1.0), (E, 1.0), (F, 1.0), (G, 2.0),
            (G, 1.0), (E, 1.0), (E, 2.0), (F, 1.0), (D, 1.0), (D, 2.0),
            (C, 1.0), (E, 1.0), (G, 1.0), (G, 1.0), (C, 4.0),
        ],
    },
    BuiltIn {
        title: "Morgen kommt der Weihnachtsmann",
        seconds_per_beat: 0.65,
        notes: &[
            (C, 1.0), (C, 1.0), (G, 1.0), (G, 1.0), (A, 1.0), (A, 1.0), (G, 2.0),
            (F, 1.0), (F, 1.0), (E, 1.0), (E, 1.0), (D, 1.0), (D, 1.0), (C, 2.0),
            (G, 1.0), (G, 1.0), (F, 1.0), (F, 1.0), (E, 1.0), (E, 1.0), (D, 2.0),
            (G, 1.0), (G, 1.0), (F, 1.0), (F, 1.0), (E, 1.0), (E, 1.0), (D, 2.0),
            (C, 1.0), (C, 1.0), (G, 1.0), (G, 1.0), (A, 1.0), (A, 1.0), (G, 2.0),
            (F, 1.0), (F, 1.0), (E, 1.0), (E, 1.0), (D, 1.0), (D, 1.0), (C, 2.0),
        ],
    },
    BuiltIn {
        title: "Bruder Jakob",
        seconds_per_beat: 0.65,
        // In G major, so that the low note stays within the bird's reach.
        notes: &[
            (G, 1.0), (A, 1.0), (H, 1.0), (G, 1.0),
            (G, 1.0), (A, 1.0), (H, 1.0), (G, 1.0),
            (H, 1.0), (C2, 1.0), (D2, 2.0),
            (H, 1.0), (C2, 1.0), (D2, 2.0),
            (D2, 0.5), (E2, 0.5), (D2, 0.5), (C2, 0.5), (H, 1.0), (G, 1.0),
            (D2, 0.5), (E2, 0.5), (D2, 0.5), (C2, 0.5), (H, 1.0), (G, 1.0),
            (G, 1.0), (D, 1.0), (G, 2.0),
            (G, 1.0), (D, 1.0), (G, 2.0),
        ],
    },
    BuiltIn {
        title: "Jingle Bells",
        seconds_per_beat: 0.5,
        notes: &[
            (E, 1.0), (E, 1.0), (E, 2.0), (E, 1.0), (E, 1.0), (E, 2.0),
            (E, 1.0), (G, 1.0), (C, 1.5), (D, 0.5), (E, 4.0),
            (F, 1.0), (F, 1.0), (F, 1.5), (F, 0.5),
            (F, 1.0), (E, 1.0), (E, 1.0), (E, 0.5), (E, 0.5),
            (E, 1.0), (D, 1.0), (D, 1.0), (E, 1.0), (D, 2.0), (G, 2.0),
        ],
    },
    BuiltIn {
        title: "Yankee Doodle",
        seconds_per_beat: 0.55,
        notes: &[
            (G, 0.5), (G, 0.5), (A, 0.5), (H, 0.5), (G, 0.5), (H, 0.5), (A, 0.5), (D, 0.5),
            (G, 0.5), (G, 0.5), (A, 0.5), (H, 0.5), (G, 1.0), (FIS, 1.0),
            (G, 0.5), (G, 0.5), (A, 0.5), (H, 0.5), (C2, 0.5), (H, 0.5), (A, 0.5), (G, 0.5),
            (FIS, 0.5), (D, 0.5), (E, 0.5), (FIS, 0.5), (G, 1.0), (G, 1.0),
        ],
    },
];
