# Zeichen- und Blender-Aufträge

Hier steht alles, was gezeichnet oder in Blender gebaut werden muss. Bis ein Auftrag geliefert ist, verwendet das Spiel einen Platzhalter. Ist er erledigt, wandert er nach unten zu „Erledigt“, und der Platzhalter fliegt raus.

Für neue Modelle gelten dieselben Maße und Farben wie für die Obstwiese. Je Modell gibt es eine Blender-Collection. Der Export verwendet Vertex-Farben und das binäre glTF-Format mit Y nach oben. Zusammengehörige Teile werden zu einem Mesh verbunden. Die drei Picknickgäste lassen sich einzeln bewegen und behalten deshalb je ein Mesh. Ein Meter in Blender entspricht einem Meter im Spiel. Lage und Größe von Mauern, Beeten und Hindernissen werden als benannte Blender-Empties in dieselbe GLB-Datei exportiert. [Palette der Obstwiese](art/build_garden.py) · [Markertypen](src/layout.rs)

## Offen

Alle bisherigen Aufträge sind im Spiel.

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

Zwischen gebogenen Halmen stehen goldene Haferähren. Nach dem ersten Biss bleibt zwischen Klee und Schwingel kurzes Wiesengras stehen. Der zweite Biss legt die Stoppeln und den richtungsabhängigen Mähstreifen frei. [Ährengras](assets/models/tall_grass.glb) · [Klee](assets/models/grass_clover.glb) · [Stoppeln](assets/models/stubble.glb)

### 9. Rasensprenger

Ein grüner Standfuß trägt den drehbaren Messingkopf mit zwei roten Düsen. Fünf rotierende Wasserbögen überspannen die nasse Fläche, die vor dem Einschalten kurz pulsiert. [Sprengerkopf](assets/models/sprinkler.glb)

### 10. Sterne im Abschlussbild

Für den Gartenauftrag, die Zeit und die Sauberkeit erscheint je ein Stern. Der verdiente Stern ist tonrot mit dunkelgrüner Kontur, beim verpassten Stern bleibt die Mitte transparent. Beide PNGs messen 128 × 128 Pixel und zeigen auf der Gartenkarte in 18 Pixeln die bisher verdienten Sterne. [Verdient](assets/ui/star_on.png) · [Verpasst](assets/ui/star_off.png) · [Zeichenvorlage](art/make_stars.py)

Die vier Gartenkulissen und ihre einzeln gesetzten Modelle liegen in einer bearbeitbaren Blender-Datei mit einer Szene und einer Collection je Modell. Die Marker derselben Szenen liefern dem Spiel Positionen, Radien und Sprengertakte. [Blender-Datei](art/Gaerten.blend) · [Blender-Skript](art/build_gardens.py) · [Marker-Export](art/export_models.py)

### 11. Titel-Logo

Im Schriftzug stehen Schaf und Ziege auf den grasbewachsenen Buchstaben. Das tonrote Und-Zeichen trägt die Ziege. Die transparente Grafik misst 900 × 300 Pixel. Die Blender-Datei enthält die Tiere, den bearbeitbaren Schriftzug in DM Serif Text und die Kamera. [Menülogo](assets/ui/logo.png) · [Blender-Datei](art/logo.blend)

### 12. Vorschaubilder der Gärten

Jede Auswahlkarte zeigt einen Ausschnitt aus der Spielkamera mit 520 × 200 Pixeln. Für die Aufnahmen waren die beiden Spielfiguren, ihre Markierungen und die Oberfläche ausgeblendet. [Obstwiese](assets/ui/garden1.png) · [Pfarrgarten](assets/ui/garden2.png) · [Schrebergarten](assets/ui/garden3.png) · [Schlosspark](assets/ui/garden4.png) · [Vorgarten](assets/ui/garden5.png)


### 13. Picknick zum Abschluss

In jedem Garten markiert ein Blender-Empty namens `Picknick` den Platz für die karierte Decke, den geflochtenen Korb, Beerenkuchen und Limonade. Schaf und Ziege gehen zur Decke. Hase, Igel und Ente kommen nacheinander vom Gartenrand dazu. Die Kamera fährt näher heran und hält die Tiere neben der Sternekarte im Bild. [Picknick](assets/models/picnic.glb) · [Gäste](assets/models/guests.glb) · [Blender-Datei](art/Picknick.blend)

### 14. Gartenmusik

Die Gartenweise im Sechsachteltakt dauert gut 80 Sekunden. Gezupfte Saiten führen die Melodie, dazu kommen eine weiche Streichstimme und einzelne Glockenspieltöne. In den Menüs und in der Pause erklingt eine leisere Fassung. Beide kehren mit ausklingenden Tönen an den Anfang zurück. [Gartenfassung](assets/audio/music.wav) · [Menüfassung](assets/audio/music_menu.wav) · [Partitur und Klangerzeugung](art/make_music.py)


### 15. Gartenkarte

Die illustrierte Dorfkarte misst 1944 × 800 Pixel. Apfelbäume, Kapelle, Laube, Schloss und die Häuser am Dorfteich umgeben die fünf Stationen. Das Spiel setzt die Medaillons, den gepunkteten Weg, die Sterne und das Schaf auf die Karte. [Dorfkarte](assets/ui/map.png) · [Positionen im Spiel](src/map.rs)
