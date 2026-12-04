# Planung: Welt 3, Die Küste (Garten 11 bis 15)

Nach dem Almabtrieb ziehen Schaf und Ziege an die Nordsee. Auf Deichen, Salzwiesen und Halligen pflegen Schafe seit jeher das Gras, denn ihr Tritt festigt den Deich. Die Küste bringt Wasser, das kommt und geht, Möwen, die überall landen, und Schleusen, die ganze Wiesen trockenlegen. Die Ziege ist hier die Wächterin: Sie scheucht die Möwen auf, frisst den Seetang und öffnet das Siel.

Jeder Garten bringt **eine** neue Mechanik und mischt sie mit bekannten. Der letzte Garten verbindet alles.

| Garten | Neu | Wiederkehrend | Weide | Ziel |
| --- | --- | --- | --- | --- |
| 11 Der Strand | Seetang im Spülsaum | Strandhafer (wie Blumen), Treibholz | 28 × 16 m | 80 % |
| 12 Die Salzwiese | Gezeiten: Priele mit Ebbe und Flut | Strandflieder | 32 × 18 m | 80 % |
| 13 Der Seedeich | Möwenschwärme | Strandaster | 32 × 18 m | 80 % |
| 14 Der Koog | Siel legt den gefluteten Koog trocken | Seetang | 34 × 20 m | 80 % |
| 15 Die Hallig | alles zusammen, Warft in der Mitte | alles von 11 bis 14 | 40 × 24 m | 80 % |

## Rahmen

- **Gleiche Regeln wie auf der Alm:** kein Scheitern, drei Sterne, größere Weiden mit mitlaufender Kamera, Ziel-Zeiten vom Zeit-Bot, danach echte Läufe.
- **Freischaltung:** Garten 11 öffnet sich nach der Gipfelalm.
- **Flache Spiellogik:** Deiche und Warften gibt es nur im Bild.
- **Alles aus Blender:** Die fünf Gartenmodelle übernehmen die Marker ihrer Vorlagen in `assets/gardens/`. Die bearbeitbaren Szenen liegen in [Kueste.blend](art/Kueste.blend).
- **Online:** Der Gastgeber rechnet. Möwen und das Siel gehen in den Snapshot, Protokollversion 5. Die Gezeiten hängen nur an der Spielzeit.

## Neue Mechaniken

- **Gezeiten (Garten 12, 15):** Ein `Gezeiten`-Marker gibt den Takt an (`takt` 16 s, davon `flut` 7 s Hochwasser am Ende des Takts). Priele (`Priel`, Quader wie ein Bach) führen bei Flut Wasser und halten dann beide Tiere auf. Bei Ebbe liegen sie trocken und sind begehbar. Die Ziege springt sie auch bei Flut (`springbar`, Standard ja). Wer bei steigendem Wasser im Priel steht, kann noch hinauslaufen.
- **Seetang (Garten 11, 14, 15):** `Seetang` wie eine Distel: Das Schaf kommt nicht hinein, die Ziege frisst ihn (`reichweite`, `kauzeit`).
- **Möwen (Garten 13, 15):** `Moewe`-Marker sind Landeplätze (Radius = Fläche des Schwarms). Wo `besetzt` gesetzt ist, sitzt zu Beginn ein Schwarm. Ein sitzender Schwarm hält das Schaf von seinem Platz fern. Unter einem sitzenden Schwarm frisst das Schaf nichts, auch nicht vom Rand aus. Kommt die Ziege näher als 1 m an den Rand, fliegt er kreischend zum freien Platz, der am weitesten von ihr weg ist und auf dem das Schaf nicht steht, und landet dort nach dem Flug. Im Flug versperrt er nichts.
- **Siel und Koog (Garten 14, 15):** Ein `Koog`-Quader steht unter Wasser und hält beide Tiere auf. Das Gras darunter zählt zur Wiese. Das Gras darunter erreicht das Schaf erst, wenn der Koog trocken ist. Steht die Ziege am `Siel` und drückt A („Öffnen“), läuft der Koog in zwei Sekunden leer und bleibt trocken.

## Garten 11: Der Strand

Hinter dem Strand wächst kurzes Gras zwischen den Dünen. Die Flut hat Seetang im Spülsaum liegen lassen, in den das Schaf nicht hineintritt. Auf den Dünen wächst Strandhafer, der den Sand hält und nicht gefressen werden darf.

```
+--------------------------------------------+
|      vvvv            vvvv          vvvv    |
|                                     K      |
|   S          |                             |
|              |       ====                  |
|   Z                                  P     |
|  ~~      ~~~~          ~~~~       ~~~~     |
+--------------------------------------------+
```

`v` Strandhafer, `~` Seetang, `=` und `|` Treibholz, `K` Strandkorb, `P` Picknick. Tipps: Schaf „Strandhafer hält die Düne. Lass ihn stehen.“ Ziege „Friss den Seetang im Spülsaum. Das Schaf tritt nicht hinein.“

## Garten 12: Die Salzwiese

Zwei Priele ziehen sich durch die Salzwiese. Alle 16 Sekunden läuft die Flut auf und füllt sie für sieben Sekunden. Das Schaf kommt nur bei Ebbe hinüber, die Ziege springt. Strandflieder blüht lila zwischen dem Gras.

Tipps: Schaf „Bei Ebbe kommst du durch die Priele. Bei Flut warte.“ Ziege „Du springst über die Priele, auch bei Flut.“

## Garten 13: Der Seedeich

Auf dem grünen Deich lassen sich Möwen nieder, drei Schwärme auf sieben Plätzen. Wo sie sitzen, kommt das Schaf nicht ans Gras. Die Ziege scheucht sie auf. Sie fliegen dorthin, wo die Ziege am weitesten weg ist, also am besten weg vom Schaf.

Tipps: Schaf „Wo Möwen sitzen, kommst du nicht ran. Ruf die Ziege.“ Ziege „Scheuch die Möwen vom Gras, das das Schaf mähen will.“

## Garten 14: Der Koog

Ein Stück eingedeichtes Land steht nach einem Sturm unter Wasser. Am Deich sitzt das Siel. Öffnet die Ziege es, läuft das Wasser ab. Im Koog liegt Seetang, den die Ziege danach frisst. Ohne den Koog sind keine 80 Prozent zu schaffen.

Tipps: Schaf „Der Koog steht unter Wasser. Mäh erst drumherum.“ Ziege „Öffne das Siel am Deich, dann läuft der Koog leer.“ Ist das Siel offen, wechseln sie: Schaf „Der Koog ist trocken. Jetzt mäh ihn.“, ist er gemäht, „Der Koog ist gemäht. Mäh den Rest der Wiese.“ Ziege „Das Siel ist offen. Friss den Seetang im Koog.“, steht nur noch Seetang draußen, „Das Siel ist offen. Friss den übrigen Seetang.“

## Garten 15: Die Hallig

Die große Hallig, mitten in ihr die Warft mit dem Haus. Priele mit Ebbe und Flut, Möwen, ein gefluteter Koog mit Siel und Seetang im Spülsaum. Wer schnell sein will, öffnet das Siel früh und scheucht die Möwen, während das Schaf bei Ebbe die Priele quert. Zum Abschluss läuft am Kai ein Krabbenkutter mit vier Möwen aus. [Abfahrt im Spiel](art/kutter.webp)

Tipps: Schaf „Quere die Priele bei Ebbe und mäh, wo keine Möwen sitzen.“ Ziege „Öffne das Siel, friss den Seetang, scheuch die Möwen.“

## Marker

| Name | Was | Größe | Eigenschaften |
| --- | --- | --- | --- |
| `Gezeiten` | Takt von Ebbe und Flut, einmal je Garten | | `takt`, `flut` (s) |
| `Priel` | Priel, bei Flut Wasser | halbe Breite und Tiefe | `springbar` (Standard ja) |
| `Seetang` | Seetang, hält das Schaf auf | Radius | `reichweite`, `kauzeit` |
| `Moewe` | Landeplatz eines Möwenschwarms | Radius | `besetzt` |
| `Siel` | Schleuse, die Ziege öffnet sie | | |
| `Koog` | gefluteter Bereich bis zum Öffnen | halbe Breite und Tiefe | |

Die Strandpflanzen sind `Blumen`, die Welt bestimmt ihr Aussehen.

## Der Zeit-Bot

Die Ziege frisst zuerst den Seetang, öffnet dann das Siel, schiebt Ballen und läutet Glocken wie auf der Alm. Im Koop scheucht sie danach die Möwen, die dem Schaf am nächsten sitzen. Allein scheucht sie den nächsten Schwarm, der auf Gras sitzt, sobald das Schaf sonst nichts mehr zu mähen hat. Das Schaf mäht wie gewohnt, nur nicht unter Möwen oder Wasser. Ein Priel bei Flut ist für seine Wegsuche ein Hindernis wie jedes andere, es wartet also oder mäht woanders.

## Reihenfolge der Umsetzung

1. Welt `Küste` mit Kartenseite, Himmel und Platzhaltern. Markerdateien der fünf Gärten. *Erledigt.*
2. Seetang, Gezeiten, Möwen, Siel mit Tests. Snapshot-Version 5. *Erledigt.*
3. Bot, Zielzeiten, Bilder. *Erledigt: Strand 1:50, Salzwiese 1:55, Seedeich 2:00 (nach dem Gutachten neu gemessen, vorher 2:10), Koog 2:30, Hallig 3:10. Echte Läufe stehen noch aus.*
4. Küstenmodelle, Pflanzen, Möwen, Siel, Kulisse, Karte, Kutter und Klang sind ins Spiel eingebaut. [Gelieferte Aufträge](zeichnen.md)
