# Planung: Welt 2, Die Alm (Garten 6 bis 10)

Ein Sommer auf der Hochweide. Die Sennerin hat Schaf und Ziege auf die Alm geholt: Bevor im Herbst der Almabtrieb kommt, sollen alle Weiden ordentlich aussehen. Nach den Dorfgärten (Welt 1) bringt die Alm Bergwiesen, Felsen, einen Bach, Kühe, Heu und den warmen Föhnwind. Die Ziege ist hier als Bergtier zu Hause, das Schaf muss mit Wasser, Wind und Kühen zurechtkommen.

Jeder Garten bringt **eine** neue Mechanik und mischt sie mit bekannten. Der letzte Garten verbindet alles.

| Garten | Neu | Wiederkehrend | Weide | Ziel |
| --- | --- | --- | --- | --- |
| 6 Die Almwiese | Bach mit Steg | Gestrüpp in der Lücke (wie Brombeeren), Enzian (wie Blumen) | 28 × 16 m | 80 % |
| 7 Der Kuhweg | Kühe auf ihren Wegen | Enzian | 32 × 18 m | 80 % |
| 8 Die Heuwiese | Heuballen schieben | Hohes Gras | 30 × 18 m | 80 % |
| 9 Der Föhnhang | Föhnböen und Windschatten | Disteln | 34 × 18 m | 80 % |
| 10 Die Gipfelalm | Kuhglocke ruft die Kühe heim | alles von 6 bis 9 | 40 × 24 m | 85 % |

Zum Vergleich: Die Dorfgärten messen 19,4 × 10,9 m. Die Zielzeiten misst der Zeit-Bot (siehe unten), sobald ein Garten spielbar ist. Danach werden sie beim Anspielen nachgestellt.

## Rahmen, an den sich alles hält

- **Größere Weiden:** Jeder Alm-Garten ist 1,5- bis 4-mal so groß wie ein Dorfgarten. Die Kamera läuft mit, die Tiere behalten ihre Größe (Abschnitt „Größere Weiden“). Die Dorfgärten bleiben, wie sie sind. Berge, Täler und Himmel liegen als Kulisse außerhalb des Zauns.
- **Kein Scheitern:** Wie im Dorf kann man einen Garten nicht verlieren. Herausforderung entsteht nur über die drei Sterne.
- **Flache Spiellogik:** Hänge gibt es nur im Bild. Die Regeln bleiben zweidimensional wie bisher.
- **Alles aus Blender:** Jeder Garten ist ein Modell mit Markern (siehe [src/layout.rs](src/layout.rs)). Neue Mechaniken bekommen neue Markernamen, im Plan jeweils genannt.
- **Online:** Der Gastgeber rechnet. Was neu beweglich ist (Kühe, Heuballen, die Glocke), muss in den Snapshot. Die Protokollversion steigt dafür auf 3.
- **Freischaltung:** Garten 6 öffnet sich, wenn Garten 5 geschafft ist. Das ergibt sich schon aus der heutigen Regel.

## Größere Weiden

Bisher ist die Spielfläche überall gleich groß und fest eingebaut: im Rasenraster, im Raster der Wegsuche, in der Begrenzung beim Laufen, bei den Klickzielen, in der Kamera und beim Zaun der Platzhalter-Gärten. Für die Alm wird sie eine Eigenschaft des Gartens.

- **Weide als Marker:** Ein `Weide`-Objekt (Würfel, Skalierung = halbe Breite und Tiefe) legt die Fläche fest. Fehlt es, gilt die Größe der Dorfgärten. So bleiben Garten 1 bis 5 unverändert.
- **Raster wachsen mit:** Rasenzellen und Wegsuche decken die ganze Weide ab. Bei 40 × 24 m sind das etwa 1300 Rasenzellen statt 264. Der Snapshot für den Online-Gast bleibt klein (2 Bit je Zelle, etwa 330 Byte).
- **Mitlaufende Kamera:** Gleicher Maßstab wie im Dorf, die Kamera folgt weich dem gewählten Tier und hält am Weidenrand an. Beim Tierwechsel gleitet sie hinüber. Online folgt jeder seinem eigenen Tier.
- **Koop an einem Bildschirm:** Die Kamera hält beide Tiere im Bild und zoomt dafür so weit heraus wie nötig, höchstens bis die ganze Weide zu sehen ist.
- **Übersicht:** Gedrückt halten von Q oder LB zoomt heraus auf die ganze Weide, zum Planen. Loslassen holt die Kamera zurück.
- **Wo ist das andere Tier?** Ist es außerhalb des Bildes, zeigt ein kleines Porträt mit Pfeil am Bildrand in seine Richtung. Ein Klick darauf wechselt zu ihm. Dasselbe gibt es für ein Schaf, das mit „Bahn halten“ aus dem Bild läuft.
- **Kamera im Modell:** Kein eigener Marker nötig, die Kamera rechnet aus der Weide.

## Der Zeit-Bot

Ein Bot spielt jeden Garten mit der echten Spiellogik durch, ohne Fenster und in Sekunden. Er misst, wann das Ziel erreicht ist und wann 95 % geschafft sind. Er spielt einmal „solo“ (erst räumt die Ziege, dann mäht das Schaf) und einmal „im Koop“ (beide gleichzeitig). Aus der Solo-Zeit ergibt sich ein Vorschlag für die Zielzeit. Für die Alm braucht er später Regeln für Kühe, Heuballen und Wind: Kühe wegscheuchen, Ballen nach der Lösungsfolge schieben, bei Böen im Windschatten warten.

Legende der Skizzen (oben im Bild ist hinten, hinter dem Zaun liegen die Berge):
`~` Bach, `:` schmale Bachstelle, die die Ziege überspringt, `=` Steg, `X` Gestrüpp, `#` Zaun oder Fels, `*` Enzian, `"` hohes Gras, `^` Disteln, `O` Heuballen, `K` Kuh mit Weg `.`, `H` Hütte, `G` Glocke, `B` Stall, `T` Lärche, `S` Schaf, `Z` Ziege.

## Garten 6: Die Almwiese

Ein klarer Bach zieht in einer Kurve von oben nach unten durch die Wiese. Das Schaf kommt nur über den hölzernen Steg in der Mitte hinüber, und den versperrt Latschen-Gestrüpp. Die Ziege frisst das Gestrüpp weg und kann den Bach an zwei schmalen Stellen überspringen. Am Ufer blüht Enzian, der wie die Blumen im Pfarrgarten stehen bleiben muss.

```
+--------------------------------------------+
| T         ***          ~~               T  |
|                        ~~       ***        |
|   S                   :~~                  |
|                       ~~                   |
|         Z           X=X           ***      |
|                       ~~                   |
|   ***                ~~:                   |
|                      ~~              H     |
| T                    ~~                 T  |
+--------------------------------------------+
```

- **Größe:** 28 × 16 m. Die Skizzen zeigen die Aufteilung, nicht den Maßstab.
- **Neue Mechanik, Bach:** Wasser hält beide Tiere auf. Schmale Abschnitte überspringt die Ziege wie eine niedrige Mauer, breite nicht. Der Steg ist eine Lücke im Bach, die das Gestrüpp schließt, genau wie die Brombeeren in der Mauer der Obstwiese.
- **Warum zuerst:** Die Regeln sind fast bekannt (Mauer, Lücke, Blumen), nur in neuem Kleid. So lernt man die Alm kennen, ohne gleich umzulernen.
- **Tipps:** Schaf „Über den Bach kommst du nur auf dem Steg.“ Ziege „Friss das Gestrüpp vom Steg. Schmale Stellen kannst du überspringen.“
- **Marker:** `Bach` (wie `Mauer`, mit Eigenschaft `springbar` ja/nein), `Steg` (wie `Luecke`), `Latsche` (wie `Brombeere`, anderes Modell), `Blumen` für den Enzian.
- **Code:** Wenig. `Bach` wird eine Mauer mit Wasser-Optik, `springbar = nein` sperrt auch die springende Ziege. `Latsche` ist eine neue Unkrautart mit eigenem Modell.

## Garten 7: Der Kuhweg

Zwei Kühe ziehen gemächlich ihre Runden über die Weide, eine dritte steht an der Tränke. Kühe sind groß: Sie halten das Schaf auf und schieben es sacht zur Seite. Kommt ihnen die Ziege zu nahe, erschrecken sie und trotten ein paar Sekunden davon. Die Wege der Kühe führen dicht an den Enzianbeeten vorbei. Wo eine Kuh durchläuft, sind die Blüten zertrampelt. Für den Sauber-Stern muss die Ziege die Kühe also von den Beeten fernhalten.

```
+--------------------------------------------+
| T   . . . . K . . .              ***    T  |
|     .              .                       |
|     .   ***        .        S              |
|     . . . . . . . .                        |
|                         . . . . . . .      |
|        Z      #####     .    ***    .      |
|                         .           .      |
|   ***                   . . . K . . .   H  |
| T                                       T  |
+--------------------------------------------+
```

- **Größe:** 32 × 18 m.
- **Neue Mechanik, Kühe:** Eine Kuh folgt reihum ihren Wegpunkten im Schritttempo. Sie ist ein bewegliches Hindernis, das das Schaf wegschiebt statt es festzuhalten. Ist die Ziege näher als etwa 1,5 m, läuft die Kuh 4 Sekunden lang vor ihr weg und kehrt danach auf ihren Weg zurück. Auf der Flucht macht sie einen Bogen um die Beete. Enzian unter einer Kuh zählt als gefressen.
- **Zusammenspiel:** Das Schaf mäht, die Ziege hütet. Das ist das erste Level, in dem die Ziege nichts frisst, sondern nur Platz schafft.
- **Tipps:** Schaf „Kühe zertreten den Enzian. Halt sie mit der Ziege fern.“ Ziege „Scheuch die Kühe von den Enzianbeeten weg.“
- **Marker:** `Kuh` als Startpunkt, seine Kind-Objekte in Namensreihenfolge sind die Wegpunkte (`Kuhweg.001`, `Kuhweg.002` …).
- **Code:** Mittel. Kühe kommen als Liste in den Gartenzustand (Position, Blickrichtung, nächster Wegpunkt, Schreckzeit), dazu Kollision, Schieben, Erschrecken und Trampeln, alles mit Tests. Der Snapshot überträgt die Kühe.

## Garten 8: Die Heuwiese

Die Wiese ist durch Zäune in drei Koppeln geteilt. In den Durchgängen liegen runde Heuballen. Das Schaf kann sie nicht bewegen. Steht die Ziege an einem Ballen und drückt A, schiebt sie ihn eine Zelle weit vor sich her, sofern dahinter Platz ist. Die Ballen müssen in der richtigen Reihenfolge weggeschoben werden, sonst klemmt einer in einer Ecke. Dann hilft nur Neu beginnen. In den Koppeln steht hohes Gras.

```
+--------------------------------------------+
| T  """"""""    #    """"""""""    #     T  |
|    """"""""    #    """"""""""    #  ""    |
|   S            O                  #  ""    |
|                #                  O        |
|    ######  ######    ######  ######  ""    |
|         Z      #        O          #       |
|    """"""""    #    """"""""""    #  ""    |
|    """"""""    O    """"""""""       H     |
| T                                       T  |
+--------------------------------------------+
```

- **Größe:** 30 × 18 m.
- **Neue Mechanik, Heuballen:** Ballen sind feste Hindernisse für beide, die die Ziege zellenweise schieben kann (A, wenn sie davorsteht und darauf zuschaut). Sie rollen sichtbar und machen dabei ein dumpfes Geräusch.
- **Rätsel:** drei bis vier Ballen, eine kleine Schiebe-Aufgabe pro Durchgang. Leicht genug, dass man sie beim ersten Hinsehen versteht.
- **Tipps:** Schaf „Hohes Gras braucht zwei Bahnen.“ Ziege „Schieb die Heuballen aus den Durchgängen. Pass auf, dass keiner klemmt.“
- **Marker:** `Heuballen` (Radius aus der Skalierung).
- **Code:** Mittel. Ballen im Gartenzustand auf dem Zellenraster, Schieberegel, Kollision, Snapshot. Die Spielbarkeitsprüfung kann ein Schieberätsel nicht selbst lösen. Dafür bekommt jeder Ballen-Garten einen Test mit einer vorgegebenen Lösungsfolge.

## Garten 9: Der Föhnhang

Ein offener Hang unter dem Gipfel. Alle paar Sekunden fegt eine warme Föhnböe von den Bergen herunter über die Wiese. Kurz vorher legt sich das Gras flach, und der Wind rauscht auf. Während der Böe treibt es beide Tiere ein Stück den Hang hinunter, das Schaf stärker als die Ziege. Eine gehaltene Bahn reißt ab. Hinter Felsen und der Hütte liegt Windschatten, dort weht nichts. Auf der windigen Seite wachsen Disteln.

```
+--------------------------------------------+
| T   ^^       ###          ^^           T   |
|              ###                ###        |
|   ^^                            ###    ^^  |
|        S                                   |
|                     ##                     |
|                     ##       Z             |
|    ###                                     |
|    ###          ^^              H     ^^   |
| T                                       T  |
+--------------------------------------------+
         Föhn weht von hier oben nach unten
```

- **Größe:** 34 × 18 m.
- **Neue Mechanik, Föhnböen:** Eine Böe kommt im Takt (etwa alle 8 Sekunden für 2 Sekunden) aus einer festen Richtung und schiebt die Tiere mit. Sie warnt eine Sekunde vorher wie die Rasensprenger. Windschatten entsteht von selbst hinter Felsen und Gebäuden in Windrichtung, bis etwa 2,5 m weit. Ein Tier, das stehen bleibt, stemmt sich gegen den Wind und bleibt, wo es ist. So treibt solo das Tier, das gerade nicht gespielt wird, nicht davon.
- **Zusammenspiel:** Man mäht in den Pausen zwischen den Böen oder im Windschatten. Die Ziege frisst die Disteln auf der windigen Seite und muss dabei gegen den Wind ankommen.
- **Tipps:** Schaf „Der Föhn treibt dich weg. Bleib in der Böe stehen oder mäh im Windschatten.“ Ziege „Friss die Disteln am Hang. Hinter Felsen weht kein Wind.“
- **Marker:** ein `Wind`-Objekt: Seine Drehung gibt die Richtung an, Eigenschaften `takt`, `dauer`, `staerke`.
- **Code:** Klein bis mittel. Die Böe hängt nur an der Spielzeit wie die Sprenger, daher muss nichts Neues in den Snapshot. Dazu kommen Schubkraft, Windschatten und ein stärkeres Wiegen des Grases.

## Garten 10: Die Gipfelalm

Die große Weide vor dem Almabtrieb, das Finale der Welt. Ein Bach mit Steg, drei Kühe, zwei Heuballen in einem Durchgang und dazu der Föhn. Neu ist die Kuhglocke an der Hütte: Läutet die Ziege sie (A neben der Glocke), ziehen alle Kühe in den Stall und bleiben dort. Danach ist die Weide frei. Der Weg der Kühe zum Stall führt aber durch den Durchgang mit den Heuballen, den die Ziege vorher freiräumen muss. Ist der Auftrag erfüllt, beginnt der Almabtrieb: Die Kühe ziehen mit Blumenkränzen geschmückt davon.

```
+--------------------------------------------+
| T  . . . K . .      ~~        ^^     B  T  |
|    .         .     :~~                     |
|    . . . . . .      ~~     ######O######   |
|   S         ***     X=X           .        |
|                      ~~      K . . .      |
|        Z    ***      ~~      .       .     |
|                     ~~:      . . . . .    |
|    ^^               ~~           G  H     |
| T                   ~~                  T  |
+--------------------------------------------+
```

- **Größe:** 40 × 24 m, die größte Weide des Spiels.
- **Neue Mechanik, Kuhglocke:** Ein Schalter, den die Ziege auslöst. Er schickt alle Kühe zum Stall, vorausgesetzt, der Weg dorthin ist frei. Sonst bleiben sie stehen und muhen, auch beim Gast. Sobald ihr Weg frei wird, gehen sie von selbst los. Dafür müssen die Ballen drei Zellen weit aus dem Durchgang rollen. Nach ein oder zwei Stößen passt zwar das Schaf vorbei, aber noch keine Kuh.
- **Reihenfolge:** Gestrüpp vom Steg fressen, Ballen aus dem Durchgang schieben, Glocke läuten und dabei die Böen abpassen. Das Schaf mäht nebenher, wo die Kühe gerade nicht sind. Wer schnell und sauber sein will, muss die Reihenfolge gut planen.
- **Tipps:** Schaf „Mäh, wo die Kühe nicht sind, bis die Glocke läutet.“ Ziege „Roll die Heuballen weit aus dem Durchgang. Dann läute die Glocke.“
- **Marker:** `Glocke`, `Stall` (Zielpunkt der Kühe), dazu alle Marker aus den Gärten 6 bis 9.
- **Code:** Klein, wenn 6 bis 9 stehen. Ein Glocken-Zustand im Snapshot, der Heimweg der Kühe nutzt die vorhandene Wegsuche.

## Was die Welt als Ganzes braucht

- **Zweite Karte:** Die Gartenauswahl hat oben zwei Reiter, „Dorf“ und „Alm“, umschaltbar mit LB und RB, Bild auf und ab oder per Klick. Jede Welt hat ihre eigene Kartenillustration, die Stationen liegen auf beiden Karten an denselben Stellen. Die Zahlentasten wählen innerhalb der angezeigten Welt.
- **Kulisse:** Ein Bergpanorama hinter dem Zaun, ein anderer Himmel und Grüntöne der Alm. Das Spiel wählt Kulisse und Himmelsfarbe je Welt.
- **Musik und Klang:** ein eigenes Almstück und Umgebungsgeräusche, die man je nach Garten hört: Bachrauschen, Kuhglocken in der Ferne, Wind.
- **Abschluss der Welt:** Nach Garten 10 folgt der Almabtrieb als Abschlussbild, das Gegenstück zum Picknick in Welt 1.

## Reihenfolge der Umsetzung

1. **Zeit-Bot:** misst die Dorfgärten jetzt schon und schlägt Zielzeiten vor. *Erledigt.*
2. **Größere Weiden:** Weide-Marker, wachsende Raster, mitlaufende Kamera, Übersicht, Zeiger auf das andere Tier, alles mit Tests. An den Dorfgärten ändert sich dabei nichts. *Erledigt.*
3. **Welt-Rahmen:** zwei Welten in `level.rs`, Reiter auf der Karte, Kulisse und Himmel je Welt. *Erledigt, mit den gelieferten Modellen statt Platzhaltern.*
4. **Garten 6, Bach und Steg:** neue Marker und Unkrautart, Tests. Die Ziege und der Bot springen an den schmalen Bachstellen. *Erledigt. Der erste echte Lauf (1:48 bei 98 %) hat die Bot-Formel für große Weiden nachgeeicht, Zielzeit jetzt 1:45.*
5. **Garten 7, Kühe:** die größte neue Spiellogik, mit Tests für Wege, Schieben, Erschrecken und Trampeln. Protokollversion 3. *Erledigt. Die Kühe grasen zu Beginn und an jedem Wegpunkt 3 Sekunden, damit die Ziege rechtzeitig zu den Beeten kommt. Zielzeit vom Bot 2:00.*
6. **Garten 8, Heuballen:** Schieberegel und ein Lösungstest je Ballen-Garten. *Erledigt. Der Zeit-Bot löst die Ballen selbst: Er schiebt jeden zwei Zellen aus seinem Durchgang, von der Seite, die er erreicht.*
7. **Garten 9, Föhn:** Böen, Windschatten, stärkeres Gras-Wiegen. *Erledigt. Das Gras legt sich vor und während einer Böe flach, im Windschatten nicht. Föhnrauschen schwillt mit jeder Böe an.*
8. **Garten 10, Glocke und Finale:** dazu der Almabtrieb als Abschluss. *Erledigt. Die Glocke schickt jede Kuh, deren Weg frei ist, in den Stall. Nach dem Auftrag zieht der Almabtrieb aus `almabtrieb.glb` durchs Tor.*
9. **Zielzeiten mit dem Bot messen, anspielen, nachstellen.** Dann die Platzhalter durch die gelieferten Modelle ersetzen. *Bot-Zielzeiten gesetzt (Heuwiese 3:00, Föhnhang 2:20, Gipfelalm 3:40), die Modelle sind eingebaut. Nach dem Gutachten der alten Gärten neu gemessen: Heuwiese 2:55, Föhnhang 2:25, Gipfelalm 3:50 (die Kühe kommen jetzt wirklich in den Stall). Echte Läufe für die Gärten 7 bis 10 stehen noch aus.*

Jeder Schritt kommt mit Tests und läuft weiter durch `every_garden_is_playable`. Für Kühe und Ballen prüft der Test die Weide einmal ohne sie und einmal mit der Lösungsfolge.

## Aufträge für Zeichnen, Blender und Klang

Diese Aufträge stehen in [zeichnen.md](zeichnen.md) (Nummer 16 bis 25):

1. Gartenmodelle 6 bis 10 mit allen Markern: `alm_wiese.glb`, `kuhweg.glb`, `heuwiese.glb`, `foehnhang.glb`, `gipfelalm.glb`.
2. Bergkulisse hinter dem Zaun: `alm_kulisse.glb`.
3. Kuh im Low-Poly-Stil der Tiere, mit Glocke, dazu eine geschmückte Fassung für den Almabtrieb: `cow.glb`, `cow_festive.glb`.
4. Heuballen: `hay_bale.glb`.
5. Enzian in zwei oder drei Varianten: `gentian_*.glb`.
6. Latschen-Gestrüpp für den Steg: `scrub.glb`.
7. Kuhglocke am Pfosten und Stall, beides Teil des Finalmodells.
8. Kartenillustration der Alm: `assets/ui/map_alm.png`, 1944 × 800 px, mit fünf freien Stationsplätzen.
9. Vorschaubilder `garden6.png` bis `garden10.png`.
10. Klang: Bachrauschen, Kuhglocken, Muhen, Föhnrauschen, Glockenläuten, ein dumpfes Rollen für die Ballen und ein Almstück als Musik.

## Entschieden

- **Umgebung:** die Alm.
- **Scheitern:** keines. Man kann einen Garten nicht verlieren.
- **Größe:** größere Weiden mit mitlaufender Kamera.
