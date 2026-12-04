# Planung: Welt 6, Der Sommer (Garten 26 bis 30)

Die Lämmer sind groß geworden, das Jahr steht in voller Blüte. Schaf und Ziege fahren in die Sommerfrische auf ein altes Gut am See. Im Kirschgarten sind die Kirschen reif, um die Rosen wuchern dornige Säume, hinter hohen Hecken liegen Gartenzimmer mit schweren Pforten, und auf dem Spielplatz wartet die Wippe. Bisher räumte die Ziege den Weg frei, und das Schaf mähte. Im Sommer helfen sich die beiden auf neue Art: Die Ziege schüttelt Kirschen herunter, schneidet die Säume, hält Pforten auf und schickt das Schaf über die Hecke. Das Schaf hält ihr die Pforte auf.

Jeder Garten bringt **eine** neue Mechanik und mischt sie mit bekannten. Der letzte Garten verbindet alles.

| Garten | Neu | Wiederkehrend | Weide | Ziel |
| --- | --- | --- | --- | --- |
| 26 Der Kirschgarten | Kirschbäume, die die Ziege schüttelt | Brombeeren in der Mauerlücke, Beete, hohes Gras | 28 × 16 m | 80 % |
| 27 Der Rosengarten | Rosensäume, die nur die Ziege schneidet | Kirschbaum, Disteln, Beete | 30 × 18 m | 80 % |
| 28 Die Heckenzimmer | Pforten mit Trittplatte | Rosen, Kirschbäume, Heuballen | 32 × 18 m | 80 % |
| 29 Der Spielplatz | Wippe über der Buchshecke | eine Pforte, Rosen, Kirschbäume, Disteln | 34 × 20 m | 80 % |
| 30 Das Seegut | alles zusammen | alles von 26 bis 29, Heuballen | 40 × 24 m | 80 % |

## Rahmen

- **Gleiche Regeln wie in den anderen Welten:** kein Scheitern, drei Sterne, große Weiden mit mitlaufender Kamera, Zielzeiten vom Zeit-Bot, danach echte Läufe.
- **Keine Uhr:** Im Sommer gibt es keinen neuen Takt. Es ändert sich nur etwas, wenn ein Tier etwas tut.
- **Freischaltung:** Garten 26 öffnet sich nach der Maiwiese.
- **Alles aus Blender:** Bis die Modelle geliefert sind, spielen die Gärten mit Platzhaltern aus einfachen Formen und Markerdateien in `assets/gardens/` (erzeugt von `art/sommer_markers.py`). Die Aufträge stehen in [zeichnen.md](zeichnen.md), Nummer 54 bis 63.
- **Online:** Der Gastgeber rechnet. Kirschen, Kirschglück und Wippe gehen in den Snapshot, Protokollversion 9. Säume und Pforten reisen in den vorhandenen Feldern mit: Ob eine Pforte offen ist, folgt aus den Positionen der Tiere und Ballen.
- **Die alten Gärten bleiben, wie sie sind:** Jede neue Regel greift nur, wo ihre Marker liegen.

## Neue Mechaniken

- **Kirschbäume und Kirschglück (alle Sommergärten):** Ein `Kirschbaum` steht im Weg wie ein Baum. Steht die Ziege daneben und schaut ihn an, schüttelt sie ihn mit ihrem Knopf. Dann fallen seine Kirschen, meist sechs, rund um den Stamm ins Gras, nie neben ein Blumenbeet. Jeder Baum lässt sich einmal schütteln. Jede Kirsche, die das Schaf frisst, gibt zwei Sekunden Kirschglück, höchstens zwölf. Solange es anhält, mäht das Schaf eine gut anderthalbmal so breite Bahn. Blumen frisst es dabei nur mit dem normalen Biss, das Glück kostet also nie eine Blume. Hohes Gras braucht weiter zwei Bisse.
- **Rosensaum (Garten 27 bis 30):** `Rosen`-Büsche stehen im Weg wie Bäume. Um jeden Busch liegt ein Saum aus dornigem Gras, etwa einen Meter breit. Das Schaf läuft darüber, frisst ihn aber nicht und schüttelt den Kopf, wenn es es versucht. Die Ziege schneidet den Saum im Vorbeigehen. Er zählt zur Wiese wie jedes andere Gras, es bleibt bei einem Balken. Eine Runde um den Busch schneidet den ganzen Saum.
- **Pforte mit Trittplatte (Garten 28 bis 30):** Hohe Hecken umschließen Gartenzimmer. Ihre `Pforte` ist zu. Sie geht auf, solange ein Tier auf einer ihrer `Platte`n steht oder ein Heuballen darauf liegt. Solange ein Tier in der Pforte steht, schließt sie nicht. Von innen geht sie immer auf: Hinaus kommt jeder allein. Jede Platte liegt mindestens 2,5 m von der Pforte entfernt, allein kommt also keiner hinein. Eine Perlenschnur auf dem Boden zeigt, welche Platte welche Pforte öffnet. Ein Heuballen, den die Ziege auf die Platte rollt, hält die Pforte für immer offen.
- **Wippe (Garten 29, 30):** Eine `Wippe` liegt quer über einer niedrigen Buchshecke. Die Ziege springt darüber, das Schaf nicht. Steht das Schaf auf einem Ende und springt die Ziege auf das andere, fliegt das Schaf eine Sekunde lang über die Hecke und landet 2,4 m hinter der Ziege. Ein goldener Ring zeigt, wo das Schaf stehen muss, eine Perlenreihe zeigt die Landestelle. Die Landestelle liegt nie in Blumen, in einer Hecke oder auf einem Hindernis. Die Wippe geht in beide Richtungen.

## Garten 26: Der Kirschgarten

Eine niedrige Mauer teilt den Garten, in ihrer Lücke wuchern Brombeeren. Fünf Kirschbäume tragen reife Kirschen, einer steht mitten im hohen Gras. Zwei Sommerbeete dürfen nicht gefressen werden. Tipps: Schaf „Friss die Kirschen unter den Bäumen. Dann mähst du eine Weile viel breiter.“ Ziege „Stell dich an einen Kirschbaum und drück deinen Knopf. Dann fallen die Kirschen.“

## Garten 27: Der Rosengarten

Zehn Rosenbüsche, sechs davon in der Mitte. Ihre Säume machen gut ein Fünftel der Wiese aus. Ohne die Ziege bleibt das Schaf unter 80 Prozent. Dazu drei Disteln, ein Kirschbaum und zwei Beete. Tipps: Schaf „An den Rosen hängen Dornen. Den Saum um die Büsche schneidet die Ziege.“ Ziege „Lauf Runden um die Rosenbüsche. Dabei schneidest du den Saum.“

## Garten 28: Die Heckenzimmer

Drei Gartenzimmer liegen hinter hohen Hecken, zusammen zwei Fünftel der Wiese. Im westlichen steht hohes Gras, da muss das Schaf hinein. Im mittleren stehen zwei Disteln und zwei Rosen, da muss die Ziege hinein, und das Schaf hält ihr die Pforte auf. Vor dem östlichen liegt ein Heuballen zwei Zellen vor der Trittplatte. Für 80 Prozent braucht das Schaf mindestens zwei Zimmer. Tipps: Schaf „Stell dich auf die Trittplatte, dann geht die Pforte für die Ziege auf. Hinaus kommst du immer allein.“ Ziege „Halt dem Schaf die Pforte auf. Oder schieb den Heuballen auf die Platte.“

## Garten 29: Der Spielplatz

Zwei Buchshecken teilen den Spielplatz in drei gleich große Teile. Über jede Hecke führt eine Wippe. In den östlichen Teil führt auch eine Pforte in einer hohen Hecke, hinaus geht es dort immer allein. Das Schaf beginnt im Westen und braucht alle drei Teile. Dazu Rosen, zwei Kirschbäume und drei Disteln. Tipps: Schaf „Stell dich auf ein Ende der Wippe. Springt die Ziege aufs andere, fliegst du über die Hecke.“ Ziege „Stell dich auf das freie Ende der Wippe und spring, sobald das Schaf auf dem anderen steht.“

## Garten 30: Das Seegut

Das Gut am See. Am Ufer liegt der Steg, eine lange Buchshecke mit einer Wippe trennt das Ufer von der Wiese. Im Osten liegt der Rosengarten hinter hohen Hecken mit zwei Pforten, eine zum Ufer und eine zur Wiese. Drei Kirschbäume, fünf Rosen und drei Disteln, ein Heuballen liegt drei Zellen vor der Platte der Südpforte.

So greift alles ineinander:
- Vom Ufer zur Wiese führen zwei Wege: über die Wippe oder durch den Rosengarten. Für beide braucht das Schaf die Ziege, einmal auf dem Brett, einmal auf der Platte.
- Die Säume im Rosengarten schneidet die Ziege. Über die hohe Hecke kommt sie nicht, das Schaf muss ihr die Pforte aufhalten.
- Ein Kirschbaum steht im Rosengarten. Seine Kirschen fallen dort, wo das Schaf als Nächstes mäht.
- Wer am Ufer Kirschen frisst und gleich über die Wippe fliegt, bringt fast das ganze Glück ins hohe Gras mit.
- Liegt der Heuballen auf der Platte, bleibt der Rosengarten von der Wiese aus offen.

Zum Abschluss gibt es die Floßfahrt (Auftrag in zeichnen.md), bis dahin das Picknick am Steg. Tipps: Schaf „Über die Hecke kommst du mit der Wippe oder durch den Rosengarten. Nimm die Kirschen mit.“ Ziege „Roll den Heuballen auf die Platte an der Südpforte. Dann bleibt der Rosengarten offen.“

## Marker

| Name | Was | Größe | Eigenschaften |
| --- | --- | --- | --- |
| `Kirschbaum` | Kirschbaum, den die Ziege schüttelt, steht im Weg wie ein Baum | Radius des Stamms | `kirschen` (Anzahl, 6), `wurf` (m, 2,4) |
| `Rosen` | Rosenbusch mit dornigem Saum | Radius des Buschs | `dornen` (m, 0,9) |
| `Pforte` | Pforte in einer hohen Hecke, Blickrichtung aus dem Zimmer hinaus | halbe Breite und Tiefe | `scharnier` (`links` oder `rechts`, nur Aussehen) |
| `Platte` | Trittplatte, gehört zur nächsten Pforte | Radius | |
| `Wippe` | Wippe über einer Buchshecke, die lange Seite ist das Brett | halbe Breite und Tiefe | `weite` (m, 2,4) |
| `Floss` | Treffpunkt für die Floßfahrt am Steg | | |

Hohe Hecken sind `Block`, Buchshecken sind `Mauer`, Sommerblumen sind `Blumen`. Die Welt bestimmt ihr Aussehen.

## Der Zeit-Bot

Die Ziege frisst das Unkraut, rollt Heuballen auf ihre Trittplatten, schüttelt die Kirschbäume und schneidet die Rosensäume. Das Schaf frisst Kirschen in der Nähe, wenn sein Glück fast aufgebraucht ist, und mäht sonst das nächste Gras ohne Saum. Läuft ein Tier gegen eine geschlossene Pforte, stellt sich das andere auf die nächste Platte, bis es durch ist. Kommt das Schaf an ein Stück Gras nicht heran, geht es zur Wippe, und die Ziege springt aufs andere Ende. Solo erledigt erst die Ziege ihre Arbeit, dann mäht das Schaf. Nur zum Aufhalten einer Pforte und zum Wippen läuft das andere Tier dazwischen. Jeder dieser Pläne gibt nach 25 Sekunden auf und versucht später etwas anderes.

## Reihenfolge der Umsetzung

1. Welt `Sommer` mit Kartenseite, Himmel und Platzhaltern. Markerdateien der fünf Gärten. *Erledigt.*
2. Kirschen, Rosensaum, Pforten und Wippe mit Tests. Snapshot-Version 9. Die Bot-Tabelle der Gärten 1 bis 25 vorher und nachher vergleichen, sie darf sich nicht ändern. *Erledigt, die Tabelle ist gleich geblieben.*
3. Bot, Zielzeiten, Bilder. Danach echte Läufe, denn das Kirschglück verkürzt die Zeiten. *Erledigt: Kirschgarten 2:05, Rosengarten 2:15, Heckenzimmer 3:20, Spielplatz 3:00, Seegut 3:55. Echte Läufe stehen noch aus.*
4. Nach Lieferung: Modelle, Kirschbaum, Rosen, Pforten, Wippe, Pflanzen, Kulisse, Karte, Floßfahrt und Klang einbauen und die Platzhalter entfernen.
