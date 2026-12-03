# Zeichen- und Blender-Aufträge

Hier steht alles, was gezeichnet oder in Blender gebaut werden muss. Bis ein Auftrag geliefert ist, verwendet das Spiel einen Platzhalter. Ist er erledigt, wandert er nach unten zu „Erledigt“, und der Platzhalter fliegt raus.

## Offen

Alle Modelle bitte wie die Obstwiese bauen: eine Collection je Modell in [Obstwiese.blend](art/Obstwiese.blend) oder einer eigenen .blend-Datei daneben, Farben als Vertex-Farben aus der Palette in [build_garden.py](art/build_garden.py), beim Export zu einem einzigen Mesh zusammengefügt, glTF-Binärdatei mit Y nach oben nach `assets/models/`. Ein Meter in Blender ist ein Meter im Spiel. Wo etwas im Garten steht und wie groß es ist, legt [src/level.rs](src/level.rs) fest, denn danach richten sich die Kollisionen. Das Modell muss dazu passen, nicht umgekehrt.

### 2. Gartenmodell „Der Pfarrgarten“

- **Wofür:** Garten 2, die Blumen-Mechanik. Das Schaf muss um die Beete herummähen.
- **Platzhalter jetzt:** Quader, Zylinder und Kugeln (`Look::Shapes` in `LEVELS[1]`).
- **Liefern:** `assets/models/vicarage.glb`.
- **Inhalt:** Rasenplatte 20,26 × 11,84 m mit Erdkante wie die Obstwiese, Holzzaun rundum, eine niedrige Trockenmauer quer durch den Garten mit Lücke in der Mitte (Lage aus `walls`), zwei Bäume, eine Bank, ein kurzer Kiesweg und fünf Beete mit dunkler Erde (Lage und Radius aus `flowers`). In die Beete keine Blumen setzen, die stellt das Spiel einzeln auf (siehe Auftrag 6). Gern eine kleine Kirchen- oder Pfarrhauswand am oberen Rand als Kulisse.

### 3. Gartenmodell „Der Schrebergarten“

- **Wofür:** Garten 3, die Disteln-Mechanik.
- **Platzhalter jetzt:** Quader und Zylinder (`LEVELS[2]`).
- **Liefern:** `assets/models/allotment.glb`.
- **Inhalt:** Rasenplatte und Zaun wie oben, zwei Hecken mit je einer Lücke (`blocks`, die schmalen langen Rechtecke, etwa 0,9 m hoch), eine Gartenlaube, zwei Hochbeete und ein Komposthaufen (die übrigen `blocks` und `trees`). Keine Disteln einbauen, die kommen aus Auftrag 7.

### 4. Gartenmodell „Der Schlosspark“

- **Wofür:** Garten 4, die Mechanik mit dem hohen Gras.
- **Platzhalter jetzt:** Quader, Kegel und ein Zylinder als Brunnen (`LEVELS[3]`).
- **Liefern:** `assets/models/palace_park.glb`.
- **Inhalt:** Rasenplatte und Zaun, ein runder Brunnen mit Wasser in der Mitte (Radius 1,3 m), vier niedrige geschnittene Hecken und vier kleine Statuen auf Sockeln (Lage aus `blocks` und `trees`). Das hohe Gras kommt aus Auftrag 8, nicht ins Gartenmodell.

### 5. Gartenmodell „Der Vorgarten“

- **Wofür:** Garten 5, die Rasensprenger-Mechanik.
- **Platzhalter jetzt:** Quader, Kegel und Kugeln (`LEVELS[4]`).
- **Liefern:** `assets/models/front_garden.glb`.
- **Inhalt:** Rasenplatte und Zaun, eine Hausfront mit Terrasse am oberen Rand (der breite `block`), ein Plattenweg durch die Mitte (`bare`), zwei Bäume und zwei Gartenzwerge (die kleinen `trees`). Die Rasensprenger kommen aus Auftrag 9.

### 6. Blume

- **Wofür:** die Blumen in den Beeten des Pfarrgartens. Frisst das Schaf eine, ist der Sauber-Stern weg.
- **Platzhalter jetzt:** eine bunte Kugel je Blume.
- **Liefern:** drei Farbvarianten als `assets/models/flower_pink.glb`, `flower_yellow.glb` und `flower_white.glb`.
- **Gestaltung:** eine kleine Staude mit Blüten, etwa 0,35 m hoch und 0,5 m breit, Ursprung am Boden in der Mitte. Muss von oben schräg gut lesbar sein und sich klar vom Gras abheben.

### 7. Distelbusch

- **Wofür:** die Distelfelder, die das Schaf aufhalten und die Ziege frisst.
- **Platzhalter jetzt:** eine Gruppe violetter Kegel.
- **Liefern:** `assets/models/thistle.glb`.
- **Gestaltung:** ein Distelfeld mit 1 m Radius, mehrere stachelige Stängel mit violetten Köpfen, 0,6 bis 0,9 m hoch, Ursprung am Boden in der Mitte. Das Spiel skaliert es auf den Radius aus `level.rs` und lässt es beim Fressen schrumpfen.

### 8. Hohes Gras

- **Wofür:** die Flächen im Schlosspark, über die das Schaf zweimal muss.
- **Platzhalter jetzt:** der normale Grasbüschel, 2,4-mal so hoch und dunkler gefärbt.
- **Liefern:** `assets/models/tall_grass.glb`.
- **Gestaltung:** ein Büschel wie `grass.glb`, aber etwa doppelt so hoch, dichter und satter grün. Gleiche Grundfläche von 0,87 × 0,87 m, damit die Büschel lückenlos nebeneinanderstehen. Nach dem ersten Biss zeigt das Spiel den normalen Büschel.

### 9. Rasensprenger

- **Wofür:** die Sprenger im Vorgarten.
- **Platzhalter jetzt:** ein grauer Zylinder als Kopf, das Wasser als halbdurchsichtige blaue Scheibe.
- **Liefern:** `assets/models/sprinkler.glb` mit dem Sprengerkopf, etwa 0,3 m hoch. Das Wasser bleibt vorerst eine Scheibe aus dem Spiel. Wer Lust hat, liefert zusätzlich `sprinkler_spray.glb`: einen Wasserfächer mit 1 m Radius, den das Spiel auf den Radius des Sprengers skaliert.

### 10. Sterne im Abschlussbild

- **Wofür:** die Wertung nach einem Garten: geschafft, unter der Zielzeit, sauber.
- **Platzhalter jetzt:** Kreise, tonrot für verdient und grau für verpasst.
- **Liefern:** `assets/ui/star_on.png` und `assets/ui/star_off.png`, je 128 × 128 px mit transparentem Hintergrund.
- **Gestaltung:** ein Stern in Tonrot `#C26140` mit dunkelgrüner Kontur `#21382E`, der verpasste Stern als Umriss in der Linienfarbe `#C9CCB3`. Passend zur Schrift DM Serif Text in der Oberfläche. Die Sterne erscheinen auch klein (15 px) auf den Karten der Gartenauswahl.

### 11. Titel-Logo

- **Wofür:** den Schriftzug „Bleat & Tidy“ im Hauptmenü.
- **Platzhalter jetzt:** der Name in DM Serif Text, 64 px.
- **Liefern:** `assets/ui/logo.png`, etwa 900 × 300 px, transparenter Hintergrund.
- **Gestaltung:** der Schriftzug mit Schaf und Ziege, gern das Schaf hinter dem „B“ und die Ziege auf dem „&“. Dunkelgrün `#21382E` auf heller Karte `#FAF5E6`, Akzente in Tonrot. Muss auf 460 px Breite noch gut lesbar sein.

### 12. Vorschaubilder der Gärten

- **Wofür:** die Karten in der Gartenauswahl. Bisher stehen dort nur Name und eine Zeile Text.
- **Platzhalter jetzt:** keine Bilder.
- **Liefern:** `assets/ui/garden1.png` bis `garden5.png`, je 520 × 200 px.
- **Gestaltung:** ein Blick auf den jeweiligen Garten aus der Spielkamera, gerendert aus den Gartenmodellen (Aufträge 2 bis 5 und die Obstwiese), ohne Tiere. Kann warten, bis die Gartenmodelle fertig sind.

## Erledigt

### 1. Spielsymbol

Das Windows-Spielsymbol zeigt einen Schafkopf mit cremefarbener Wollhaube, dunkelgrüner Kontur und tonrotem Halstuch. Das Motiv hat rund fünf Prozent transparenten Rand. Die Größen 16 und 32 Pixel wurden neben anderen Anwendungssymbolen auf hellem und dunklem Grund geprüft.

- [Bearbeitbare Blender-Datei](art/icon.blend)
- [Transparentes PNG mit 1024 × 1024 Pixeln](art/icon.png)
- [Windows-Icon](art/icon.ico) mit 16, 24, 32, 48, 64, 128 und 256 Pixeln

Nach einer Änderung am PNG erzeugt `python art/make_icon.py art/icon.png` die ICO-Datei neu. Der nächste Windows-Build übernimmt sie in die EXE.
