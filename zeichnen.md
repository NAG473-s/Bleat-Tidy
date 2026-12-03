# Zeichen- und Blender-Aufträge

Hier steht alles, was gezeichnet oder in Blender gebaut werden muss. Bis ein Auftrag geliefert ist, verwendet das Spiel einen Platzhalter. Ist er erledigt, wandert er nach unten zu „Erledigt“, und der Platzhalter fliegt raus.

## Offen

### 1. Spielsymbol

- **Wofür:** das Symbol der `.exe`. Es erscheint in Titelleiste, Taskleiste, Explorer und Startmenü.
- **Platzhalter jetzt:** das Schaf-Porträt aus `assets/portraits/sheep.png`. Es hat nur 160 px und ist auf 256 px hochgerechnet, deshalb wirkt es groß unscharf.
- **Liefern:** `art/icon.png`, quadratisch, 1024 × 1024 px, transparenter Hintergrund (PNG mit Alphakanal). Gezeichnet oder in Blender gerendert, beides geht.
- **Gestaltung:**
  - Auch bei 16 × 16 px noch erkennbar: ein klares Motiv, kräftige Umrisse, wenige Details, keine Schrift.
  - Passend zum Spiel: Schaf, Ziege oder beide im Stil der Low-Poly-Modelle und Porträts.
  - Farben der Oberfläche: Creme `#FAF5E6`, Salbei `#E3E8CC`, Tonrot `#C26140`, Dunkelgrün `#21382E`.
  - Das Motiv füllt die Fläche fast ganz aus, etwa 5 % Rand.
  - Zum Prüfen auf 16 und 32 px verkleinern und neben andere Taskleisten-Symbole halten.
- **Einbauen:** `python art/make_icon.py art/icon.png` erzeugt daraus `art/icon.ico` mit allen Windows-Größen. Danach das Spiel neu bauen.

## Erledigt

Noch nichts.
