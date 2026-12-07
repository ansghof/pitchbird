# Pitchbird

Ein Spiel in Rust mit [Bevy](https://bevyengine.org): Ein Vogel fliegt von links nach rechts über fünf Notenlinien. Du steuerst seine Flughöhe mit der Tonhöhe deiner Stimme und lässt ihn die Noten des Lieds fressen. Je genauer du triffst, desto mehr Punkte gibt es.

## Stand

- [x] Schritt 1: Grundgerüst mit Menü, Kalibrierung und Spielbildschirm, CI für Windows, macOS und Web
- [ ] Schritt 2: Mikrofon und Tonhöhenerkennung, echte Kalibrierung
- [ ] Schritt 3: Lieder aus MIDI-Dateien, Noten fressen, Punkte
- [ ] Schritt 4: Levelauswahl, Optionen, Grafik und Sound, Android

Bis das Mikrofon angebunden ist, simulieren die Pfeiltasten (oder W/S) die Stimme. In der Kalibrierung hältst du einen Ton und bestätigst mit Enter.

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
| Pfeil hoch / W | Ton höher (Platzhalter für die Stimme) |
| Pfeil runter / S | Ton tiefer |
| Leertaste | Ton halten |
| Enter | Ton in der Kalibrierung übernehmen |
| Esc | Zurück zum Menü |
