# Zeichen- und Blender-Aufträge

Hier steht alles, was gezeichnet oder in Blender gebaut werden muss. Bis ein Auftrag geliefert ist, verwendet das Spiel einen Platzhalter. Ist er erledigt, wandert er nach unten zu „Erledigt“, und der Platzhalter fliegt raus.

Für neue Modelle gelten dieselben Maße und Farben wie für die Obstwiese. Je Modell gibt es eine Blender-Collection. Der Export verwendet Vertex-Farben und das binäre glTF-Format mit Y nach oben. Zusammengehörige Teile werden zu einem Mesh verbunden. Die drei Picknickgäste lassen sich einzeln bewegen und behalten deshalb je ein Mesh. Ein Meter in Blender entspricht einem Meter im Spiel. Lage und Größe von Mauern, Beeten und Hindernissen werden als benannte Blender-Empties in dieselbe GLB-Datei exportiert. [Palette der Obstwiese](art/build_garden.py) · [Markertypen](src/layout.rs)

## Offen

Die folgenden Aufträge gehören zu Welt 2, der Alm. Hintergrund, Mechaniken und Skizzen stehen in [planung-alm.md](planung-alm.md). Die Alm-Weiden sind größer als die Dorfgärten; ihre Fläche gibt ein `Weide`-Marker an (Würfel, Skalierung = halbe Breite und Tiefe). Neue Markertypen sind dort beschrieben und kommen beim Umsetzen in [src/layout.rs](src/layout.rs).

### 16. Gartenmodelle der Alm

- **Wofür:** die fünf Alm-Gärten 6 bis 10.
- **Platzhalter jetzt:** noch keiner. Die Gärten entstehen zuerst als einfache Formen aus Marker-Dateien.
- **Liefern:** `assets/models/alm_wiese.glb` (28 × 16 m), `kuhweg.glb` (32 × 18 m), `heuwiese.glb` (30 × 18 m), `foehnhang.glb` (34 × 18 m) und `gipfelalm.glb` (40 × 24 m), jeweils mit allen Markern.
- **Inhalt:** Bergwiese mit Kreuzzaun aus Holz, Felsbrocken, Lärchen, Almhütte, Bach mit Steg (Garten 6 und 10), Tränke (Garten 7), Koppeln mit Durchgängen (Garten 8), Felsen als Windschutz (Garten 9), Stall und Kuhglocke am Pfosten (Garten 10). Neue Marker: `Weide`, `Bach` (mit Eigenschaft `springbar`), `Steg`, `Latsche`, `Kuh` mit Wegpunkten als Kind-Objekten, `Heuballen`, `Wind`, `Glocke`, `Stall`.
- **Gestaltung:** Grüntöne der Alm, etwas kühler und satter als im Dorf, graue Felsen, warmes Holz.

### 17. Bergkulisse

- **Wofür:** den Blick über den Zaun hinaus: Berge, Wald und Himmel um jede Alm-Weide.
- **Platzhalter jetzt:** die beige Fläche der Dorfgärten.
- **Liefern:** `assets/models/alm_kulisse.glb`, ein Ring aus Bergen und Waldstücken, der auch um die größte Weide (40 × 24 m) reicht, dazu eine Himmelsfarbe für den Hintergrund.
- **Gestaltung:** Low-Poly-Gipfel mit Schneekappen in der Ferne, davor Almen und Wald. Darf nicht von der Weide ablenken.

### 18. Kuh

- **Wofür:** die Kühe ab Garten 7 und den Almabtrieb.
- **Platzhalter jetzt:** keiner.
- **Liefern:** `assets/models/cow.glb` mit Glocke um den Hals und `cow_festive.glb` mit Blumenkranz für den Almabtrieb. Etwa 2 m lang, Ursprung unter dem Bauch, Blick nach +Z wie Schaf und Ziege.
- **Gestaltung:** im Low-Poly-Stil von Schaf und Ziege, braun-weiß gefleckt, freundlich.

### 19. Heuballen

- **Wofür:** die schiebbaren Ballen ab Garten 8.
- **Platzhalter jetzt:** keiner.
- **Liefern:** `assets/models/hay_bale.glb`, ein runder Ballen mit etwa 1,1 m Durchmesser, liegend, Ursprung am Boden in der Mitte.
- **Gestaltung:** goldgelb mit sichtbarer Wicklung, gern ein paar lose Halme.

### 20. Enzian

- **Wofür:** die Almblumen in den Beeten, die das Schaf nicht fressen darf.
- **Platzhalter jetzt:** die Dorfblumen.
- **Liefern:** zwei oder drei Varianten als `assets/models/gentian_blue.glb`, `gentian_violet.glb` und gern `edelweiss.glb`, Maße wie die Dorfblumen.
- **Gestaltung:** tiefblaue Kelche, klar vom Gras unterscheidbar.

### 21. Latschen-Gestrüpp

- **Wofür:** das Gestrüpp, das den Steg versperrt und das die Ziege frisst. Es ersetzt auf der Alm die Brombeeren.
- **Platzhalter jetzt:** die Brombeere.
- **Liefern:** `assets/models/scrub.glb`, etwa 1 m breit, Ursprung am Boden in der Mitte. Das Spiel lässt es beim Fressen schrumpfen.
- **Gestaltung:** niedrige, dichte Bergkiefer mit dunkelgrünen Nadelbüscheln.

### 22. Kartenillustration der Alm

- **Wofür:** die zweite Seite der Gartenauswahl.
- **Platzhalter jetzt:** einfache Formen wie anfangs bei der Dorfkarte.
- **Liefern:** `assets/ui/map_alm.png`, 1944 × 800 px. Die fünf Medaillons liegen an denselben Stellen wie auf der Dorfkarte (Tabelle bei Auftrag 15), damit die Karte mit dem bekannten Ablauf funktioniert.
- **Gestaltung:** eine gemalte Almlandschaft, unten die Hütte, oben die Gipfel, der Weg schlängelt sich bergauf.

### 23. Vorschaubilder der Alm-Gärten

- **Wofür:** Medaillons und Infoleiste der Almkarte.
- **Platzhalter jetzt:** keine.
- **Liefern:** `assets/ui/garden6.png` bis `garden10.png`, je 520 × 200 px, wie die Dorfgärten. Kann warten, bis die Modelle stehen.

### 24. Almabtrieb

- **Wofür:** das Abschlussbild nach Garten 10, das Gegenstück zum Picknick.
- **Platzhalter jetzt:** der Jubel mit Konfetti.
- **Liefern:** eine kleine Szene mit den geschmückten Kühen (Auftrag 18), die im Gänsemarsch durchs Tor ziehen, die Sennerin vorneweg. Gern als Collection mit einzeln beweglichen Figuren wie die Picknickgäste.

### 25. Klang der Alm (kein Zeichenauftrag, aber auch bestellt)

- **Wofür:** Musik und Umgebungsgeräusche auf der Alm.
- **Platzhalter jetzt:** die Gartenmusik und die vorhandenen Töne.
- **Liefern:** ein Almstück als `assets/audio/music_alm.wav` (nahtlos loopbar, Zither, Hackbrett oder Akkordeon, ruhig), dazu kurze Töne für Bachrauschen (Schleife), Kuhglocken in der Ferne (Schleife), Muhen, Föhnrauschen, Glockenläuten und das dumpfe Rollen eines Heuballens.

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
