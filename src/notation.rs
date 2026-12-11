//! Drawing notes (head, stem, flags, dot, accidental and ledger lines,
//! according to pitch and length) and rests.

use bevy::prelude::*;

use crate::staff::{LINE_COUNT, LINE_SPACING, line_y, note_y};

/// How a note of a certain length is written.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NoteValue {
    /// Whole and half notes have an open head.
    pub hollow: bool,
    pub stem: bool,
    /// One for eighth notes, two for sixteenths.
    pub flags: u8,
    pub dotted: bool,
}

impl NoteValue {
    /// The written value closest to a length in quarter notes.
    pub fn from_beats(beats: f32) -> Self {
        // (length, hollow, stem, flags, dotted)
        const VALUES: [(f32, bool, bool, u8, bool); 8] = [
            (0.25, false, true, 2, false),
            (0.5, false, true, 1, false),
            (0.75, false, true, 1, true),
            (1.0, false, true, 0, false),
            (1.5, false, true, 0, true),
            (2.0, true, true, 0, false),
            (3.0, true, true, 0, true),
            (4.0, true, false, 0, false),
        ];
        // Compare ratios: 0.45 is much closer to an eighth than to a sixteenth.
        let off = |length: f32| (beats.max(0.01) / length).ln().abs();
        let (_, hollow, stem, flags, dotted) = VALUES
            .into_iter()
            .min_by(|a, b| off(a.0).total_cmp(&off(b.0)))
            .unwrap_or(VALUES[3]);
        Self {
            hollow,
            stem,
            flags,
            dotted,
        }
    }
}

/// Where a note is written: a black key sits at the note below it with a
/// sharp, or at the note above it with a flat.
pub fn written_y(midi: u8, flats: bool) -> f32 {
    if flats && is_black_key(midi) {
        note_y(midi + 1)
    } else {
        note_y(midi)
    }
}

fn is_black_key(midi: u8) -> bool {
    matches!(midi % 12, 1 | 3 | 6 | 8 | 10)
}

/// Heights of the short lines a note outside the staff needs.
fn ledger_lines(y: f32) -> Vec<f32> {
    let (bottom, top) = (line_y(0), line_y(LINE_COUNT - 1));
    let below = (1..).map(|i| bottom - i as f32 * LINE_SPACING);
    let above = (1..).map(|i| top + i as f32 * LINE_SPACING);
    below
        .take_while(|&line| line >= y - 1.0)
        .chain(above.take_while(|&line| line <= y + 1.0))
        .collect()
}

/// Shared shapes for all notes of a level.
pub struct NoteArt {
    head: Handle<Mesh>,
    hole: Handle<Mesh>,
    dot: Handle<Mesh>,
    ink: Handle<ColorMaterial>,
    paper: Handle<ColorMaterial>,
    color: Color,
}

impl NoteArt {
    pub fn new(
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<ColorMaterial>,
        ink: Color,
        paper: Color,
    ) -> Self {
        Self {
            head: meshes.add(Ellipse::new(15.0, 11.0)),
            hole: meshes.add(Ellipse::new(10.0, 6.0)),
            dot: meshes.add(Circle::new(3.5)),
            ink: materials.add(ink),
            paper: materials.add(paper),
            color: ink,
        }
    }

    /// Adds the parts of a rest as children; the parent sits on the middle
    /// line.
    pub fn draw_rest(&self, parent: &mut ChildSpawnerCommands, beats: f32) {
        if beats >= 4.0 {
            // A block hanging from the second line from the top.
            let line = LINE_SPACING;
            self.stroke(parent, (-14.0, line - 8.0), (14.0, line - 8.0), 16.0);
        } else if beats >= 2.0 {
            // A block sitting on the middle line.
            self.stroke(parent, (-14.0, 8.0), (14.0, 8.0), 16.0);
        } else if beats >= 1.0 {
            // The zigzag of a quarter rest.
            self.stroke(parent, (-6.0, 36.0), (8.0, 18.0), 5.0);
            self.stroke(parent, (8.0, 18.0), (-6.0, 2.0), 9.0);
            self.stroke(parent, (-6.0, 2.0), (8.0, -16.0), 5.0);
            self.stroke(parent, (8.0, -16.0), (-5.0, -18.0), 6.0);
            self.stroke(parent, (-5.0, -18.0), (3.0, -32.0), 4.0);
        } else {
            // A slanted stem with one hook for an eighth, two for a sixteenth.
            let hooks: &[f32] = if beats >= 0.5 { &[18.0] } else { &[18.0, -2.0] };
            self.stroke(parent, (10.0, 22.0), (-4.0, -30.0), 3.5);
            for &y in hooks {
                // Where the stem is at the height of the hook.
                let stem = 10.0 - (22.0 - y) * 14.0 / 52.0;
                self.stroke(parent, (stem, y + 2.0), (stem - 16.0, y - 1.0), 3.5);
                parent.spawn((
                    Mesh2d(self.head.clone()),
                    MeshMaterial2d(self.ink.clone()),
                    Transform::from_xyz(stem - 16.0, y + 1.0, 0.0)
                        .with_scale(Vec3::new(0.42, 0.55, 1.0)),
                ));
            }
        }
    }

    /// A straight line from one point to another.
    fn stroke(
        &self,
        parent: &mut ChildSpawnerCommands,
        from: (f32, f32),
        to: (f32, f32),
        width: f32,
    ) {
        let (from, to) = (Vec2::from(from), Vec2::from(to));
        let along = to - from;
        parent.spawn((
            Sprite::from_color(self.color, Vec2::new(along.length() + 1.0, width)),
            Transform::from_translation(((from + to) / 2.0).extend(0.0))
                .with_rotation(Quat::from_rotation_z(along.to_angle())),
        ));
    }

    /// Adds the parts of a note as children; the parent sits at
    /// `written_y(midi, flats)`.
    pub fn draw(&self, parent: &mut ChildSpawnerCommands, midi: u8, value: NoteValue, flats: bool) {
        let y = written_y(midi, flats);
        let tilt = Quat::from_rotation_z(0.35);
        parent.spawn((
            Mesh2d(self.head.clone()),
            MeshMaterial2d(self.ink.clone()),
            Transform::from_rotation(tilt),
        ));
        if value.hollow {
            parent.spawn((
                Mesh2d(self.hole.clone()),
                MeshMaterial2d(self.paper.clone()),
                Transform::from_xyz(0.0, 0.0, 0.1).with_rotation(tilt),
            ));
        }

        let bar =
            |width: f32, height: f32| Sprite::from_color(self.color, Vec2::new(width, height));
        if value.stem {
            // Stems point down from the middle line upwards.
            let up = y < line_y(LINE_COUNT / 2);
            let side = if up { 1.0 } else { -1.0 };
            parent.spawn((
                bar(3.0, 62.0),
                Transform::from_xyz(12.5 * side, 33.0 * side, 0.0),
            ));
            for flag in 0..value.flags {
                let from_end = 64.0 - 8.0 - 12.0 * f32::from(flag);
                parent.spawn((
                    bar(4.0, 22.0),
                    Transform::from_xyz(12.5 * side + 7.5, from_end * side, 0.0)
                        .with_rotation(Quat::from_rotation_z(0.8 * side)),
                ));
            }
        }
        if value.dotted {
            parent.spawn((
                Mesh2d(self.dot.clone()),
                MeshMaterial2d(self.ink.clone()),
                Transform::from_xyz(23.0, 6.0, 0.0),
            ));
        }
        if is_black_key(midi) && flats {
            self.stroke(parent, (-30.0, 26.0), (-30.0, -8.0), 2.5);
            // The belly of the ♭.
            self.stroke(parent, (-30.0, 4.0), (-24.0, 7.0), 3.0);
            self.stroke(parent, (-24.0, 7.0), (-21.0, 3.0), 3.5);
            self.stroke(parent, (-21.0, 3.0), (-30.0, -8.0), 3.0);
        } else if is_black_key(midi) {
            for x in [-31.0, -24.0] {
                parent.spawn((bar(2.0, 28.0), Transform::from_xyz(x, 0.0, 0.0)));
            }
            for height in [-5.0, 5.0] {
                parent.spawn((
                    bar(16.0, 3.5),
                    Transform::from_xyz(-27.5, height, 0.0)
                        .with_rotation(Quat::from_rotation_z(0.25)),
                ));
            }
        }
        for line in ledger_lines(y) {
            parent.spawn((bar(42.0, 2.0), Transform::from_xyz(0.0, line - y, -0.1)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lengths_map_to_note_values() {
        let flags = |beats| NoteValue::from_beats(beats).flags;
        assert_eq!(flags(0.25), 2);
        assert_eq!(flags(0.45), 1);
        assert_eq!(flags(0.95), 0);
        assert!(NoteValue::from_beats(1.9).hollow);
        assert!(NoteValue::from_beats(1.5).dotted);
        assert!(!NoteValue::from_beats(4.0).stem);
    }

    #[test]
    fn black_keys_move_up_when_written_as_flats() {
        assert_eq!(written_y(70, false), note_y(69)); // A sharp on the A line
        assert_eq!(written_y(70, true), note_y(71)); // B flat on the B line
        assert_eq!(written_y(69, true), note_y(69));
    }

    #[test]
    fn notes_outside_the_staff_get_ledger_lines() {
        assert!(ledger_lines(note_y(64)).is_empty());
        assert!(ledger_lines(note_y(62)).is_empty()); // just below the staff
        assert_eq!(ledger_lines(note_y(60)).len(), 1); // middle C
        assert_eq!(ledger_lines(note_y(81)).len(), 1); // A above the staff
        assert!(ledger_lines(note_y(79)).is_empty());
    }
}
