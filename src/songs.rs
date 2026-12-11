//! The built-in songs, all traditional.
//!
//! Lyrics have one syllable per note: words are separated by spaces, their
//! syllables by hyphens, and `_` is a note that holds the syllable before.
//! Rests have none.

/// A song as `(MIDI note or [`REST`], length in quarter notes)`.
pub struct BuiltIn {
    pub title: &'static str,
    /// Whether black keys are written as flats (♭) rather than sharps (♯).
    pub flats: bool,
    pub seconds_per_beat: f32,
    pub notes: &'static [(u8, f32)],
    /// The words of each verse.
    pub verses: &'static [&'static str],
}

/// The syllables of a verse, one per note.
pub fn syllables(verse: &str) -> Vec<String> {
    verse
        .split_whitespace()
        .flat_map(|word| word.split_inclusive('-'))
        .map(|syllable| {
            if syllable == "_" {
                String::new()
            } else {
                syllable.to_string()
            }
        })
        .collect()
}

/// Marks a rest among the notes.
pub const REST: u8 = 0;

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
/// The German B, a semitone below H.
const B: u8 = 70;
const H: u8 = 71;
const C2: u8 = 72;
const D2: u8 = 74;
const E2: u8 = 76;
const F2: u8 = 77;

/// Ordered from easy to hard.
#[rustfmt::skip]
pub const ALL: &[BuiltIn] = &[
    BuiltIn {
        title: "Alle meine Entchen",
        flats: false,
        seconds_per_beat: 0.8,
        notes: &[
            (C, 1.0), (D, 1.0), (E, 1.0), (F, 1.0), (G, 2.0), (G, 2.0),
            (A, 1.0), (A, 1.0), (A, 1.0), (A, 1.0), (G, 4.0),
            (A, 1.0), (A, 1.0), (A, 1.0), (A, 1.0), (G, 4.0),
            (F, 1.0), (F, 1.0), (F, 1.0), (F, 1.0), (E, 2.0), (E, 2.0),
            (G, 1.0), (G, 1.0), (G, 1.0), (G, 1.0), (C, 4.0),
        ],
        verses: &[
            "Al-le mei-ne Ent-chen schwim-men auf dem See, schwim-men auf dem See, Köpf-chen in das Was-ser, Schwänz-chen in die Höh.",
            "Al-le mei-ne Täub-chen gur-ren auf dem Dach, gur-ren auf dem Dach, fliegt eins in die Lüf-te, flie-gen al-le nach.",
            "Al-le mei-ne Hüh-ner schar-ren in dem Stroh, schar-ren in dem Stroh, fin-den sie ein Körn-chen, sind sie al-le froh.",
        ],
    },
    BuiltIn {
        title: "Hänschen klein",
        flats: false,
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
        verses: &[
            "Häns-chen klein ging al-lein in die wei-te Welt hi-nein. Stock und Hut steht ihm gut, ist gar wohl-ge-mut. A-ber Mut-ter wei-net sehr, hat ja nun kein Häns-chen mehr. Wünsch dir Glück, sagt ihr Blick, kehr nur bald zu-rück.",
            "Sie-ben Jahr, trüb und klar, Häns-chen in der Frem-de war. Da be-sinnt sich das Kind, eilt nach Haus ge-schwind. Doch nun ist's kein Häns-chen mehr, nein, ein gro-ßer Hans ist er. Braun ge-brannt Stirn und Hand, wird er wohl er-kannt?",
            "Eins, zwei, drei gehn vor-bei, wis-sen nicht, wer das wohl sei. Schwes-ter spricht: Welch Ge-sicht? Kennt den Bru-der nicht. Kommt da-her die Mut-ter sein, schaut ihm kaum ins Aug hin-ein, spricht sie schon: Hans, mein Sohn! Grüß dich Gott, mein Sohn!",
        ],
    },
    BuiltIn {
        title: "Morgen kommt der Weihnachtsmann",
        flats: false,
        seconds_per_beat: 0.65,
        notes: &[
            (C, 1.0), (C, 1.0), (G, 1.0), (G, 1.0), (A, 1.0), (A, 1.0), (G, 2.0),
            (F, 1.0), (F, 1.0), (E, 1.0), (E, 1.0), (D, 1.0), (D, 1.0), (C, 2.0),
            (G, 1.0), (G, 1.0), (F, 1.0), (F, 1.0), (E, 1.0), (E, 1.0), (D, 2.0),
            (G, 1.0), (G, 1.0), (F, 1.0), (F, 1.0), (E, 1.0), (E, 1.0), (D, 2.0),
            (C, 1.0), (C, 1.0), (G, 1.0), (G, 1.0), (A, 1.0), (A, 1.0), (G, 2.0),
            (F, 1.0), (F, 1.0), (E, 1.0), (E, 1.0), (D, 1.0), (D, 1.0), (C, 2.0),
        ],
        verses: &[
            "Mor-gen kommt der Weih-nachts-mann, kommt mit sei-nen Ga- _ ben. Ted-dy-bär und Pup-pen-haus, Bü-cher, Ball und Ku-schel-maus, ei-nen sü-ßen Weih-nachts-schmaus möcht ich ger-ne ha- _ ben.",
            "Bring uns, lie-ber Weih-nachts-mann, bring auch mor-gen, brin- _ ge Bunt-stift, Far-ben und Pa-pier, Zot-tel-bär und Pan-ther-tier, Ross und E-sel, Schaf und Stier, lau-ter schö-ne Din- _ ge.",
            "Doch du weißt ja un-sern Wunsch, kennst ja uns-re Her- _ zen. Kin-der, Va-ter und Ma-ma, auch so-gar der Groß-pa-pa, al-le, al-le sind wir da, war-ten dein mit Schmer- _ zen.",
        ],
    },
    BuiltIn {
        title: "Bruder Jakob",
        flats: false,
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
        verses: &[
            "Bru-der Ja-kob, Bru-der Ja-kob, schläfst du noch? Schläfst du noch? Hörst du nicht die Glo-cken? Hörst du nicht die Glo-cken? Ding, dang, dong. Ding, dang, dong.",
        ],
    },
    BuiltIn {
        title: "Jingle Bells",
        flats: false,
        seconds_per_beat: 0.5,
        notes: &[
            (E, 1.0), (E, 1.0), (E, 2.0), (E, 1.0), (E, 1.0), (E, 2.0),
            (E, 1.0), (G, 1.0), (C, 1.5), (D, 0.5), (E, 4.0),
            (F, 1.0), (F, 1.0), (F, 1.5), (F, 0.5),
            (F, 1.0), (E, 1.0), (E, 1.0), (E, 0.5), (E, 0.5),
            (E, 1.0), (D, 1.0), (D, 1.0), (E, 1.0), (D, 2.0), (G, 2.0),
        ],
        verses: &[
            "Jin-gle bells, jin-gle bells, jin-gle all the way, oh what fun it is to ride in a one-horse o-pen sleigh, hey!",
        ],
    },
    BuiltIn {
        title: "Yankee Doodle",
        flats: false,
        seconds_per_beat: 0.55,
        notes: &[
            (G, 0.5), (G, 0.5), (A, 0.5), (H, 0.5), (G, 0.5), (H, 0.5), (A, 0.5), (D, 0.5),
            (G, 0.5), (G, 0.5), (A, 0.5), (H, 0.5), (G, 1.0), (FIS, 1.0),
            (G, 0.5), (G, 0.5), (A, 0.5), (H, 0.5), (C2, 0.5), (H, 0.5), (A, 0.5), (G, 0.5),
            (FIS, 0.5), (D, 0.5), (E, 0.5), (FIS, 0.5), (G, 1.0), (G, 1.0),
        ],
        verses: &[
            "Yan-kee Doo-dle went to town a- ri-ding on a po-ny, stuck a fea-ther in his cap and called it ma-ca-ro-ni.",
            "Fa-ther and I went down to camp a- long with Cap-tain Good'n, and there we saw the men and boys, thick as has-ty pud-ding.",
            "And there was Cap-tain Wash-ing-ton on a slap-ping stal-lion, a- gi-ving or-ders to his men, guess there was a mil-lion.",
        ],
    },
    BuiltIn {
        title: "O Tannenbaum",
        flats: true,
        seconds_per_beat: 0.9,
        notes: &[
            (C, 1.0),
            (F, 0.75), (F, 0.25), (F, 1.5), (G, 0.5), (A, 0.75), (A, 0.25), (A, 1.5), (A, 0.5),
            (G, 0.5), (A, 0.5), (B, 1.0), (E, 1.0), (G, 1.0), (F, 1.0),
            (C2, 0.5), (C2, 0.5), (A, 0.5), (D2, 1.5), (C2, 0.5), (C2, 0.5), (B, 1.0), (B, 1.0),
            (B, 0.5), (B, 0.5), (G, 0.5), (C2, 1.5), (B, 0.5), (B, 0.5), (A, 1.0), (A, 1.0),
            (C, 1.0),
            (F, 0.75), (F, 0.25), (F, 1.5), (G, 0.5), (A, 0.75), (A, 0.25), (A, 1.5), (A, 0.5),
            (G, 0.5), (A, 0.5), (B, 1.0), (E, 1.0), (G, 1.0), (F, 2.0),
        ],
        verses: &[
            "O Tan-nen-baum, o Tan-nen-baum, wie treu sind dei-ne Blät-ter! Du grünst nicht nur zur Som-mer-zeit, nein, auch im Win-ter, wenn es schneit. O Tan-nen-baum, o Tan-nen-baum, wie treu sind dei-ne Blät-ter!",
            "O Tan-nen-baum, o Tan-nen-baum, du kannst mir sehr ge-fal-len! Wie oft hat nicht zur Weih-nachts-zeit ein Baum von dir mich hoch er-freut! O Tan-nen-baum, o Tan-nen-baum, du kannst mir sehr ge-fal-len!",
            "O Tan-nen-baum, o Tan-nen-baum, dein Kleid will mich was leh-ren: Die Hoff-nung und Be-stän-dig-keit gibt Mut und Kraft zu je-der Zeit. O Tan-nen-baum, o Tan-nen-baum, dein Kleid will mich was leh-ren!",
        ],
    },
    BuiltIn {
        title: "Stille Nacht",
        flats: false,
        seconds_per_beat: 0.65,
        notes: &[
            (G, 1.5), (A, 0.5), (G, 1.0), (E, 3.0), (G, 1.5), (A, 0.5), (G, 1.0), (E, 3.0),
            (D2, 2.0), (D2, 1.0), (H, 3.0), (C2, 2.0), (C2, 1.0), (G, 3.0),
            (A, 2.0), (A, 1.0), (C2, 1.5), (H, 0.5), (A, 1.0), (G, 1.5), (A, 0.5), (G, 1.0), (E, 3.0),
            (A, 2.0), (A, 1.0), (C2, 1.5), (H, 0.5), (A, 1.0), (G, 1.5), (A, 0.5), (G, 1.0), (E, 3.0),
            (D2, 2.0), (D2, 1.0), (F2, 1.5), (D2, 0.5), (H, 1.0), (C2, 3.0), (E2, 3.0),
            (C2, 1.0), (G, 1.0), (E, 1.0), (G, 1.5), (F, 0.5), (D, 1.0), (C, 4.0),
        ],
        verses: &[
            "Stil- _ le Nacht, hei-li-ge Nacht, al-les schläft, ein-sam wacht nur das trau-te, hoch-hei-li-ge Paar. Hol-der Kna-be im lo-cki-gen Haar, schlaf in himm-li-scher Ruh, _ schlaf in himm- _ li-scher Ruh.",
            "Stil- _ le Nacht, hei-li-ge Nacht, Hir-ten erst kund-ge-macht durch der En-gel Hal-le-lu- _ ja, tönt es laut von fer- _ ne und nah: Christ, der Ret-ter ist da, _ Christ, der Ret- _ ter ist da!",
            "Stil- _ le Nacht, hei-li-ge Nacht, Got-tes Sohn, o wie lacht Lieb aus dei- _ nem gött-li-chen Mund, da uns schlägt die ret- _ ten-de Stund, Christ, in dei-ner Ge-burt, _ Christ, in dei- _ ner Ge-burt!",
        ],
    },
    BuiltIn {
        title: "Fröhliche Weihnacht überall",
        flats: true,
        seconds_per_beat: 0.55,
        notes: &[
            // Refrain
            (C2, 0.5), (B, 0.5), (A, 0.5), (B, 0.5), (C2, 1.0), (A, 1.0),
            (F, 1.0), (G, 1.0), (A, 1.0), (REST, 1.0),
            (A, 0.5), (G, 0.5), (F, 0.5), (G, 0.5), (A, 1.0), (F, 1.0),
            (C, 1.0), (E, 1.0), (F, 1.0), (REST, 1.0),
            (G, 1.0), (C2, 1.0), (C2, 2.0), (A, 1.0), (C2, 1.0), (C2, 2.0),
            (G, 1.0), (D2, 1.0), (C2, 1.0), (A, 1.0), (C2, 1.0), (B, 0.5), (A, 0.5), (G, 2.0),
            (C2, 0.5), (B, 0.5), (A, 0.5), (B, 0.5), (C2, 1.0), (A, 1.0),
            (F, 1.0), (G, 1.0), (A, 1.0), (REST, 1.0),
            (A, 0.5), (G, 0.5), (F, 0.5), (G, 0.5), (A, 1.0), (F, 1.0),
            (C, 1.0), (E, 1.0), (F, 1.0), (REST, 1.0),
            // Strophe
            (G, 1.5), (A, 0.5), (B, 1.0), (G, 1.0), (A, 1.0), (B, 1.0), (C2, 2.0),
            (D2, 1.0), (C2, 1.0), (B, 1.0), (A, 1.0), (B, 3.0), (REST, 1.0),
            (G, 1.5), (A, 0.5), (B, 1.0), (G, 1.0), (A, 1.0), (B, 1.0), (C2, 2.0),
            (C, 1.0), (A, 1.0), (A, 1.0), (G, 1.0), (F, 3.0), (REST, 1.0),
        ],
        verses: &[
            "Fröh- _ li-che Weih-nacht ü-ber-all! tö-net durch die Lüf-te fro-her Schall. Weih-nachts-ton, Weih-nachts-baum, Weih-nachts-duft in je-dem _ Raum! Fröh- _ li-che Weih-nacht ü-ber-all! tö-net durch die Lüf-te fro-her Schall. Da-rum al-le stim-met ein in den Ju-bel-ton, denn es kommt das Licht der Welt von des Va-ters Thron.",
            "Fröh- _ li-che Weih-nacht ü-ber-all! tö-net durch die Lüf-te fro-her Schall. Weih-nachts-ton, Weih-nachts-baum, Weih-nachts-duft in je-dem _ Raum! Fröh- _ li-che Weih-nacht ü-ber-all! tö-net durch die Lüf-te fro-her Schall. Licht auf dunk-lem We- _ ge, un-ser Licht bist du; denn du führst, die dir ver-trau'n, ein zu sel'-ger Ruh.",
            "Fröh- _ li-che Weih-nacht ü-ber-all! tö-net durch die Lüf-te fro-her Schall. Weih-nachts-ton, Weih-nachts-baum, Weih-nachts-duft in je-dem _ Raum! Fröh- _ li-che Weih-nacht ü-ber-all! tö-net durch die Lüf-te fro-her Schall. Was wir an-dern ta- _ ten, sei ge-tan für dich, dass be-ken-nen je-der muss, Christ-kind kam für mich.",
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_verse_has_a_syllable_for_each_note() {
        for song in ALL {
            assert!(!song.verses.is_empty(), "{}", song.title);
            for (number, verse) in song.verses.iter().enumerate() {
                let count = syllables(verse).len();
                let notes = song.notes.iter().filter(|n| n.0 != REST).count();
                let verse = number + 1;
                assert_eq!(count, notes, "{} verse {verse}", song.title);
            }
        }
    }

    #[test]
    fn words_split_into_syllables() {
        assert_eq!(
            syllables("Ga- _ ben, one-horse"),
            ["Ga-", "", "ben,", "one-", "horse"]
        );
    }
}
