# Zeichen- und Blender-Aufträge

Hier steht alles, was gezeichnet oder in Blender gebaut werden muss. Bis ein Auftrag geliefert ist, verwendet das Spiel einen Platzhalter. Ist er erledigt, wandert er nach unten zu „Erledigt“, und der Platzhalter fliegt raus.

Für neue Modelle gelten dieselben Maße und Farben wie für die Obstwiese. Je Modell gibt es eine Blender-Collection. Der Export verwendet Vertex-Farben und das binäre glTF-Format mit Y nach oben. Zusammengehörige Teile werden zu einem Mesh verbunden. Die drei Picknickgäste lassen sich einzeln bewegen und behalten deshalb je ein Mesh. Ein Meter in Blender entspricht einem Meter im Spiel. Lage und Größe von Mauern, Beeten und Hindernissen werden als benannte Blender-Empties in dieselbe GLB-Datei exportiert. [Palette der Obstwiese](art/build_garden.py) · [Markertypen](src/layout.rs)

## Offen

Die Aufträge 1 bis 29 sind geliefert. Alle fünfzehn Gärten sind spielbar. Die Küste bekommt mit den Aufträgen 30 bis 37 ihre eigenen Modelle, Kartenbilder und Klänge. [Weltplanung Alm](planung-alm.md) · [Weltplanung Küste](planung-kueste.md)

### 30. Gartenmodelle der Küste

- **Wofür:** die fünf Küstengärten 11 bis 15 (Welt 3, siehe [planung-kueste.md](planung-kueste.md)).
- **Platzhalter jetzt:** Wiese, Zaun und Hindernisse aus einfachen Formen. Die Marker liegen als Vorlagen in `assets/gardens/strand.gltf`, `salzwiese.gltf`, `seedeich.gltf`, `koog.gltf` und `hallig.gltf`, erzeugt von [art/kueste_markers.py](art/kueste_markers.py).
- **Liefern:** `assets/models/strand.glb` (28 × 16 m), `salzwiese.glb` (32 × 18 m), `seedeich.glb` (32 × 18 m), `koog.glb` (34 × 20 m) und `hallig.glb` (40 × 24 m), jeweils mit allen Markern der Vorlage. Neue Marker: `Gezeiten` (`takt`, `flut`), `Priel` (Quader, `springbar`), `Seetang` (Radius, `reichweite`, `kauzeit`), `Moewe` (Radius, `besetzt`), `Siel` und `Koog` (Quader).
- **Inhalt:** Dünen mit Strandkorb und Treibholz (11), Salzwiese mit Schlickprielen (12), grüner Seedeich mit Schafgattern und Deichkrone (13), eingedeichter Koog mit Sielhaus und Sieltor (14), Hallig mit Warft und Haus in der Mitte (15). Die Priele sind im Modell trockener Schlick, das Spiel legt das Wasser bei Flut darüber. Der Koog ist im Modell trockene Wiese, das Spiel flutet ihn bis zum Öffnen des Siels.
- **Einbau:** In [src/level.rs](src/level.rs) bei den Gärten 11 bis 15 `Look::Model` und den neuen Pfad eintragen.

### 31. Küstenkulisse

- **Wofür:** den Blick über den Zaun: Meer, Watt, Dünen, ein Leuchtturm in der Ferne.
- **Platzhalter jetzt:** die Leinen-Tischplatte der Dorfgärten unter einem hellen Seehimmel.
- **Liefern:** `assets/models/kueste_kulisse.glb`, ein Ring wie die Bergkulisse, der die größte Weide (40 × 24 m) freilässt, dazu die Himmelsfarbe als `sky_srgb`.

### 32. Möwen

- **Wofür:** die Möwenschwärme im Seedeich und auf der Hallig.
- **Platzhalter jetzt:** je fünf weiße Ellipsoide, die im Bogen fliegen.
- **Liefern:** `assets/models/gull.glb` mit zwei Meshes, sitzend (`Mesh0`) und fliegend mit ausgebreiteten Flügeln (`Mesh1`). Etwa 0,5 m lang, Ursprung unter dem Körper, Blick nach +Z. Das Spiel setzt fünf pro Schwarm in einen Kreis.

### 33. Küstenpflanzen

- **Wofür:** Gras, Unkraut und Blumen der Küste.
- **Platzhalter jetzt:** Dorfgras und Dorfblumen, für den Seetang die Latschenkiefer.
- **Liefern:** `coast_grass.glb` (kurzes Salzwiesengras) und `coast_grass_tall.glb` wie die Almgräser, `seaweed.glb` (Seetang im Spülsaum, flach, etwa 1 m breit, schrumpft beim Fressen), dazu drei Blumen als `marram.glb` (Strandhafer), `sea_lavender.glb` (Strandflieder) und `sea_aster.glb` (Strandaster), Maße wie die Dorfblumen.

### 34. Siel

- **Wofür:** die Schleuse, die die Ziege im Koog und auf der Hallig öffnet.
- **Platzhalter jetzt:** zwei Holzpfosten mit einem Brett.
- **Liefern:** das Sielhaus gehört ins Gartenmodell. Das bewegliche Sieltor kommt einzeln als `assets/models/sluice_gate.glb`, Ursprung an der Unterkante, damit das Spiel es beim Öffnen hochziehen kann.

### 35. Kartenillustration und Vorschaubilder der Küste

- **Wofür:** die dritte Seite der Gartenauswahl.
- **Platzhalter jetzt:** eine sandfarbene Fläche und schlichte Scheiben als Medaillons.
- **Liefern:** `assets/ui/map_kueste.png`, 1944 × 800 px, mit den fünf Stationen an denselben Stellen wie auf Dorf- und Almkarte (vom Strand über Salzwiese, Deich und Koog zur Hallig), dazu `garden11.png` bis `garden15.png`, je 520 × 200 px.

### 36. Krabbenkutter

- **Wofür:** das Abschlussbild nach der Hallig, wie der Almabtrieb nach der Gipfelalm.
- **Platzhalter jetzt:** das Picknick.
- **Liefern:** `assets/models/kutter.glb` als animierte Szene wie `almabtrieb.glb`: Der Kutter legt an der Warft ab und fährt mit Möwen im Gefolge hinaus. Dazu ein `Kai`-Marker in `hallig.glb`, an dem die Szene steht.

### 37. Klang der Küste

- **Wofür:** Musik und Geräusche der Küste.
- **Platzhalter jetzt:** die Gartenmusik des Dorfs, Bachrauschen in den Prielen, das Rollen des Heuballens für das Siel, Möwen sind stumm.
- **Liefern:** `music_kueste.wav` (nahtlos, ruhig, Akkordeon und Gitarre, ein Hauch Shanty), `waves.wav` (Brandung als Schleife), `gulls.wav` (kurzes Kreischen beim Auffliegen), `tide.wav` (Gluckern der auflaufenden Flut) und `sluice.wav` (Knarren des Sieltors mit ablaufendem Wasser).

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

### 16. Die fünf Almweiden

Kreuzzäune aus warmem Lärchenholz fassen die fünf Weiden ein. Ein `Weide`-Empty in jeder Blender-Szene gibt mit seiner X- und Z-Skalierung im GLB die halbe Spielfeldgröße an. Zwischen Blauschwingel und Borstgras stehen niedrige Frauenmantelrosetten. Höheres Almgras trägt verzweigte Rispen. Alle vier Modelle lassen sich Zelle für Zelle mähen. [Blender-Datei](art/Alm.blend) · [Almgras](assets/models/alm_grass.glb) · [Hohe Gräser](assets/models/alm_grass_tall.glb)

| Weide | Spielfläche | Landschaft und Marker |
| --- | --- | --- |
| [6 · Die Almwiese](assets/models/alm_wiese.glb) | 28 × 16 m | Ein Bach mit zwei schmalen Sprungstellen und einem Holzsteg. `Bach` trägt `springbar`, `Steg` markiert die Brücke und `Latsche` ihre beiden Zugänge. |
| [7 · Der Kuhweg](assets/models/kuhweg.glb) | 32 × 18 m | Zwei Kühe haben Rundwege, die dritte steht an der steinernen Tränke. Die durchnummerierten `Kuhweg`-Wegpunkte sind Kindobjekte ihrer jeweiligen `Kuh`. |
| [8 · Die Heuwiese](assets/models/heuwiese.glb) | 30 × 18 m | Kreuzholzzäune teilen die hohe Wiese in Koppeln. In drei Durchgängen sitzt je ein `Heuballen`-Marker. |
| [9 · Der Föhnhang](assets/models/foehnhang.glb) | 34 × 18 m | Vier Felsgruppen bieten Windschatten. Ein Windfähnchen steht über dem mittleren Felsen. Der gedrehte `Wind`-Marker trägt `takt`, `dauer` und `staerke`. |
| [10 · Die Gipfelalm](assets/models/gipfelalm.glb) | 40 × 24 m | Bach, Steg, drei Kühe, zwei Ballen und Föhn treffen vor dem Stall zusammen. `Glocke` steht am Läutepfosten, `Stall` auf dem freien Boden vor der Stalltür und `Tor` in der Öffnung für den Almabtrieb. |

### 17. Bergkulisse

Hinter den Weiden steigen Lärchenwald, graue Felsgrate und Schneefelder in drei Tiefenstaffeln an. Der Bergkranz lässt die gesamte Gipfelalm frei. Das helle Himmelsblau `#BBD9E0` steht als `sky_srgb` in den Szeneneigenschaften der GLB-Datei. [Blick von der Gipfelalm](art/alm.webp) · [Bergkulisse](assets/models/alm_kulisse.glb)

### 18. Weidekuh und Festkuh

Die Weidekuh misst vom Maul bis zum Schwanz 2,70 m. Die Festkuh ist für das geschmückte Tor des Almabtriebs 1,86 m lang. Beide stehen mit dem Ursprung unter dem Bauch auf dem Boden und schauen im GLB nach +Z. Sie tragen ein geflecktes Fell, kurze helle Hörner und eine Messingglocke. Die Festkuh trägt dazu einen Kranz aus Enzian, Margeriten und roten Blüten sowie bestickte Bänder. [Weidekuh](assets/models/cow.glb) · [Festkuh](assets/models/cow_festive.glb)

### 19. Heuballen

Der liegende Ballen misst rund 1,1 m im Durchmesser. Die Wicklung ist auf beiden Stirnflächen sichtbar. Zwei Schnüre halten das Heu, einzelne Halme stehen ab. Die Rollachse verläuft entlang der lokalen X-Achse, etwa 0,55 m über dem Bodenursprung. [Heuballen](assets/models/hay_bale.glb)

### 20. Enzian und Edelweiß

Über der grünen Blattrosette stehen blau oder violett gefaltete Enziankelche. Beim Edelweiß umgeben spitze, silbrige Hochblätter die goldene Blütenmitte. Die Stauden sind 34 bis 35 cm hoch. [Blauer Enzian](assets/models/gentian_blue.glb) · [Violetter Enzian](assets/models/gentian_violet.glb) · [Edelweiß](assets/models/edelweiss.glb)

### 21. Latschen-Gestrüpp

Die Bergkiefer wächst knapp einen Meter in die Breite. Aus gebogenen Ästen treiben kurze, dunkelgrüne Nadelbüschel. Der Bodenursprung bleibt beim Schrumpfen an Ort und Stelle. [Latschenkiefer](assets/models/scrub.glb)

### 22. Almkarte

Von der Sennhütte am Bach führt ein Weg durch die Heuwiesen zur Kapelle unter den Gipfeln. Die Illustration misst 1944 × 800 Pixel. Die fünf Stationsflächen sind für die Medaillons an den Positionen der Dorfkarte freigehalten. [Kartenillustration](assets/ui/map_alm.png)

### 23. Fünf Vorschaubilder

Die Aufnahmen zeigen Steg, Tränke, Heudurchgang, Windfahne und Gipfelstall an ihren tatsächlichen Positionen in den exportierten Modellen. Jedes Bild misst 520 × 200 Pixel. Das jeweilige Motiv sitzt im mittleren Quadrat für das runde Medaillon. [Almwiese](assets/ui/garden6.png) · [Kuhweg](assets/ui/garden7.png) · [Heuwiese](assets/ui/garden8.png) · [Föhnhang](assets/ui/garden9.png) · [Gipfelalm](assets/ui/garden10.png)

### 24. Almabtrieb

Eine Sennerin mit Wanderstab führt drei geschmückte Kühe in zehn Sekunden durchs bekränzte Tor. In der Blender-Szene **Almabtrieb** startet die Leertaste die Wiedergabe. Die vier Figuren haben eigene Wurzelobjekte. Der GLB-Clip `Almabtrieb` bewegt Beine, Köpfe, Glocken und Schwänze gemeinsam. Der gemeinsame Szenenursprung liegt in der Tormitte und passt auf den `Tor`-Marker der Gipfelalm. Für die spätere Wiedergabe in Bevy 0.20 gehören `Scene0` und `Animation0` mit dem Feature `gltf_animation` zusammen. [Animation ansehen](art/almabtrieb.webp) · [Animiertes GLB](assets/models/almabtrieb.glb) · [Blender-Datei](art/Alm.blend)

### 25. Klang der Alm

Ein ruhiger Walzer für Zither, Hackbrett und Akkordeon kehrt nach knapp 76 Sekunden zum ersten Takt zurück. Auch Bachrauschen, ferne Kuhglocken und Föhn sind als Schleifen angelegt. Muhen, Läuten am Pfosten und das Rollen des Heuballens sind einzelne Geräusche. Alle sieben Dateien liegen als 16-Bit-PCM-WAV vor. [Almwalzer](assets/audio/music_alm.wav) · [Bach](assets/audio/stream.wav) · [Ferne Kuhglocken](assets/audio/cowbells.wav) · [Muhen](assets/audio/moo.wav) · [Föhn](assets/audio/foehn.wav) · [Glockenpfosten](assets/audio/bell.wav) · [Heuballen](assets/audio/hay_roll.wav) · [Partitur und Klangerzeugung](art/make_alm_audio.py)

### 26. Symbol für das letzte Gras

Eine goldene Haferrispe ragt zwischen den gefalteten grünen Blättern hervor. Das transparente Porträt misst 128 × 128 Pixel. Die Papierblase am Bildrand zeigt es mit 44 × 44 Punkten, sobald mindestens 90 Prozent gemäht sind und alle übrigen Halme außerhalb des Bildes liegen. Ein Klick wählt das Schaf. [Grasporträt](assets/ui/last_grass.png) · [Blender-Vorlage](art/render_grass_icon.py)

### 27. Kuhweg und Größe der Weidekuh

Die zweite Kuh wendet vor der Hütte. Ihr fünfter Wegpunkt liegt bei X = 8,05 m und Z = 5,55 m, mit 1,73 m Abstand zur Hüttenwand. Alle fünf Stationen sind für die Kuh erreichbar. Die 2,70 m lange Weidekuh kommt in Originalgröße aus Blender und kann beim Grasen den Kopf samt Glocke senken. [Kuhweg](assets/models/kuhweg.glb) · [Weidekuh](assets/models/cow.glb) · [Blender-Datei](art/Alm.blend)

### 28. Sprungstellen im Bach

Auf Almwiese und Gipfelalm liegen an den beiden schmalen Furten je zwei helle Gneisplatten mit Quarzadern, eine pro Ufer. Zwei kleinere Steine ragen dazwischen aus dem Wasser. An den breiten Bachläufen bleiben die Ufer frei. Die vier Furten gehören zu den Gartenmodellen und folgen ihren ursprünglichen Bachmarkern. [Sprung im Spiel ansehen](art/bachfurt.webp) · [Almwiese](assets/models/alm_wiese.glb) · [Gipfelalm](assets/models/gipfelalm.glb)

### 29. Hütten-Marker so groß wie das Dach

Auf allen fünf Almweiden umfasst der `Block` der Sennhütte die äußersten Dachbalken. Er misst 3,66 × 2,82 m und trägt in Blender die Eigenschaft `dach`. Bevy berücksichtigt dort beim Laufen, Schieben und bei Föhnböen auch Kopf und Rumpf der Tiere. So kann die Ziege seitlich an den Schindeln entlanggehen. [Vergleich aus dem Spiel](art/dachkante.webp) · [Blender-Datei](art/Alm.blend)

Auf dem Kuhweg steht der vierte Wegpunkt der zweiten Kuh jetzt bei X = 8,90 m und Z = 0,70 m. Der kürzeste Abstand der Kuhwege zur Dachkante beträgt auf dieser Weide 1,23 m, auf der Gipfelalm 1,64 m. Gemessen ist die ganze Runde einschließlich der Strecken zwischen den Stationen. [Almwiese](assets/models/alm_wiese.glb) · [Kuhweg](assets/models/kuhweg.glb) · [Heuwiese](assets/models/heuwiese.glb) · [Föhnhang](assets/models/foehnhang.glb) · [Gipfelalm](assets/models/gipfelalm.glb)
