# Planung: Welt 5, Der Frühling (Garten 21 bis 25)

Der Schnee ist geschmolzen, das Jahr beginnt neu. Auf den Dorfwiesen blüht der Löwenzahn, und das Schaf hat Lämmer bekommen. Bisher arbeiteten zwei Tiere. Im Frühling wächst die Herde: Jedes Lamm, das das Schaf einsammelt, läuft neben ihm her und mäht mit. Die Wiese selbst hält dagegen. Pusteblumen säen sich aus, und nach jedem Regenschauer schießt das Gras hoch.

Jeder Garten bringt **eine** neue Mechanik und mischt sie mit bekannten. Der letzte Garten verbindet alles.

| Garten | Neu | Wiederkehrend | Weide | Ziel |
| --- | --- | --- | --- | --- |
| 21 Die Löwenzahnwiese | Pusteblumen, die sich aussäen | Tulpen (wie Blumen) | 28 × 16 m | 80 % |
| 22 Die Lämmerweide | Lämmer laufen mit und mähen mit | Pusteblumen | 30 × 18 m | 80 % |
| 23 Der Aprilgarten | Regenschauer lassen das Gras hochschießen | Lämmer, Pusteblumen ohne Samenflug | 32 × 18 m | 80 % |
| 24 Der Lämmerpferch | Pferch, in den nur die Lämmer passen | Lämmer, Pusteblumen | 34 × 20 m | 80 % |
| 25 Die Maiwiese | alles zusammen | alles von 21 bis 24 | 40 × 24 m | 80 % |

## Rahmen

- **Gleiche Regeln wie in den anderen Welten:** kein Scheitern, drei Sterne, große Weiden mit mitlaufender Kamera, Zielzeiten vom Zeit-Bot, danach echte Läufe.
- **Freischaltung:** Garten 21 öffnet sich nach dem Winterhof.
- **Alles aus Blender:** Bis die Modelle geliefert sind, spielen die Gärten mit Platzhaltern aus einfachen Formen und Markerdateien in `assets/gardens/` (erzeugt von `art/fruehling_markers.py`). Die Aufträge stehen in [zeichnen.md](zeichnen.md), Nummer 45 bis 53.
- **Online:** Der Gastgeber rechnet. Die Lämmer gehen in den Snapshot, Protokollversion 8. Pusteblumen und hohes Gras reisen in den vorhandenen Feldern mit. Samenflug und Regen hängen nur an der Spielzeit.

## Neue Mechaniken

- **Pusteblumen (Garten 21, 22, 24, 25):** Ein `Loewenzahn` hält das Schaf auf wie eine Distel, die Ziege frisst ihn. Neu ist der Samenflug: Ein `Samenflug`-Marker gibt den Takt an (`takt`, 12 s). Ohne ihn stehen die Pusteblumen nur im Weg. Zwei Sekunden vorher lösen sich die ersten Schirmchen. Dann sät jede stehende Pusteblume eine neue auf dem nächsten freien `Saat`-Platz im Umkreis von 7 m. Jeder Saatplatz keimt nur einmal, die Wiese wuchert also nie endlos zu. Steht ein Tier auf dem Platz, wartet der Samen bis zum nächsten Flug. Die Pusteblumen stehen so weit auseinander, dass die Ziege nicht alle vor dem ersten Flug schafft. Sie frisst etwa drei je Takt, die Jagd geht also immer zu ihren Gunsten aus. Wer sie liegen lässt, hat bald alle Saatplätze voll.
- **Lämmer (Garten 22 bis 25):** Ein `Lamm` wartet an seinem Platz. Kommt das Schaf näher als 1,8 m und steht nichts dazwischen, schließt es sich an. Die Lämmer laufen links und rechts versetzt hinter dem Schaf her und mähen, was sie erreichen. Mit zwei Lämmern ist die Bahn gut doppelt so breit, mit vier mehr als dreimal. Blumen rühren sie nicht an. Wo neben dem Schaf kein Platz ist, rücken sie zusammen. Der Garten ist erst geschafft, wenn jedes Lamm einmal gefunden wurde.
- **Aprilregen (Garten 23, 25):** Ein `Regen`-Marker gibt den Takt an (`takt`, etwa 22 s, davon `dauer` 5 s Schauer am Ende). Wenn der Schauer aufhört, schießt in den `Wuchs`-Bereichen alles hoch, was noch nicht gemäht ist: Es braucht dann zwei Bisse wie hohes Gras. Angebissenes hohes Gras wächst wieder nach. Gemähtes bleibt gemäht. Am besten mäht man die feuchten Senken, bevor der nächste Schauer durch ist.
- **Pferch mit Lämmerschlupf (Garten 24, 25):** Ein `Pferch`-Quader ist rundum eingezäunt. Schaf und Ziege kommen nicht hinein, das Gras darin zählt aber zur Wiese. Am `Schlupf` passt nur ein Lamm durch. Kommt das Schaf mit Lämmern näher als 1,6 m an den Schlupf, laufen alle hinein und grasen den Pferch allein ab. Das Schaf mäht solange ohne sie weiter. Sind sie fertig, warten sie am Schlupf, bis das Schaf sie wieder abholt.

## Garten 21: Die Löwenzahnwiese

Fünf Pusteblumen stehen über die Wiese verteilt, zehn Saatplätze warten. Alle 12 Sekunden fliegen die Schirmchen. Zwei Tulpenbeete dürfen nicht gefressen werden. Tipps: Schaf „An den Pusteblumen kommst du nicht vorbei. Ruf die Ziege.“ Ziege „Friss die Pusteblumen, bevor ihre Samen fliegen.“

## Garten 22: Die Lämmerweide

Drei Lämmer haben sich auf der Weide verteilt, eins hinter einer Hecke. Drei Pusteblumen stehen im Weg und säen sich alle 12 Sekunden aus. Tipps: Schaf „Hol deine Lämmer. Sie laufen neben dir her und mähen mit.“ Ziege „Friss die Pusteblumen, dann hat die Herde freie Bahn.“

## Garten 23: Der Aprilgarten

Zwei feuchte Senken nehmen gut ein Drittel des Gartens ein. Alle 22 Sekunden zieht ein Schauer durch, danach steht dort alles Ungemähte hoch. Zwei Lämmer helfen. Drei Pusteblumen stehen in den Senken, Samen fliegen hier keine. Tipps: Schaf „Mäh die feuchten Senken, bevor der Schauer vorbei ist. Danach steht das Gras doppelt so hoch.“ Ziege „Friss die Pusteblumen aus den Senken. Hier fliegen keine Samen.“

## Garten 24: Der Lämmerpferch

Zwei Pferche liegen am Zaun, zusammen ein Achtel der Wiese. Drei Lämmer warten verstreut, drei Pusteblumen säen sich aus. Tipps: Schaf „In den Pferch passen nur die Lämmer. Bring sie zum Schlupf und hol sie später wieder ab.“ Ziege „Friss die Pusteblumen. In den Pferch kommst auch du nicht.“

## Garten 25: Die Maiwiese

Die große Dorfwiese im Mai: vier Lämmer, zwei Pferche, zwei feuchte Senken, vier Pusteblumen mit Samenflug und alle 26 Sekunden ein Regenschauer. In der Mitte steht der Maibaum. Zum Abschluss gibt es das Maifest (Auftrag in zeichnen.md), bis dahin das Picknick. Tipps: Schaf „Sammle die Lämmer zuerst, dann die Senken, dann die Pferche.“ Ziege „Friss die Pusteblumen, bevor sie sich aussäen.“

## Marker

| Name | Was | Größe | Eigenschaften |
| --- | --- | --- | --- |
| `Loewenzahn` | Pusteblume, hält das Schaf auf | Radius | `reichweite`, `kauzeit` |
| `Saat` | Platz, auf dem eine Pusteblume keimen kann | Radius | `reichweite`, `kauzeit` |
| `Samenflug` | Takt des Samenflugs, einmal je Garten | | `takt` (s) |
| `Lamm` | Lamm, das auf das Schaf wartet | | |
| `Regen` | Takt der Schauer, einmal je Garten | | `takt`, `dauer` (s) |
| `Wuchs` | feuchte Senke, in der das Gras nach dem Schauer hochschießt | halbe Breite und Tiefe | |
| `Pferch` | eingezäunte Fläche nur für Lämmer | halbe Breite und Tiefe | |
| `Schlupf` | Durchschlupf des Pferchs, in dem oder an dem er liegt | | |

Tulpen sind `Blumen`, Obstbäume sind `Baum`. Die Welt bestimmt ihr Aussehen.

## Der Zeit-Bot

Die Ziege frisst die jeweils nächste Pusteblume. Das Schaf holt zuerst die Lämmer, die es erreichen kann, bringt sie zum nächsten Pferch mit ungemähtem Gras und mäht dann wie gewohnt. Lämmer, die am Schlupf fertig warten, holt es wieder ab. Gras im Pferch lässt es den Lämmern.

## Reihenfolge der Umsetzung

1. Welt `Frühling` mit Kartenseite, Himmel und Platzhaltern. Markerdateien der fünf Gärten. *Erledigt.*
2. Pusteblumen, Lämmer, Regen, Pferch mit Tests. Snapshot-Version 8. *Erledigt.*
3. Bot, Zielzeiten, Bilder. *Erledigt: Löwenzahnwiese 2:00, Lämmerweide 1:55, Aprilgarten 2:45, Lämmerpferch 2:25, Maiwiese 3:10. Mit Lämmern mäht das Schaf so schnell, dass die Gärten trotz ihrer Größe kurz sind. Echte Läufe stehen noch aus.*
4. Nach Lieferung: Modelle, Pflanzen, Lämmer, Kulisse, Karte, Maifest und Klang einbauen und die Platzhalter entfernen.
