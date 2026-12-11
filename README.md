# Pitchbird

Ein Spiel in Rust mit [Bevy](https://bevyengine.org): Ein Vogel fliegt von links nach rechts über fünf Notenlinien. Du steuerst seine Flughöhe mit der Tonhöhe deiner Stimme und lässt ihn die Noten des Lieds fressen. Je genauer du triffst, desto mehr Punkte gibt es.

## Stand

- [x] Schritt 1: Grundgerüst mit Menü, Kalibrierung und Spielbildschirm, CI für Windows, macOS und Web
- [x] Schritt 2: Mikrofon und Tonhöhenerkennung, echte Kalibrierung
- [x] Schritt 3: Lieder aus MIDI-Dateien, Noten fressen, Punkte
- [ ] Schritt 4: Optionen, Grafik und Sound, Android (die Levelauswahl und der Landschaftshintergrund mit Parallax-Scrolling sind schon da)

Das Spiel nutzt das Standardmikrofon des Systems (im Browser fragt es nach der Erlaubnis). In der Kalibrierung singst du erst deinen tiefsten, dann deinen höchsten Ton und hältst ihn jeweils kurz. Ohne Mikrofon kannst du die Stimme mit der Tastatur simulieren.

Beim ersten Start sind die Lieder gesperrt, bis du kalibriert hast. Dein Stimmumfang wird gespeichert und beim nächsten Mal wieder geladen: auf dem Desktop als Datei `voice_range` im Ordner `pitchbird` deines Konfigurationsordners (unter Windows `%APPDATA%`), im Browser im lokalen Speicher der Seite. „Stimme kalibrieren“ im Menü überschreibt ihn.

## Spielen

Triff die Töne, damit der Vogel die Noten frisst. Das Stimmgerät unten zeigt den nächsten Zielton, deinen Ton und wie viele Halbtöne dazwischen liegen. Du singst die Töne, die auf den Linien stehen. Passend zu deiner kalibrierten Stimmlage wird das Lied um ganze Oktaven verschoben: Ein C bleibt ein C, nur höher oder tiefer. Passt das Lied so nicht in deine Stimme, wird es um einzelne Halbtöne verschoben, und eine Meldung oben im Bild sagt dir das.

Vor dem Start spielt das Spiel den ersten Ton vor, mit T hörst du jederzeit den nächsten. Währenddessen pausiert das Level und das Mikrofon wird ignoriert, damit der Vogel nicht auf die Lautsprecher reagiert.

## Punkte

Es zählt, wie genau du den Ton triffst: bis zu 100 Punkte pro Note, je weiter daneben, desto weniger, und ab zwei Halbtönen gar keine. Bleibst du im grünen Bereich des Stimmgeräts (höchstens ein halber Halbton daneben), sprühen Funken, und mehrere solche Noten hintereinander ergeben eine Kombo: ab 3 zählen die Punkte doppelt, ab 6 dreifach, ab 10 vierfach.

Nach der letzten Strophe (oder wenn du nach einer Strophe aufhörst) kommt die Auswertung: erreichte und mögliche Punkte, Tongenauigkeit und Takt in Prozent und eine Bewertung mit einem bis fünf Sternen. Für den Takt zählt, ob du jeden Ton rechtzeitig triffst; die Sterne richten sich zu 70 % nach der Tonhöhe und zu 30 % nach dem Takt.

## Handy

Die Web-Version läuft auch auf dem Handy im Querformat: Die Ansicht passt sich der Bildschirmgröße an, und oben rechts gibt es Schaltflächen für „Menü“ und „Ton hören“, die sonst Esc und T erledigen. Das Mikrofon braucht auf dem Handy die Erlaubnis des Browsers.

## Einstellungen

Im Menü unter „Einstellungen“:

- **Tempo:** 50 % bis 150 %. Die Noten kommen langsamer oder schneller, die Tonhöhen bleiben gleich.
- **Metronom:** blendet im Spiel links oben eine Kugel ein, die im Takt hin- und herspringt und bei jedem Schlag aufleuchtet.

Die Einstellungen gelten, bis du das Spiel beendest.

## Lieder

Unter den Noten läuft der Text mit wie beim Karaoke; die Silbe, die dran ist, leuchtet orange. Viele Lieder haben drei Strophen: Nach jeder fragt das Spiel, ob du die nächste singen oder aufhören möchtest, und die Punkte zählen weiter. Bei MIDI-Dateien erscheint Text, wenn die Datei ihn enthält.

Im Menü stehen neun traditionelle Lieder, darunter „Alle meine Entchen“, „Yankee Doodle“ und die Weihnachtslieder „O Tannenbaum“, „Stille Nacht“ und „Fröhliche Weihnacht überall“. Die Texte sind deutsch, bei „Jingle Bells“ und „Yankee Doodle“ englisch.

Eigene Lieder: Zieh eine MIDI-Datei ins Fenster (nur Desktop), zum Ausprobieren liegt [songs/bruder-jakob.mid](songs/bruder-jakob.mid) bei. Das Spiel nimmt daraus eine einstimmige Melodie: die Spur, die nach Melodie oder Gesang benannt ist, sonst die höchste ohne Schlagzeug, und von Akkorden den obersten Ton. Sehr schnelle Lieder werden verlangsamt. Pausen in der Melodie erscheinen als Pausenzeichen.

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

Jeder Stand auf `main` wird nach erfolgreicher CI auf GitHub Pages veröffentlicht: <https://ansghof.github.io/pitchbird/>. Dafür muss im Repository einmalig unter Settings → Pages als Quelle „GitHub Actions“ gewählt sein.

## Steuerung

| Taste | Wirkung |
| --- | --- |
| Pfeil hoch / W | Ton höher (Ersatz für die Stimme) |
| Pfeil runter / S | Ton tiefer |
| Leertaste | Ton halten |
| Enter | Ton in der Kalibrierung sofort übernehmen, nächste Strophe, nach dem Lied: nochmal |
| T | Zielton anhören |
| Esc | Zurück zum Menü |

## Schrift

[Fira Sans](assets/fonts/FiraSans-Regular.ttf) steht unter der [SIL Open Font License](assets/fonts/FiraSans-License.txt).
