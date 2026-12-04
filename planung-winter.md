# Planung: Welt 4, Der Winter (Garten 16 bis 20)

Der Krabbenkutter ist ausgelaufen, das Jahr geht zu Ende. Schaf und Ziege kehren ins verschneite Dorf zurück und gehen auf die Winterweide. Unter dem Schnee steht noch Gras: Die Ziege scharrt es frei, das Schaf frisst es. Der Winter dreht die Rollen um. Bisher räumte die Ziege einmal auf und hatte dann frei. Jetzt arbeitet sie die ganze Zeit vor dem Schaf her.

Jeder Garten bringt **eine** neue Mechanik und mischt sie mit bekannten. Der letzte Garten verbindet alles.

| Garten | Neu | Wiederkehrend | Weide | Ziel |
| --- | --- | --- | --- | --- |
| 16 Die Winterweide | Schneedecke, die die Ziege freischarrt | Christrosen (wie Blumen) | 28 × 16 m | 80 % |
| 17 Der Dorfteich | Eis, auf dem das Schaf rutscht | Schnee, Christrosen | 30 × 18 m | 80 % |
| 18 Der Tannenhof | Schneefall deckt Freigescharrtes wieder zu | Schnee, Tannen als Schutz | 32 × 18 m | 80 % |
| 19 Der Rodelhang | Schneekugeln in den Durchgängen (wie Heuballen) | Schnee, eine Eisbahn | 34 × 20 m | 80 % |
| 20 Der Winterhof | alles zusammen | alles von 16 bis 19 | 40 × 24 m | 80 % |

## Rahmen

- **Gleiche Regeln wie auf Alm und Küste:** kein Scheitern, drei Sterne, große Weiden mit mitlaufender Kamera, Zielzeiten vom Zeit-Bot, danach echte Läufe.
- **Freischaltung:** Garten 16 öffnet sich nach der Hallig.
- Die fünf Gartenmodelle enthalten ihre Spielmarker. Alle Wintermodelle und der Abschlussfilm lassen sich in der gemeinsamen Blender-Datei bearbeiten. [Blender-Datei](art/Winter.blend) · [Aufträge 38 bis 44](zeichnen.md)
- **Online:** Der Gastgeber rechnet. Die Schneedecke geht je Zelle in den Snapshot, Protokollversion 7. Der Schneefall hängt nur an der Spielzeit.

## Neue Mechaniken

- **Schneedecke (alle Gärten):** `Schnee`-Quader legen fest, wo zu Beginn Schnee liegt. Eine verschneite Rasenzelle kann das Schaf nicht mähen, es läuft aber darüber. Wo die Ziege geht, scharrt sie den Schnee im Umkreis von 0,8 m weg. Verschneite Zellen zählen zur Wiese, für 80 Prozent muss also genug frei sein. Blumenbeete bleiben schneefrei.
- **Eis (Garten 17, 19, 20):** Auf einem `Eis`-Quader wächst nichts. Betritt das Schaf das Eis, rutscht es geradeaus weiter, bis es wieder Boden unter den Hufen hat oder irgendwo anstößt. Erst dann kann es eine neue Richtung nehmen. Die Ziege ist trittsicher und läuft normal. Wege per Klick und der Bot führen das Schaf um das Eis herum.
- **Schneefall (Garten 18, 20):** Ein `Schneefall`-Marker gibt den Takt an (`takt`, etwa 25 s). Zwei Sekunden vorher fallen die ersten Flocken. Dann sind alle freigescharrten, noch nicht gemähten Zellen wieder zugeschneit. Gemähtes bleibt gemäht, und wo von Anfang an kein Schnee lag, fällt auch keiner. Unter Tannen (2 m um jeden `Baum`) bleibt es frei. Am besten scharrt die Ziege nur so viel frei, wie das Schaf bis zum nächsten Schneefall schafft.
- **Schneekugeln (Garten 19, 20):** `Schneekugel`-Marker verhalten sich wie Heuballen: Sie versperren Durchgänge, und die Ziege rollt sie eine Zelle weiter.

## Garten 16: Die Winterweide

Die erste Weide im Schnee. Links ist ein Streifen frei, damit das Schaf sofort etwas zu tun hat. Der Rest liegt unter einer geschlossenen Decke. Zwei Beete mit Christrosen blühen im Schnee und dürfen nicht gefressen werden. Tipps: Schaf „Unter dem Schnee kommst du nicht ans Gras. Folge der Ziege.“ Ziege „Scharr den Schnee weg, wo das Schaf mähen soll.“

## Garten 17: Der Dorfteich

Der Teich in der Mitte ist zugefroren. Wer als Schaf darauf gerät, rutscht bis ans andere Ufer, und dort blühen ausgerechnet die Christrosen. Ein paar Steine im Eis halten die Rutschpartie auf. Tipps: Schaf „Auf dem Eis rutschst du geradeaus bis ans Ufer. Pass auf, wo du landest.“ Ziege „Du rutschst nicht. Scharr den Schnee rund um den Teich weg.“

## Garten 18: Der Tannenhof

Zwischen Tannen schneit es alle 24 Sekunden (im Winterhof später alle 36). Was freigescharrt, aber noch nicht gemäht ist, verschwindet wieder unter dem Schnee, nur unter den Tannen nicht. Tipps: Schaf „Mäh schnell, was frei ist. Bald schneit es wieder.“ Ziege „Scharr nur so viel frei, wie das Schaf schafft. Unter den Tannen bleibt es frei.“

## Garten 19: Der Rodelhang

Schneemauern teilen den Hang in drei Teile. In den Durchgängen stecken große Schneekugeln, die die Ziege wegrollt. Im mittleren Teil kreuzt eine Eisbahn den Weg. Tipps: Schaf „Auf der Eisbahn rutschst du durch. Nimm sie quer.“ Ziege „Roll die Schneekugeln aus den Durchgängen und scharr dahinter frei.“

## Garten 20: Der Winterhof

Der große Hof zum Jahresende: Schnee, ein zugefrorener Teich, ein Zaun mit einer Schneekugel im Durchgang und Schneefall. Zum Abschluss laufen Schaf und Ziege zum Winterfest am Stall. Tipps: Schaf „Mäh hinter der Ziege her und meide das Eis.“ Ziege „Roll die Schneekugel weg und scharr frei, bevor es wieder schneit.“

## Marker

| Name | Was | Größe | Eigenschaften |
| --- | --- | --- | --- |
| `Schnee` | Bereich, der zu Beginn verschneit ist | halbe Breite und Tiefe | |
| `Eis` | Eisfläche ohne Gras, das Schaf rutscht | halbe Breite und Tiefe | |
| `Schneefall` | Takt des Schneefalls, einmal je Garten | | `takt` (s) |
| `Schneekugel` | Kugel, die die Ziege rollt, wie `Heuballen` | Radius | |
| `Fest` | Treffpunkt für den Abschlussfilm vor dem Stall | | |

Christrosen sind `Blumen`, Tannen sind `Baum`. Die Welt bestimmt ihr Aussehen.

## Der Zeit-Bot

Nach ihren übrigen Aufgaben (Ballen, Glocke, Siel, Unkraut) scharrt die Ziege zur jeweils nächsten verschneiten Zelle. Das Schaf mäht nur freie Zellen und wartet, wenn keine frei ist. Solo räumt erst die Ziege, dann mäht das Schaf. Nach jedem Schneefall wechselt der Bot wieder zur Ziege. Eis umgeht das Schaf.

## Reihenfolge der Umsetzung

1. Welt `Winter` mit Kartenseite, Himmel und Platzhaltern. Markerdateien der fünf Gärten. *Erledigt.*
2. Schneedecke, Eis, Schneefall, Schneekugeln mit Tests. Snapshot-Version 7. *Erledigt. Dazugekommen: Eine rollende Schneekugel nimmt den Schnee unter sich mit.*
3. Bot, Zielzeiten, Bilder. *Erledigt: Winterweide 2:35, Dorfteich 2:50 (nach dem Gutachten neu gemessen, vorher 2:55), Tannenhof 3:40, Rodelhang 3:20, Winterhof 4:40. Echte Läufe stehen noch aus.*
4. Die fünf Gartenmodelle, Reifgras und Winterblumen, die Dorfkulisse, die Winterkarte, das Winterfest und der Winterklang sind eingebaut. [Winterkarte](assets/ui/map_winter.png) · [Winterfest](art/winterfest.webp)
