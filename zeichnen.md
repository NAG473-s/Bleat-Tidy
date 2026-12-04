# Zeichen- und Blender-Aufträge

Hier steht alles, was gezeichnet oder in Blender gebaut werden muss. Bis ein Auftrag geliefert ist, verwendet das Spiel einen Platzhalter. Ist er erledigt, wandert er nach unten zu „Erledigt“, und der Platzhalter fliegt raus.

Für neue Modelle gelten dieselben Maße und Farben wie für die Obstwiese. Je Modell gibt es eine Blender-Collection. Der Export verwendet Vertex-Farben und das binäre glTF-Format mit Y nach oben. Zusammengehörige Teile werden zu einem Mesh verbunden. Die drei Picknickgäste lassen sich einzeln bewegen und behalten deshalb je ein Mesh. Ein Meter in Blender entspricht einem Meter im Spiel. Lage und Größe von Mauern, Beeten und Hindernissen werden als benannte Blender-Empties in dieselbe GLB-Datei exportiert. [Palette der Obstwiese](art/build_garden.py) · [Markertypen](src/layout.rs)

## Offen

Im Spiel sind die fünf Dorfgärten, die Almwiese und der Kuhweg eingebaut. Die Spielregeln und die Freischaltung der Alm sind in der [Weltplanung](planung-alm.md) beschrieben.

### 26. Symbol für das letzte Gras

- **Wofür:** die Blase am Bildrand, die ab 90 Prozent gemähter Wiese zum nächsten übrigen Halm zeigt, wenn keiner im Bild ist. Ein Klick darauf wählt das Schaf.
- **Platzhalter jetzt:** das Wort „Gras“ in der Blase.
- **Liefern:** `assets/ui/last_grass.png`, 128 × 128 px mit transparentem Hintergrund. Das Spiel zeigt es mit 44 × 44 Punkten in der runden Papierblase, genau wie die Porträts von Schaf und Ziege. Liegt die Datei da, nimmt das Spiel sie von selbst.
- **Gestaltung:** ein Grasbüschel mit goldenen Spitzen im Stil der Porträts, passend zu den golden leuchtenden letzten Halmen im Spiel.

### 27. Kuhweg: Wegpunkt in der Hütte und Größe der Kuh

- **Wofür:** die Runde der zweiten Kuh im Kuhweg.
- **Jetzt:** `Kuhweg.005` von `Kuh.002` liegt bei (10,1 | 5,9) im `Block.001` der Hütte. Dort hat keine Kuh Platz, das Spiel lässt den Punkt weg, und die Kuh läuft von (10,1 | 0,7) schräg zurück zum ersten Wegpunkt.
- **Liefern:** den Wegpunkt in `art/Alm.blend` so setzen, dass die Kuh die Hütte umrundet oder vor ihr wendet, mit gut einem Meter Abstand zu Hütte und Zaun. Dann `kuhweg.glb` neu exportieren.
- **Größe:** Das Spiel zeichnet die Kühe 1,45-mal so groß wie geliefert (`COW_SCALE` in [src/garden.rs](src/garden.rs)), weil Schaf und Ziege im Spiel größer sind als in echt und die Kuh sonst kleiner als das Schaf wäre. Wird `cow.glb` in Blender auf etwa 2,7 m Länge gebracht, kommt `COW_SCALE` auf 1.

### 28. Sprungstellen im Bach erkennbar machen

- **Wofür:** die schmalen Bachstellen der Almwiese (und später der Gipfelalm), an denen die Ziege über den Bach springt. Beim Spielen sind sie bisher kaum vom übrigen Bach zu unterscheiden.
- **Platzhalter jetzt:** je zwei helle, flache Trittsteine an beiden Ufern jeder Sprungstelle, die das Spiel selbst setzt (`jump_stones` in [src/meadow.rs](src/meadow.rs)).
- **Liefern:** `alm_wiese.glb` und `gipfelalm.glb` neu, mit gleichen Markern. An jedem `Bach` mit `springbar` soll man die Stelle auf einen Blick sehen: Der Bach wird dort sichtbar schmal, an beiden Ufern liegt je ein großer flacher Absprungstein, gern mit ein paar Steinen im Wasser dazwischen. An den breiten Abschnitten keine solchen Steine, damit sie nicht wie Sprungstellen wirken.
- **Einbau:** Sind die Steine im Modell, entfallen die Platzhalter: in `build_level` die Schleife über `jump_stones` streichen.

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

Kreuzzäune aus warmem Lärchenholz fassen die fünf Weiden ein. Ein `Weide`-Empty in jeder Blender-Szene gibt mit seiner X- und Z-Skalierung im GLB die halbe Spielfeldgröße an. Kurzer Blauschwingel und höheres, rispentragendes Almgras liegen als eigene Modelle vor, damit sich die Wiese Zelle für Zelle mähen lässt. [Blender-Datei](art/Alm.blend) · [Almgras](assets/models/alm_grass.glb) · [Hohe Gräser](assets/models/alm_grass_tall.glb)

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

Beide Kühe sind rund 1,86 m lang, stehen mit dem Ursprung unter dem Bauch auf dem Boden und schauen im GLB nach +Z. Sie tragen ein geflecktes Fell, kurze helle Hörner und eine Messingglocke. Die Festkuh trägt dazu einen Kranz aus Enzian, Margeriten und roten Blüten sowie bestickte Bänder. [Weidekuh](assets/models/cow.glb) · [Festkuh](assets/models/cow_festive.glb)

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
