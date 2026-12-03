# Zeichen- und Blender-Aufträge

Hier steht alles, was gezeichnet oder in Blender gebaut werden muss. Bis ein Auftrag geliefert ist, verwendet das Spiel einen Platzhalter. Ist er erledigt, wandert er nach unten zu „Erledigt“, und der Platzhalter fliegt raus.

## Offen

Derzeit sind keine Zeichenaufträge offen.

## Erledigt

### 1. Spielsymbol

Das Windows-Spielsymbol zeigt einen Schafkopf mit cremefarbener Wollhaube, dunkelgrüner Kontur und tonrotem Halstuch. Das Motiv hat rund fünf Prozent transparenten Rand. Die Größen 16 und 32 Pixel wurden neben anderen Anwendungssymbolen auf hellem und dunklem Grund geprüft.

- [Bearbeitbare Blender-Datei](art/icon.blend)
- [Transparentes PNG mit 1024 × 1024 Pixeln](art/icon.png)
- [Windows-Icon](art/icon.ico) mit 16, 24, 32, 48, 64, 128 und 256 Pixeln

Nach einer Änderung am PNG erzeugt `python art/make_icon.py art/icon.png` die ICO-Datei neu. Der nächste Windows-Build übernimmt sie in die EXE.
