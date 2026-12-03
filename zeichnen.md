# Zeichen- und Blender-Aufträge

Hier steht alles, was gezeichnet oder in Blender gebaut werden muss. Bis ein Auftrag geliefert ist, verwendet das Spiel einen Platzhalter. Ist er erledigt, wandert er nach unten zu „Erledigt“, und der Platzhalter fliegt raus.

Für neue Modelle gelten dieselben Maße und Farben wie für die Obstwiese. Je Modell gibt es eine Blender-Collection. Der Export enthält ein zusammengefügtes Mesh mit Vertex-Farben im binären glTF-Format mit Y nach oben. Ein Meter in Blender entspricht einem Meter im Spiel. Lage und Größe von Mauern, Beeten und Hindernissen werden als benannte Blender-Empties in dieselbe GLB-Datei exportiert. [Palette der Obstwiese](art/build_garden.py) · [Markertypen](src/layout.rs)

## Offen

### 13. Picknick zum Abschluss

- **Wofür:** den Moment, in dem ein Garten fertig ist. Der Auftrag lautet ja, den Garten fürs Picknick herzurichten.
- **Platzhalter jetzt:** Schaf und Ziege drehen sich zur Kamera und hüpfen, dazu fliegt Konfetti. Nach 1,4 Sekunden erscheint das Sterne-Bild.
- **Liefern:** `assets/models/picnic.glb` mit Decke, Korb, Kuchen und Limonade (etwa 1,6 × 1,2 m) sowie zwei bis drei Gästen als eigene Collection `assets/models/guests.glb`, die von außen in den Garten kommen können. Ein Marker `Picknick` im jeweiligen Garten gibt an, wo die Decke liegt.
- **Gestaltung:** im Low-Poly-Stil der Tiere. Die Gäste als freundliche Tierfiguren, etwa ein Igel, ein Hase und eine Ente, damit sie zu Schaf und Ziege passen. Ein kurzes Winken oder Hüpfen als Animation wäre schön, ist aber kein Muss.

### 14. Musik (kein Zeichenauftrag, aber auch bestellt)

- **Wofür:** die Hintergrundmusik in Menüs und Gärten.
- **Platzhalter jetzt:** `assets/audio/music.wav`, ein aus Sinustönen erzeugtes Stück aus [make_music.py](art/make_music.py). 16 Takte in C-Dur bei 84 Schlägen pro Minute, nahtlos geloopt.
- **Liefern:** ein ruhiges, freundliches Gartenstück von 1 bis 2 Minuten, nahtlos loopbar, als `assets/audio/music.ogg` oder `.wav` (mono reicht, 22 oder 44 kHz). Gern eine zweite, noch ruhigere Fassung fürs Hauptmenü als `music_menu`.
- **Gestaltung:** akustisch und leicht, etwa Ukulele, Glockenspiel und weiche Streicher. Darf die Tiergeräusche nicht überdecken.

### 15. Gartenkarte

- **Wofür:** die Gartenauswahl. Die Gärten liegen als Stationen an einem Weg, das Schaf steht am nächsten offenen Garten.
- **Platzhalter jetzt:** eine hellgrüne Fläche mit runden Baumtupfern und einem Teich aus einfachen Formen.
- **Liefern:** `assets/ui/map.png`, 1944 × 800 px. Liegt die Datei da, nimmt das Spiel sie von selbst als Hintergrund, ohne Codeänderung.
- **Gestaltung:** eine gemalte Dorfkarte von schräg oben im Stil der Gartenmodelle: Wiesen, Bäume, ein Teich, Zäune, Häuschen, vielleicht eine Kirche beim Pfarrgarten und das Schloss beim Schlosspark. Ein Weg darf die Stationen verbinden; das Spiel legt seine Wegpunkte darüber.
- **Frei lassen:** An diesen Stellen liegen die runden Garten-Medaillons, je 224 px Durchmesser. Darunter folgen auf etwa 180 px Höhe der Name und die Sterne, dort bitte nur ruhiger Untergrund:

  | Garten | Mitte des Medaillons (x, y in px) |
  | --- | --- |
  | 1 Die Obstwiese | 214, 560 |
  | 2 Der Pfarrgarten | 583, 256 |
  | 3 Der Schrebergarten | 972, 528 |
  | 4 Der Schlosspark | 1361, 240 |
  | 5 Der Vorgarten | 1730, 496 |

  Die Werte stehen auch als Anteile in `SPOTS` in [src/map.rs](src/map.rs).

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

Für den Gartenauftrag, die Zeit und die Sauberkeit erscheint je ein Stern. Der verdiente Stern ist tonrot mit dunkelgrüner Kontur, beim verpassten Stern bleibt die Mitte transparent. Beide PNGs messen 128 × 128 Pixel und zeigen auf den Auswahlkarten in 15 Pixeln die bisher verdienten Sterne. [Verdient](assets/ui/star_on.png) · [Verpasst](assets/ui/star_off.png) · [Zeichenvorlage](art/make_stars.py)

Die vier Gartenkulissen und die sechs einzeln gesetzten Modelle liegen in einer bearbeitbaren Blender-Datei mit einer Szene und einer Collection je Modell. Die Marker derselben Szenen liefern dem Spiel Positionen, Radien und Sprengertakte. [Blender-Datei](art/Gaerten.blend) · [Blender-Skript](art/build_gardens.py) · [Marker-Export](art/export_models.py)

### 11. Titel-Logo

Im Schriftzug stehen Schaf und Ziege auf den grasbewachsenen Buchstaben. Das tonrote Und-Zeichen trägt die Ziege. Die transparente Grafik misst 900 × 300 Pixel. Die Blender-Datei enthält die Tiere, den bearbeitbaren Schriftzug in DM Serif Text und die Kamera. [Menülogo](assets/ui/logo.png) · [Blender-Datei](art/logo.blend)

### 12. Vorschaubilder der Gärten

Jede Auswahlkarte zeigt einen Ausschnitt aus der Spielkamera mit 520 × 200 Pixeln. Für die Aufnahmen waren die beiden Spielfiguren, ihre Markierungen und die Oberfläche ausgeblendet. [Obstwiese](assets/ui/garden1.png) · [Pfarrgarten](assets/ui/garden2.png) · [Schrebergarten](assets/ui/garden3.png) · [Schlosspark](assets/ui/garden4.png) · [Vorgarten](assets/ui/garden5.png)
