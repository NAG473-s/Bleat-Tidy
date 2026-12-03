# Zeichen- und Blender-Aufträge

Hier steht alles, was gezeichnet oder in Blender gebaut werden muss. Bis ein Auftrag geliefert ist, verwendet das Spiel einen Platzhalter. Ist er erledigt, wandert er nach unten zu „Erledigt“, und der Platzhalter fliegt raus.

Für neue Modelle gelten dieselben Maße und Farben wie für die Obstwiese. Je Modell gibt es eine Blender-Collection. Der Export enthält ein zusammengefügtes Mesh mit Vertex-Farben im binären glTF-Format mit Y nach oben. Ein Meter in Blender entspricht einem Meter im Spiel. Lage und Größe von Mauern, Beeten und Hindernissen folgen den Gartendaten. [Palette der Obstwiese](art/build_garden.py) · [Gartendaten](src/level.rs)

## Offen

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

### 2. Gartenmodell „Der Pfarrgarten“

Die Trockenmauer lässt in der Mitte Platz für die Brombeeren. Eine kleine Kapelle mit Glocke, zwei Bäume, die Bank und der Kiesweg rahmen die fünf runden Blumenbeete ein. Das Spiel setzt jede Blume einzeln in die Erde. [Gartenmodell](assets/models/vicarage.glb)

### 3. Gartenmodell „Der Schrebergarten“

Zwei Hecken teilen die Kleingärten. In ihren Durchgängen wachsen die Disteln, die die Ziege abfrisst. Zur Laube gehören zwei Hochbeete mit Kohl und Möhren sowie ein Kompostkasten. [Gartenmodell](assets/models/allotment.glb)

### 4. Gartenmodell „Der Schlosspark“

Acht Wasserstrahlen fallen aus der oberen Brunnenschale ins Becken. Vier geschnittene Hecken und vier steinerne Widder auf Sockeln stehen symmetrisch um den Brunnen. [Gartenmodell](assets/models/palace_park.glb)

### 5. Gartenmodell „Der Vorgarten“

Vor dem Haus mit grünen Fensterläden liegen eine Terrasse und ein versetzter Plattenweg. Zwei Birnbäume und zwei Gartenzwerge stehen an den Positionen der Hindernisse. [Gartenmodell](assets/models/front_garden.glb)

### 6. Blume

Die drei Stauden tragen rosa, gelbe oder weiße Blüten. Sie sind rund 35 cm hoch. Frisst das Schaf eine Staude, verschwindet sie aus dem Beet. [Rosa](assets/models/flower_pink.glb) · [Gelb](assets/models/flower_yellow.glb) · [Weiß](assets/models/flower_white.glb)

### 7. Distelbusch

Der Busch hat gezähnte Blätter und violette Blütenköpfe. Sein Grundradius beträgt einen Meter. Das Spiel passt ihn an jedes Distelfeld an und lässt ihn beim Knabbern der Ziege schrumpfen. [Distelmodell](assets/models/thistle.glb)

### 8. Hohes Gras

Auf einer 87 × 87 cm großen Kachel wachsen lange, sattgrüne Halme mit Ähren. Nach dem ersten Biss erscheint der kurze Grasbüschel, nach dem zweiten die gemähte Fläche. [Hohes Gras](assets/models/tall_grass.glb)

### 9. Rasensprenger

Ein grüner Standfuß trägt den drehbaren Messingkopf mit zwei roten Düsen. Die blaue Wasserfläche zeigt im Spiel die Reichweite des laufenden Sprengers. [Sprengerkopf](assets/models/sprinkler.glb)

### 10. Sterne im Abschlussbild

Für den Gartenauftrag, die Zeit und die Sauberkeit erscheint je ein Stern. Der verdiente Stern ist tonrot mit dunkelgrüner Kontur, beim verpassten Stern bleibt die Mitte transparent. Beide PNGs messen 128 × 128 Pixel. [Verdient](assets/ui/star_on.png) · [Verpasst](assets/ui/star_off.png) · [Zeichenvorlage](art/make_stars.py)

Die vier Gartenkulissen und die sechs einzeln gesetzten Modelle liegen in einer bearbeitbaren Blender-Datei mit einer Szene und einer Collection je Modell. Die Maße folgen den Positionen und Radien des Spiels. [Blender-Datei](art/Gaerten.blend) · [Blender-Skript](art/build_gardens.py) · [Gartendaten](src/level.rs)
