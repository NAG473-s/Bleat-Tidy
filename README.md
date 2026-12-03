# Bleat & Tidy

Ein kleines 3D-Rasenmähspiel mit Schaf und Ziege, gebaut mit Rust, Bevy und Blender. Auf der Obstwiese soll ein Picknick stattfinden. Das Schaf frisst sichtbare Bahnen ins Gras. Die Ziege knabbert die drei Brombeerranken in der Trockenmauer ab und öffnet so die zweite Wiesenhälfte. Sind der Durchgang frei und mindestens 80 Prozent der Wiese gemäht, ist der Auftrag geschafft.

![Schaf und Ziege mähen die Obstwiese](art/obstwiese.webp)

## Spielen

Mit einer aktuellen stabilen Rust-Toolchain im Projektverzeichnis starten.

```sh
cargo run --release --locked
```

Der erste Build kompiliert Bevy. Unter Windows werden Rust über rustup und die Build Tools für Visual Studio mit „Desktopentwicklung mit C++“ benötigt. rustup bietet sie bei der Installation an. Unter Linux verwendet das Spiel X11, Vulkan und ALSA. Zum Bauen werden ein C-Linker, pkg-config und die ALSA-Entwicklungsdateien benötigt, auf Debian und Ubuntu etwa `build-essential pkg-config libasound2-dev`.

| Aktion | Solo | Lokaler Koop an einer Tastatur |
| --- | --- | --- |
| Laufen | WASD, Pfeiltasten oder ein Ziel im Garten anklicken | Schaf mit WASD, Ziege mit Pfeiltasten |
| Tier wechseln | Tab, 1 für das Schaf, 2 für die Ziege, oder Porträt anklicken | Jede Person spielt ein Tier |
| Bahn halten oder stoppen | Leertaste als Schaf | Leertaste |
| Über die niedrige Mauer springen | Leertaste als Ziege | Rechte Strg-Taste |
| Spielmodus wechseln | F2 oder Schaltfläche oben rechts | F2 oder Schaltfläche oben rechts |
| Pause, Ton umschalten | Esc oder P, M für Ton | Dieselben Tasten |

Beide Tiere fressen automatisch in Reichweite. Richtest du das Schaf aus und aktivierst **Bahn halten**, mäht es beim Wechsel zur Ziege weiter. An einer Begrenzung stoppt es. Im Pausen- und Abschlussmenü startet **R** den Garten neu.

## Für Spieler verpacken

```powershell
.\scripts\package.ps1
```

Das Skript baut die optimierte Fassung (Cargo-Profil `dist`) und legt `dist\Bleat-and-Tidy-<Version>-windows.zip` an. Darin liegen nur `Bleat & Tidy.exe` und der Ordner `assets`, mehr brauchen Spieler nicht. Die C-Laufzeit ist über [.cargo/config.toml](.cargo/config.toml) fest in die `.exe` eingebaut, und das Spiel öffnet kein Konsolenfenster. Dieser Build dauert deutlich länger als `cargo run --release`.

## Modelle bearbeiten

[Obstwiese.blend](art/Obstwiese.blend) enthält den Garten, die Tiere, das Gras und die Brombeeren als eigene Collections. Bevy lädt ihre glTF-Exporte aus [assets/models](assets/models). [build_garden.py](art/build_garden.py) erzeugt die Blender-Quelldatei und die fünf Spielmodelle neu und überschreibt diese Dateien. [render_portraits.py](art/render_portraits.py) rendert die beiden Tierporträts aus der geöffneten Quelldatei.

```sh
blender --background --python-exit-code 1 --python art/build_garden.py
blender --background art/Obstwiese.blend --python-exit-code 1 --python art/render_portraits.py
```

Öffne zum Bearbeiten des Windows-Spielsymbols `art/icon.blend`, rendere mit F12 und speichere das Renderbild als `art/icon.png`. Mit Pillow erzeugt `python art/make_icon.py art/icon.png` die sieben Größen für `art/icon.ico`. Der nächste Windows-Build bettet sie in die EXE ein. [Blender-Datei](art/icon.blend) · [Original-PNG](art/icon.png) · [Zeichenaufträge](zeichnen.md)

Die Spiellogik lässt sich mit `cargo test --locked` prüfen. Die Lizenzen für DM Serif Text und Barlow liegen neben den Schriftdateien in [assets/fonts](assets/fonts).
