# Zeichen- und Blender-Aufträge

Hier steht alles, was gezeichnet oder in Blender gebaut werden muss. Bis ein Auftrag geliefert ist, verwendet das Spiel einen Platzhalter. Ist er erledigt, wandert er nach unten zu „Erledigt“, und der Platzhalter fliegt raus.

Für neue Modelle gelten dieselben Maße und Farben wie für die Obstwiese. Je Modell gibt es eine Blender-Collection. Der Export verwendet Vertex-Farben und das binäre glTF-Format mit Y nach oben. Zusammengehörige Teile werden zu einem Mesh verbunden. Die drei Picknickgäste lassen sich einzeln bewegen und behalten deshalb je ein Mesh. Ein Meter in Blender entspricht einem Meter im Spiel. Lage und Größe von Mauern, Beeten und Hindernissen werden als benannte Blender-Empties in dieselbe GLB-Datei exportiert. [Palette der Obstwiese](art/build_garden.py) · [Markertypen](src/layout.rs)

## Offen

Welt 5, der Frühling, und Welt 6, der Sommer, spielen mit Platzhaltern, bis diese neunzehn Aufträge geliefert sind. Die 44 Aufträge der ersten vier Welten sind erledigt. [Weltplanung Sommer](planung-sommer.md) · [Weltplanung Frühling](planung-fruehling.md) · [Weltplanung Alm](planung-alm.md) · [Weltplanung Küste](planung-kueste.md) · [Weltplanung Winter](planung-winter.md)

### 45. Die fünf Frühlingsgärten

- **Wofür:** die Gartenmodelle von Garten 21 bis 25: Löwenzahnwiese (28 × 16 m), Lämmerweide (30 × 18 m), Aprilgarten (32 × 18 m), Lämmerpferch (34 × 20 m) und Maiwiese (40 × 24 m).
- **Platzhalter:** einfache Formen (`Look::Shapes`): grüne Fläche, Lattenzaun, Hecken als Quader, Kugelbäume. Die Pferche sind vier Bretterwände mit zwei Pfosten am Schlupf, die feuchten Senken dunkelgrüne Flächen.
- **Liefern:** `assets/models/loewenzahnwiese.glb`, `laemmerweide.glb`, `aprilgarten.glb`, `laemmerpferch.glb` und `maiwiese.glb`, jedes mit den Markern seiner Vorlage in `assets/gardens/` (gleicher Name, `.gltf`). Zu sehen sein müssen: der Pferchzaun mit einem Lämmerschlupf, durch den sichtbar kein Schaf passt (an jedem `Schlupf`-Marker), die feuchten Senken als satteres, dunkleres Grün mit Pfützen (`Wuchs`), blühende Obstbäume (`Baum`), Hecken (`Block`) und auf der Maiwiese der Maibaum in der Mitte. Die neuen Markertypen stehen in [planung-fruehling.md](planung-fruehling.md).
- **Einbau:** in [src/level.rs](src/level.rs) bei den fünf Gärten `look: Look::Model(...)` und `markers` auf das GLB setzen. Zaun und Senken in `meadow::shapes` entfallen dann von selbst.

### 46. Lamm

- **Wofür:** die Lämmer, die warten, neben dem Schaf herlaufen und im Pferch grasen. Bis zu vier je Garten.
- **Platzhalter:** das Schafmodell auf halber Größe.
- **Liefern:** `assets/models/lamb.glb`, etwa 60 cm lang, ein Mesh, mit den Formschlüsseln des Schafs in derselben Reihenfolge (Schritt links, Schritt rechts, Kopf senken, `Chew`). Wartende Lämmer hüpfen auf der Stelle, das macht das Spiel.
- **Einbau:** in `meadow::setup` `Kit::lamb` auf das neue Modell zeigen lassen und `LAMB_SIZE` auf 1 setzen.

### 47. Pusteblume

- **Wofür:** der Löwenzahn mit Samenkugel, den die Ziege frisst und der sich aussät.
- **Platzhalter:** das Distelmodell. Die fliegenden Schirmchen sind die weißen Flocken des Schneefalls.
- **Liefern:** `assets/models/dandelion.glb` mit Grundradius 1 m (das Spiel skaliert auf den Marker, meist 0,7 m) und drei Formschlüsseln zum Abfressen wie bei der Distel. Dazu ein einzelnes Schirmchen als `assets/models/dandelion_seed.glb`, etwa 8 cm, und abgerissene Stängel als fünftes Mesh in `assets/models/browse_clippings.glb`.
- **Einbau:** in `meadow::build_level` und `meadow::scatter` bekommt `WeedKind::Dandelion` sein eigenes Mesh, in `meadow::spring_weather` ersetzt das Schirmchen die Flocke.

### 48. Frühlingsgras und Frühlingsblumen

- **Wofür:** die Pflanzen der Welt: kurzes Gras, hohes Gras nach dem Regen, Stoppeln und drei Blumen für die Beete.
- **Platzhalter:** die Pflanzen des Dorfs.
- **Liefern:** `assets/models/spring_grass.glb` mit drei Meshes (frisches Gras, eins mit Gänseblümchen, eins mit Klee), `spring_grass_tall.glb`, `spring_stubble.glb` sowie `tulip.glb`, `daffodil.glb` und `crocus.glb`. Maße und Aufbau wie bei den Winterpflanzen.
- **Einbau:** in `meadow::setup` eine `Flora` für den Frühling anlegen und in `Kit::flora` zurückgeben.

### 49. Frühlingskulisse

- **Wofür:** die Umgebung hinter dem Zaun: blühende Obstwiesen, Fachwerkdorf, frisches Grün.
- **Platzhalter:** das Leinentuch der Dorfgärten unter einem hellgrünen Himmel.
- **Liefern:** `assets/models/fruehling_kulisse.glb`. Die Kulisse lässt die 40 × 24 Meter große Maiwiese frei und wird für kleinere Gärten zusammengeschoben wie im Winter. Himmelsfarbe `#CDE4D2`, oder eine bessere in der Blender-Szene.
- **Einbau:** in `meadow::setup` zur Liste der Kulissen hinzufügen, in `meadow::build_level` die Zeile entfernen, die den Frühling auf das Leinentuch stellt, und die Skalierung des Winters übernehmen.

### 50. Regentropfen

- **Wofür:** der Schauer im Aprilgarten und auf der Maiwiese.
- **Platzhalter:** blaue Kügelchen, die schräg fallen.
- **Liefern:** `assets/models/raindrop.glb`, ein schmaler Tropfen von etwa 12 cm, und wenn gewünscht ein Spritzer für den Aufprall.
- **Einbau:** in `meadow::spring_weather` das Mesh der Tropfen tauschen.

### 51. Frühlingskarte und Medaillons

- **Wofür:** die fünfte Seite der Gartenkarte und die Vorschaubilder der fünf Gärten.
- **Platzhalter:** hellgrüner Grund ohne Bild, die Stationen sind einfarbige Scheiben.
- **Liefern:** `assets/ui/map_fruehling.png` mit 1944 × 800 Pixeln, die fünf Stationen an denselben Stellen wie auf den anderen Karten. Dazu `assets/ui/garden21.png` bis `garden25.png` mit je 520 × 200 Pixeln.
- **Einbau:** Die Karte zeigt die Bilder, sobald die Dateien da sind. Danach die Ausnahme für den Frühling im Test `each_world_has_its_own_page_of_gardens` in [src/map.rs](src/map.rs) entfernen.

### 52. Maifest

- **Wofür:** der Abschluss der Maiwiese, wie Almabtrieb, Kutter und Winterfest.
- **Platzhalter:** das Picknick.
- **Liefern:** `assets/models/maifest.glb` als animierte Szene von etwa neun Sekunden: Bänder am Maibaum, die Lämmer springen im Kreis, die Gäste kommen dazu. Die Szene beginnt an einem `Maifest`-Marker im Modell der Maiwiese.
- **Einbau:** wie das Winterfest: Marker in [src/layout.rs](src/layout.rs) lesen, `Finale::load` in `meadow::setup`, Wartezeit der Wertung in `hud::dialog_open`.

### 53. Klang des Frühlings

- **Wofür:** Musik und Geräusche der Welt.
- **Platzhalter:** die Dorfmusik. Das Lamm blökt mit der leiseren Stimme des Schafs, der Schauer beginnt mit dem Geräusch des Siels, Samenflug und Keimen sind stumm.
- **Liefern:** als 16-Bit-PCM-WAV in `assets/audio/`: `music_fruehling.wav`, `lamb.wav` (helles Blöken), `rain.wav` (ein Schauer von fünf Sekunden), `seeds.wav` (leises Rieseln von zwei Sekunden vor dem Samenflug) und `sprout.wav` (kurzes Ploppen beim Keimen).
- **Einbau:** `Music` in [src/music.rs](src/music.rs) um den Frühling erweitern, die Geräusche in `Sounds` in [src/main.rs](src/main.rs) laden und in `play` an den markierten Stellen abspielen.

### 54. Die fünf Sommergärten

- **Wofür:** die Gartenmodelle von Garten 26 bis 30: Kirschgarten (28 × 16 m), Rosengarten (30 × 18 m), Heckenzimmer (32 × 18 m), Spielplatz (34 × 20 m) und Seegut (40 × 24 m).
- **Platzhalter:** einfache Formen (`Look::Shapes`): grüne Fläche, Lattenzaun, Buchshecken als niedrige grüne Quader, hohe Hecken als dunkelgrüne Quader von 1,8 m, Kugelbäume. Am Seegut liegt hinter dem Nordzaun ein blauer Streifen als See.
- **Liefern:** `assets/models/kirschgarten.glb`, `rosengarten.glb`, `heckenzimmer.glb`, `spielplatz.glb` und `seegut.glb`, jedes mit den Markern seiner Vorlage in `assets/gardens/` (gleicher Name, `.gltf`). Zu sehen sein müssen: niedrige Buchshecken an den `Mauer`-Markern, über die die Ziege sichtbar springen kann, mannshohe Hecken an den `Block`-Markern, zwei Torpfosten an jeder `Pforte`, auf dem Spielplatz ein Sandkasten und eine Bank, am Seegut der Holzsteg am `Floss`-Marker und das Seeufer mit Schilf hinter dem Nordzaun. Die neuen Markertypen stehen in [planung-sommer.md](planung-sommer.md).
- **Einbau:** in [src/level.rs](src/level.rs) bei den fünf Gärten `look: Look::Model(...)` und `markers` auf das GLB setzen. Hecken, Zaun und See in `meadow::shapes` entfallen dann von selbst.

### 55. Kirschbaum

- **Wofür:** der Baum, den die Ziege schüttelt, und die Kirschen, die das Schaf frisst.
- **Platzhalter:** ein brauner Zylinder als Stamm, eine grüne Kugel als Krone, rote Kugeln an der Krone und im Gras.
- **Liefern:** `assets/models/cherry_tree.glb` mit Stammradius 1 m (das Spiel skaliert auf den Marker, meist 0,6 m), einem Formschlüssel `Schuetteln` für die wackelnde Krone und den hängenden Kirschen als eigenem Mesh, damit sie nach dem Schütteln verschwinden. Dazu `assets/models/cherry.glb`, eine Kirsche mit Stiel, etwa 6 cm.
- **Einbau:** in [src/summer.rs](src/summer.rs) Stamm und Krone durch das Modell ersetzen, den Formschlüssel abspielen, wenn die Kirschen fallen, und die Kugeln der Kirschen durch `cherry.glb`.

### 56. Rosenbusch und Dornensaum

- **Wofür:** die Rosenbüsche und das dornige Gras rundherum, das nur die Ziege schneidet.
- **Platzhalter:** ein dunkelgrüner Zylinder mit rosa Kugeln, über jedem dornigen Grasbüschel ein rötlicher Schleier, bis die Ziege ihn schneidet.
- **Liefern:** `assets/models/rose_bush.glb` mit drei Meshes in drei Rosenfarben, Radius 1 m. Dazu `thorn_grass.glb` (Gras mit Dornenranken, Maße wie das kurze Gras), `thorn_stubble.glb` (der geschnittene Saum) und abgeschnittene Ranken als fünftes Mesh in `assets/models/browse_clippings.glb`.
- **Einbau:** in [src/summer.rs](src/summer.rs) die Büsche mit dem Modell zeichnen und die Schleier weglassen. In `meadow::build_level` die dornigen Zellen (`Cell::thorny`) mit `thorn_grass` und `thorn_stubble` bepflanzen, bei `Harvest::trim` die Ranken ausstreuen.

### 57. Pforte und Trittplatte

- **Wofür:** die Pforten in den hohen Hecken, ihre Trittplatten und die Hecken selbst.
- **Platzhalter:** ein braunes Brett zwischen zwei Pfosten, eine graue Scheibe mit goldenem Rand, der aufleuchtet, solange jemand darauf steht, und eine Perlenschnur von der Platte zur Pforte.
- **Liefern:** `assets/models/swing_gate.glb` (Flügel 1,6 m breit, Scharnier im Ursprung, geschlossen entlang +X), `gate_post.glb`, `pressure_plate.glb` (Radius 0,6 m, Formschlüssel `Gedrueckt`, mit einer Kette, die zum Pfosten zeigt) und `hedge.glb`, ein Heckenstück 1 m lang, 0,5 m dick und 1,8 m hoch, das entlang der `Block`-Marker gekachelt wird.
- **Einbau:** in [src/summer.rs](src/summer.rs) Flügel, Pfosten und Platten durch die Modelle ersetzen. Der Flügel dreht sich schon nach `Garden::swing_gate_open`, der Formschlüssel der Platte folgt dem goldenen Leuchten.

### 58. Wippe

- **Wofür:** die Wippe über der Buchshecke, mit der die Ziege das Schaf hinüberschickt.
- **Platzhalter:** ein braunes Brett auf einem grauen Zylinder, goldene Ringe am Boden, weiße Perlen als Flugbahn, solange das Schaf auf einem Ende steht.
- **Liefern:** `assets/models/seesaw.glb` mit zwei Meshes, Bock und Brett, 3,6 m lang, Drehpunkt im Ursprung. Dazu am Schafmodell eine Pose `Fliegen` mit ausgestreckten Beinen.
- **Einbau:** in [src/summer.rs](src/summer.rs) Bock und Brett ersetzen, das Brett neigt sich schon nach `Garden::tilts`. In `meadow::move_animals` das fliegende Schaf (`Garden::flight`) in die Pose bringen.

### 59. Sommergras und Sommerblumen

- **Wofür:** die Pflanzen der Welt: kurzes Gras, hohes Gras, Stoppeln und drei Blumen für die Beete.
- **Platzhalter:** die Pflanzen des Dorfs.
- **Liefern:** `assets/models/summer_grass.glb` mit drei Meshes (Gras, eins mit Klee, eins mit Schafgarbe), `summer_grass_tall.glb`, `summer_stubble.glb` sowie `lavender.glb`, `cornflower.glb` und `poppy.glb`. Maße und Aufbau wie bei den Winterpflanzen.
- **Einbau:** in `meadow::setup` eine `Flora` für den Sommer anlegen und in `Kit::flora` zurückgeben.

### 60. Sommerkulisse

- **Wofür:** die Umgebung hinter dem Zaun: der See mit Schilf, das Gutshaus mit Terrasse, Pappeln und Kornfelder.
- **Platzhalter:** das Leinentuch der Dorfgärten unter einem hellblauen Himmel.
- **Liefern:** `assets/models/sommer_kulisse.glb`. Der See liegt hinter dem Nordzaun. Die Kulisse lässt das 40 × 24 Meter große Seegut frei und wird für kleinere Gärten zusammengeschoben wie im Winter. Himmelsfarbe `#BFE3F0`, oder eine bessere in der Blender-Szene.
- **Einbau:** in `meadow::setup` zur Liste der Kulissen hinzufügen, in `meadow::build_level` die Zeile entfernen, die den Sommer auf das Leinentuch stellt, und die Skalierung des Winters übernehmen.

### 61. Sommerkarte, Medaillons und Kirschsymbol

- **Wofür:** die sechste Seite der Gartenkarte, die Vorschaubilder der fünf Gärten und das Symbol für das Kirschglück.
- **Platzhalter:** hellblauer Grund ohne Bild, einfarbige Scheiben als Stationen, oben der Text „Kirschglück“ mit den Sekunden.
- **Liefern:** `assets/ui/map_sommer.png` mit 1944 × 800 Pixeln, die fünf Stationen an denselben Stellen wie auf den anderen Karten. Dazu `assets/ui/garden26.png` bis `garden30.png` mit je 520 × 200 Pixeln und `assets/ui/icon_cherry.png` mit 64 × 64 Pixeln.
- **Einbau:** Die Karte zeigt die Bilder, sobald die Dateien da sind. Danach die Ausnahme für den Sommer im Test `each_world_has_its_own_page_of_gardens` in [src/map.rs](src/map.rs) entfernen. Das Symbol zeigt [src/hud.rs](src/hud.rs) vor den Sekunden statt des Worts.

### 62. Floßfahrt

- **Wofür:** der Abschluss des Seeguts, wie Almabtrieb, Kutter, Winterfest und Maifest.
- **Platzhalter:** das Picknick am `Floss`-Marker auf dem Steg, dazu ein braunes Brett als Floß auf dem See.
- **Liefern:** `assets/models/flossfahrt.glb` als animierte Szene von etwa neun Sekunden: das Floß mit Girlande, Lampions und einem Korb Kirschen, die Gäste und die Lämmer warten an Bord, die Ziege steigt dem Schaf auf den Rücken, das Floß legt ab und treibt in die Abendsonne, Schwalben fliegen und Glühwürmchen steigen auf. Die Szene beginnt am `Floss`-Marker im Modell des Seeguts.
- **Einbau:** wie das Winterfest: `Finale::load` in `meadow::setup`, Wartezeit der Wertung in `hud::dialog_open`. In [src/level.rs](src/level.rs) das Picknick nicht mehr auf den Steg legen.

### 63. Klang des Sommers

- **Wofür:** Musik und Geräusche der Welt.
- **Platzhalter:** die Dorfmusik. Das Schütteln klingt wie das Knabbern, die Kirsche wie das Mähen, das Schneiden wie ein leises Knabbern, die Pforte wie der rollende Heuballen und beim Schließen wie die Glocke, die Wippe wie die Schneekugel, Abflug und Dornen wie das Blöken.
- **Liefern:** als 16-Bit-PCM-WAV in `assets/audio/`: `music_sommer.wav`, `crickets.wav` (Grillen als Schleife), `shake.wav` (Blätterrascheln), `cherry.wav` (leises Ploppen), `snip.wav` (die Ziege schneidet), `gate.wav` (Knarren beim Öffnen), `gate_shut.wav` (Klacken beim Schließen), `seesaw.wav` (Holzklappern beim Kippen) und `boing.wav` (Abflug).
- **Einbau:** `Music` in [src/music.rs](src/music.rs) um den Sommer erweitern, die Grillen als Umgebungsschleife einbauen, die Geräusche in `Sounds` in [src/main.rs](src/main.rs) laden und in `play` an den markierten Stellen abspielen.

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

Der Busch hat gezähnte Blätter und violette Blütenköpfe. Sein Grundradius beträgt einen Meter. Das Spiel passt ihn an jedes Distelfeld an. Beim Knabbern lösen sich zuerst die violetten Köpfe. Heller Samenflaum steigt auf. Am Ende bleiben kurze Stiele und die Mitte der Blattrosette sichtbar. [Im Spiel ansehen](art/ziegenfutter.webp) · [Distelmodell](assets/models/thistle.glb)

### 8. Hohes Gras

Zwischen gebogenen Halmen stehen goldene Haferähren. Nach dem ersten Biss bleibt zwischen Klee und Schwingel kurzes Wiesengras stehen. Nach dem zweiten Biss liegen die Stoppeln in der Laufrichtung des Schafs. An den Rändern gehen die Bahnen weich in die stehende Wiese über. [Spielansichten](art/maehspuren.webp) · [Ährengras](assets/models/tall_grass.glb) · [Klee](assets/models/grass_clover.glb) · [Dorfstoppeln](assets/models/stubble.glb) · [Almstoppeln](assets/models/alm_stubble.glb) · [Küstenstoppeln](assets/models/coast_stubble.glb)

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

**Beim nächsten Export der Gipfelalm:** Der westliche `Block` des Hofzauns vor dem Stall endet 5 cm vor dem `Bach`-Marker (im Spiel bei X = 1,33 m statt 1,28 m). Er soll am Bach anliegen. Bis dahin schließt das Spiel den Spalt selbst (`close_slits` in [src/layout.rs](src/layout.rs)).

### 17. Bergkulisse

Hinter den Weiden steigen Lärchenwald, graue Felsgrate und Schneefelder in drei Tiefenstaffeln an. Der Bergkranz lässt die gesamte Gipfelalm frei. Das helle Himmelsblau `#BBD9E0` steht als `sky_srgb` in den Szeneneigenschaften der GLB-Datei. [Blick von der Gipfelalm](art/alm.webp) · [Bergkulisse](assets/models/alm_kulisse.glb)

### 18. Weidekuh und Festkuh

Die Weidekuh misst vom Maul bis zum Schwanz 2,70 m. Die Festkuh ist für das geschmückte Tor des Almabtriebs 1,86 m lang. Beide stehen mit dem Ursprung unter dem Bauch auf dem Boden und schauen im GLB nach +Z. Sie tragen ein geflecktes Fell, kurze helle Hörner und eine Messingglocke. Die Festkuh trägt dazu einen Kranz aus Enzian, Margeriten und roten Blüten sowie bestickte Bänder. [Weidekuh](assets/models/cow.glb) · [Festkuh](assets/models/cow_festive.glb)

### 19. Heuballen

Der liegende Ballen misst rund 1,1 m im Durchmesser. Die Wicklung ist auf beiden Stirnflächen sichtbar. Zwei Schnüre halten das Heu, einzelne Halme stehen ab. Die Rollachse verläuft entlang der lokalen X-Achse, etwa 0,55 m über dem Bodenursprung. [Heuballen](assets/models/hay_bale.glb)

### 20. Enzian und Edelweiß

Über der grünen Blattrosette stehen blau oder violett gefaltete Enziankelche. Beim Edelweiß umgeben spitze, silbrige Hochblätter die goldene Blütenmitte. Die Stauden sind 34 bis 35 cm hoch. [Blauer Enzian](assets/models/gentian_blue.glb) · [Violetter Enzian](assets/models/gentian_violet.glb) · [Edelweiß](assets/models/edelweiss.glb)

### 21. Latschen-Gestrüpp

Die Bergkiefer wächst knapp einen Meter in die Breite. An den gebogenen Ästen sitzen dunkelgrüne Nadelbüschel und helle junge Triebe. Knabbert die Ziege daran, lösen sich Nadelpaare. Wenn der Weg frei ist, sind zwischen den Brettern und dem Geländer nur noch kurze Zweigstücke zu sehen. [Latschenkiefer](assets/models/scrub.glb)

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

### 30. Die fünf Küstengärten

Im Strandkorb am Spülsaum wechseln sich rostrote und cremefarbene Stoffbahnen ab. Auf der Salzwiese zeigen dunklere Schlickrinnen und eine Pegellatte den Priel an. Der Seedeich trägt Schafgatter und einen Weg auf der Krone. Im Koog steht das Sielhaus am Deich, auf der Hallig ein friesisches Backsteinhaus auf der Warft. Die fünf GLBs enthalten die Startpunkte, Hindernisse und Gezeitenmarker ihrer Vorlagen. [Strand · 28 × 16 m](assets/models/strand.glb) · [Salzwiese · 32 × 18 m](assets/models/salzwiese.glb) · [Seedeich · 32 × 18 m](assets/models/seedeich.glb) · [Koog · 34 × 20 m](assets/models/koog.glb) · [Hallig · 40 × 24 m](assets/models/hallig.glb) · [Blender-Datei](art/Kueste.blend)

### 31. Küstenkulisse

Hinter den Weidezäunen geht das Watt über flache Sandbänke in die Nordsee über. Über den Dünen steht ein rot-weiß gestreifter Leuchtturm mit Laterne. Die Kulisse lässt die 40 × 24 m der Hallig frei. Der Seehimmel hat den Farbwert `#C1DCE0`. [Küstenkulisse](assets/models/kueste_kulisse.glb)

### 32. Silbermöwen

Die rund 50 cm lange Silbermöwe hat einen gelben Schnabel, einen grauen Mantel und dunkle Flügelspitzen. Am Landeplatz stehen jeweils fünf Vögel auf ihren Füßen. Scheucht die Ziege sie auf, wechselt das Spiel zum zweiten Mesh mit gut einem Meter Spannweite. [Sitzende und fliegende Möwe](assets/models/gull.glb)

### 33. Küstenpflanzen

Auf der Salzwiese wachsen kurze bläulich grüne Halme und fleischige Blättchen. Die hohe Variante trägt strohfarbene Ähren. Im Spülsaum liegen gewellte Blasentangbüschel mit heller Mittelrippe und paarigen Luftblasen. Beim Fressen zieht die Ziege an den Gabelspitzen, am Boden bleiben ein paar kurze Bänder zurück. Strandhafer, violetter Strandflieder und die hellen Blüten der Strandaster sind als geschützte Pflanzen zu erkennen. [Kurzes Gras](assets/models/coast_grass.glb) · [Hohes Gras](assets/models/coast_grass_tall.glb) · [Blasentang](assets/models/seaweed.glb) · [Strandhafer](assets/models/marram.glb) · [Strandflieder](assets/models/sea_lavender.glb) · [Strandaster](assets/models/sea_aster.glb)

### 34. Das Siel

Zwischen den gemauerten Widerlagern hängt ein Hubtor aus fünf Eichenbohlen mit Eisenbeschlägen. Die Ziege öffnet es am Sielpfosten. In zwei Sekunden hebt sich das Tor, das Wasser zieht sich zum Siel zurück und gibt das Gras im Koog frei. [Ebbe, Möwen und Siel im Spiel](art/kueste.webp) · [Bewegliches Sieltor](assets/models/sluice_gate.glb) · [Koog](assets/models/koog.glb)

### 35. Küstenkarte und Medaillons

Die gemalte Küstenkarte führt vom Strandkorb durch die Salzwiesen über den Deich zum Siel und zur Hallig. Sie misst 1944 × 800 Pixel. Die fünf Medaillons zeigen Ausschnitte der Spielmodelle mit je 520 × 200 Pixeln. [Küstenkarte](assets/ui/map_kueste.png) · [Strand](assets/ui/garden11.png) · [Salzwiese](assets/ui/garden12.png) · [Seedeich](assets/ui/garden13.png) · [Koog](assets/ui/garden14.png) · [Hallig](assets/ui/garden15.png)

### 36. Der Kutter legt ab

Nach dem letzten Mähen schwenkt die Kamera zum Anleger der Hallig. Ein blau-roter Krabbenkutter mit Netztrommel und seitlichen Auslegern verlässt den Kai. Vier Möwen folgen ihm über das Kielwasser. Der zehn Sekunden lange Blender-Clip beginnt am `Kai`-Marker des Gartenmodells. [Abfahrt im Spiel ansehen](art/kutter.webp) · [Animierter Kutter](assets/models/kutter.glb) · [Blender-Datei](art/Kueste.blend)

### 37. Klang der Küste

Ein Akkordeon spielt eine ruhige Melodie im Wechsel mit einer gezupften Gitarre. Hinter dem Deich rauscht die Brandung. Steigt die Flut, gluckert es in den Prielen. Beim Auffliegen kreischen die Möwen kurz, beim Öffnen knarrt das Sieltor. Die Aufnahmen liegen als 16-Bit-PCM-WAV vor. [Küstenweise](assets/audio/music_kueste.wav) · [Brandung](assets/audio/waves.wav) · [Möwen](assets/audio/gulls.wav) · [Flut](assets/audio/tide.wav) · [Siel](assets/audio/sluice.wav) · [Partitur und Klangerzeugung](art/make_coast_audio.py)


### 38. Die fünf Wintergärten

Auf der Winterweide steht eine hölzerne Futterraufe. Am Dorfteich brechen Steine durch das Eis, am Nordufer steht Schilf. Unter den Tannen des Tannenhofs bleibt das Gras vom ersten Zug an frei. Am Rodelhang lehnt ein Holzschlitten an der Schneemauer. Der Winterhof verbindet den zugefrorenen Teich mit einem geschmückten Stall. Die Weiden messen 28 × 16, 30 × 18, 32 × 18, 34 × 20 und 40 × 24 Meter. Jedes Gartenmodell enthält seine Spielmarker. [Winterweide](assets/models/winterweide.glb) · [Dorfteich](assets/models/dorfteich.glb) · [Tannenhof](assets/models/tannenhof.glb) · [Rodelhang](assets/models/rodelhang.glb) · [Winterhof](assets/models/winterhof.glb) · [Bearbeitbare Blender-Datei](art/Winter.blend)

### 39. Schneedecke und Schneekugeln

Drei 87 Zentimeter breite Schneehauben schließen aneinander an. Scharrt die Ziege eine Bahn frei, senken sich die angrenzenden Schneeränder ab. Windrippen erstrecken sich über mehrere Zellen. Die geteilten Hufabdrücke bleiben bis zum Mähen oder zum nächsten Schneefall sichtbar. In der gerollten Schneekugel stecken einzelne Strohhalme. [Schnee und Eis im Spiel](art/winter.webp) · [Schneehauben](assets/models/snow_cap.glb) · [Schneekugel](assets/models/snowball.glb) · [Hufabdruck](assets/models/hoof_scrape.glb)

### 40. Reifgras und Winterblumen

Zwischen den bereiften Grashalmen wachsen breite Seggenblätter und einzelne Haferähren. Nach dem Mähen liegen die kurzen Stoppeln in Laufrichtung. Auf den ersten beiden Winterweiden blühen cremefarbene Christrosen. Später kommen nickende Schneeglöckchen und die rosa Glocken der Schneeheide hinzu. [Kurzes Reifgras](assets/models/winter_grass.glb) · [Hohes Gras](assets/models/winter_grass_tall.glb) · [Winterstoppeln](assets/models/winter_stubble.glb) · [Christrose](assets/models/christmas_rose.glb) · [Schneeglöckchen](assets/models/snowdrop.glb) · [Schneeheide](assets/models/winter_heath.glb)

### 41. Das Winterdorf

Hinter dem Zaun stehen Obstbäume, Tannen und Fachwerkhäuser mit warmen Fenstern. Aus den Schornsteinen steigen Rauchfahnen auf. Über den verschneiten Dächern ist der Kirchturm zu sehen. Die Kulisse lässt die 40 × 24 Meter große Hoffläche frei. Die Blender-Szene enthält die Himmelsfarbe `#DCE6EC`. [Winterkulisse](assets/models/winter_kulisse.glb)

### 42. Winterkarte und Medaillons

Die illustrierte Winterkarte führt an der Futterraufe, dem Dorfteich und den Tannen vorbei zur Rodelbahn und zum beleuchteten Hof. Sie misst 1944 × 800 Pixel. Die fünf Medaillons im Format 520 × 200 zeigen Ausschnitte der Spielmodelle. [Winterkarte](assets/ui/map_winter.png) · [Winterweide](assets/ui/garden16.png) · [Dorfteich](assets/ui/garden17.png) · [Tannenhof](assets/ui/garden18.png) · [Rodelhang](assets/ui/garden19.png) · [Winterhof](assets/ui/garden20.png)

### 43. Winterfest am Stall

Nach dem letzten Mähen laufen Schaf und Ziege zum `Fest`-Marker vor dem Stall. In der Dämmerung leuchten fünf Laternen nacheinander auf. Sennerin und Stallwirt kommen mit der geschmückten Almkuh, eine Möwe landet, und Hase, Igel und Ente versammeln sich vor dem Tor. Nach neun Sekunden erscheint die Wertung. [Winterfest im Spiel](art/winterfest.webp) · [Animierte Szene](assets/models/winterfest.glb) · [Blender-Datei](art/Winter.blend)

### 44. Klang des Winters

Ein Glockenspiel spielt die Gartenmelodie in d-Moll über gezupften Saiten. Auf dem Eis begleitet ein Schleiflaut das rutschende Schaf. Die Ziege scharrt hörbar durch die Schneekruste. Vor dem nächsten Schneefall hört man zwei Sekunden lang Wind und Rieseln. Beim Rollen knirscht die Schneekugel. [Winterweise](assets/audio/music_winter.wav) · [Scharren](assets/audio/snow_scrape.wav) · [Eisrutschen](assets/audio/ice_slide.wav) · [Schneefall](assets/audio/snowfall.wav) · [Schneekugel](assets/audio/snowball.wav) · [Partitur und Klangerzeugung](art/make_winter_audio.py)

## Grafische Weiterarbeit an den Weiden

Gras, Stoppeln und Mähbahnen nehmen den Schatten von Zäunen, Bäumen und Tieren an. Die vier Welten haben eigene Sonnenstände und Himmelsfarben. Am Winterhof geht das Tageslicht beim Fest in die Dämmerung über. [Vergleich aus derselben Spielkamera](art/weidelicht.webp)

Tagpfauenauge, Apollo, Hauhechel-Bläuling und Rotkehlchen haben je zwei bewegliche Flügelposen. Sie besuchen lebende Pflanzen der geschützten Beete. Für jede der zwölf Pflanzenarten gibt es eine abgeknickte Blattrosette. Beim Mähen lösen sich je nach Art Blütenblätter, Ährchen oder kleine Blütenzweige. Die Blender-Datei enthält die Besucher und eine zweite Szene mit den Pflanzenresten. [Nahaufnahmen im Spiel](art/bluetenbesucher.webp) · [Blender-Datei](art/Blumenbeete.blend) · [Besucher](assets/models/blossom_visitors.glb) · [Blattrosetten](assets/models/flower_rosettes.glb) · [Blüten und Ährchen](assets/models/flower_clippings.glb)
