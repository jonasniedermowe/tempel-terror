# Tempel Terror

![Auswahl der Figuren](bilder/auswahl.jpg)

Koop-Roguelike für 1 bis 4 Spieler in 3D. 10 Etappen von der Innenstadt zum All-you-can-eat-Tempel, danach 20 Etagen. Vorbild für Bewegung und Aufbau: Super Mario 3D World. Rust mit Bevy 0.20.1.

| Wald | Tempel |
|---|---|
| ![Wald mit Steinschlag](bilder/wald.jpg) | ![Kampf im Tempel](bilder/tempel.jpg) |

## Starten
1. [Rust](https://rustup.rs) installieren. Unter Windows fragt der Installer nach den Visual Studio Build Tools, die werden gebraucht. Unter Linux zusätzlich (Ubuntu): `sudo apt install pkg-config libasound2-dev libudev-dev libx11-dev libxkbcommon-x11-0`
2. `git clone https://github.com/jonasniedermowe/tempel-terror`
3. `cd tempel-terror`
4. `cargo run --release -p tempelterror`

Der erste Bau dauert mehrere Minuten. Getestet ist der Bau bisher auf dem Mac, dort entsteht auch die Windows-Fassung. Tasten stehen in `ANLEITUNG.txt`.

**Musik** liegt nicht bei. Eigene `.ogg`-Dateien in `spiel/musik/menue`, `weg`, `supermarkt`, `tempel` oder `kampf` legen, sie laufen dann zufällig.

**Mitmachen:** `MITMACHEN.md`. **Rechte:** `RECHTE.md`, der Code ist MIT.

## Grundsätze
1. **Performance pro Optik:** beste Wirkung je Rechenzeit und Aufwand. Feste Farben, ein Comic-Material, Kontur steckt im Netz, keine Texturen, keine Schattenkarten.
2. **Schnell einbaubar:** neue Inhalte zuerst als Daten, nur dann Code, wenn es eine neue Mechanik ist.
3. **Balance:** starke Werte brauchen einen Nachteil. Nach Änderungen Bots laufen lassen.
4. **Wenig Prüfaufwand:** ein Bild und ein Balance-Lauf reichen, dann spielen.

## Wo was steht
| Was | Datei |
|---|---|
| Charaktere, Gegner, Essen, Getränke, Upgrades, Schwierigkeit | `daten/spiel.ron` |
| Sprüche und Antworten | `daten/sprueche.ron` |
| Spielregeln ohne Grafik | `regeln/src/spiel.rs` |
| Levelbau: Höhen, Gruben, Plattformen, Vorfälle | `regeln/src/gelaende.rs` |
| Mitläufer (Bots) | `regeln/src/bot.rs` |
| Modelle | `spiel/src/formen.rs` |
| Licht, Farben, Effekte, Kamera | `spiel/src/ansicht.rs`, `toon.wesl`, `schatten.wesl` |
| Rausch, Müdigkeit, Druckwelle | `spiel/src/effekt.rs`, `rausch.wesl` |
| Musik (zufällig je Ordner), Geräusche, Stimme | `spiel/src/ton.rs`, Musik in `spiel/musik/<gruppe>/*.ogg` |
| Anzeige und Menüs (feste Bühne 1600x900, eine Spalte je Spieler) | `spiel/src/anzeige.rs` |
| Eingaben und Ablauf | `spiel/src/main.rs` |

`spiel.ron` neben dem fertigen Spiel ersetzt die eingebauten Werte ohne Übersetzen.

## Befehle
- Spielen beim Entwickeln: `cargo run -p tempelterror`
- Balance: `cargo run --release -p regeln --bin balance -- 24`
- Pakete bauen (Mac, braucht `cargo-zigbuild` und `zig`): `werkzeug/packen.sh`
- Bild ohne Spielen: `TT_TEST="runde=3 sek=9 team=4 bild=/pfad.png phase=markt" cargo run -p tempelterror`

Protokoll: Windows `%APPDATA%\Tempelterror\protokoll.txt`, Mac `~/Library/Application Support/Tempelterror/protokoll.txt`.

Neue Sprüche kommen in `sprueche.ron`. Sie erscheinen als Sprechblase, bleiben aber stumm, bis sie nachgesprochen sind.

## Noch nicht drin
Online-Koop, Charaktere freischalten, weitere Minispiele, NPC-Gespräche außerhalb der Kasse, Linux-Paket.
