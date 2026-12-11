# Pitchbird

Ein Spiel in Rust mit [Bevy](https://bevyengine.org): Ein Vogel fliegt von links nach rechts über fünf Notenlinien. Du steuerst seine Flughöhe mit der Tonhöhe deiner Stimme und lässt ihn die Noten des Lieds fressen. Je genauer du triffst, desto mehr Punkte gibt es.

## Stand

- [x] Schritt 1: Grundgerüst mit Menü, Kalibrierung und Spielbildschirm, CI für Windows, macOS und Web
- [x] Schritt 2: Mikrofon und Tonhöhenerkennung, echte Kalibrierung
- [x] Schritt 3: Lieder aus MIDI-Dateien, Noten fressen, Punkte
- [ ] Schritt 4: Optionen, Grafik und Sound, Android (die Levelauswahl gibt es schon)

Das Spiel nutzt das Standardmikrofon des Systems (im Browser fragt es nach der Erlaubnis). In der Kalibrierung singst du erst deinen tiefsten, dann deinen höchsten Ton und hältst ihn jeweils kurz. Ohne Mikrofon kannst du die Stimme mit der Tastatur simulieren.

## Spielen

Triff die Töne, damit der Vogel die Noten frisst. Das Stimmgerät unten zeigt den nächsten Zielton, deinen Ton und wie viele Halbtöne dazwischen liegen. Das Lied wird dabei in deine kalibrierte Stimmlage verschoben: Der Zielton im Stimmgerät kann deshalb anders heißen als die Note auf den Linien.

Vor dem Start spielt das Spiel den ersten Ton vor, mit T hörst du jederzeit den nächsten. Währenddessen pausiert das Level und das Mikrofon wird ignoriert, damit der Vogel nicht auf die Lautsprecher reagiert.

## Lieder

Im Menü stehen sechs traditionelle Lieder, von „Alle meine Entchen“ bis zum schnellen „Yankee Doodle“.

Eigene Lieder: Zieh eine MIDI-Datei ins Fenster (nur Desktop), zum Ausprobieren liegt [songs/bruder-jakob.mid](songs/bruder-jakob.mid) bei. Das Spiel nimmt daraus eine einstimmige Melodie: die Spur, die nach Melodie oder Gesang benannt ist, sonst die höchste ohne Schlagzeug, und von Akkorden den obersten Ton. Sehr schnelle Lieder werden verlangsamt.

## Starten

```sh
cargo run
```

Unter Linux werden `libasound2-dev` und `libudev-dev` gebraucht.

### Web

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked trunk
trunk serve
```

Dann http://localhost:8080 öffnen.

## Steuerung

| Taste | Wirkung |
| --- | --- |
| Pfeil hoch / W | Ton höher (Ersatz für die Stimme) |
| Pfeil runter / S | Ton tiefer |
| Leertaste | Ton halten |
| Enter | Ton in der Kalibrierung sofort übernehmen, nach dem Level: nochmal |
| T | Zielton anhören |
| Esc | Zurück zum Menü |

## Schrift

[Fira Sans](assets/fonts/FiraSans-Regular.ttf) steht unter der [SIL Open Font License](assets/fonts/FiraSans-License.txt).
