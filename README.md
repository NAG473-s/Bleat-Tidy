# Bleat & Tidy

Ein kleines 3D-Rasenmähspiel mit Schaf und Ziege, gebaut mit Rust, Bevy und Blender. Das Schaf frisst sichtbare Bahnen ins Gras, die Ziege frisst Brombeeren und Disteln weg, die dem Schaf den Weg versperren. Sind alle Ranken und Disteln weg und mindestens 80 Prozent der Wiese gemäht, ist der Gartenauftrag erfüllt.

![Schaf und Ziege mähen die Obstwiese](art/obstwiese.webp)

## Spielen

Mit einer aktuellen stabilen Rust-Toolchain im Projektverzeichnis starten.

```sh
cargo run --release --locked
```

Das Spiel beginnt im Hauptmenü. Dort geht es weiter zum nächsten Garten, zur Gartenauswahl, zu den Einstellungen (Lautstärke, Vollbild) und zum Abspann. Enter spielt, G, E und A öffnen die Menüs, Esc führt zurück, F11 schaltet jederzeit auf Vollbild. Ein Garten öffnet sich, wenn der vorige geschafft ist. Sterne, Bestzeiten und Einstellungen speichert das Spiel in `%APPDATA%\Bleat & Tidy\spielstand.txt`.

Der erste Build kompiliert Bevy. Das Spiel öffnet kein Konsolenfenster, Meldungen erscheinen im Terminal von `cargo run`. Unter Windows werden Rust über rustup und die Build Tools für Visual Studio mit „Desktopentwicklung mit C++“ benötigt. rustup bietet sie bei der Installation an. Unter Linux verwendet das Spiel X11, Vulkan und ALSA. Zum Bauen werden ein C-Linker, pkg-config sowie die Entwicklungsdateien für ALSA und udev benötigt, auf Debian und Ubuntu etwa `build-essential pkg-config libasound2-dev libudev-dev`.

| Aktion | Solo | Lokaler Koop an einer Tastatur |
| --- | --- | --- |
| Laufen | WASD, Pfeiltasten, linker Stick, ein Ziel anklicken oder die Maustaste gedrückt halten, dann läuft das Tier dem Zeiger nach, das Schaf um die Blumenbeete herum | Schaf mit WASD oder Gamepad 1, Ziege mit Pfeiltasten oder Gamepad 2 |
| Tier wechseln | Tab, 1 für das Schaf, 2 für die Ziege, oder Porträt anklicken | Jede Person spielt ein Tier |
| Bahn halten oder stoppen | Leertaste als Schaf | Leertaste |
| Über die niedrige Mauer oder schmale Bachstellen springen | Leertaste als Ziege | Rechte Strg-Taste |
| Heuballen schieben, Kuhglocke läuten (Alm), Siel öffnen (Küste), Kirschbaum schütteln (Sommer) | Leertaste als Ziege, davor stehend | Rechte Strg-Taste |
| Ganze Weide zeigen (Alm) | Q gedrückt halten | Q gedrückt halten |
| Spielmodus wechseln | F2 oder Schaltfläche oben rechts | F2 oder Schaltfläche oben rechts |
| Pause, Ton umschalten | Esc oder P, M für Ton | Dieselben Tasten |

Beide Tiere fressen automatisch in Reichweite. Richtest du das Schaf aus und aktivierst **Bahn halten**, mäht es beim Wechsel zur Ziege weiter. An einer Begrenzung stoppt es. Im Pausen- und Abschlussmenü startet **R** den Garten neu, **N** öffnet den nächsten Garten, sobald er freigeschaltet ist. Von dort geht es auch zurück ins Hauptmenü oder zur Gartenauswahl. Im lokalen Koop wechseln sich die Tipps für Schaf und Ziege alle acht Sekunden ab.

### Mit Gamepad

| Aktion | Gamepad |
| --- | --- |
| Laufen | Linker Stick oder Steuerkreuz, halb gedrückt läuft das Tier langsamer |
| Bahn halten, springen, Ballen schieben, läuten, das Siel öffnen oder einen Kirschbaum schütteln | A |
| Tier wechseln | X |
| Ganze Weide zeigen (Alm) | LB gedrückt halten |
| Garten abschließen, wenn der Auftrag erfüllt ist | Y |
| Pause | Start |
| Koop ein- oder ausschalten | Select |
| In Menüs und Pause | Stick oder Steuerkreuz wählt, A bestätigt, B geht zurück |
| Gartenauswahl umblättern | LB und RB |

Im Koop steuert Gamepad 1 das Schaf und Gamepad 2 die Ziege. Mit nur einem Gamepad übernimmt es die Ziege, das Schaf bleibt auf WASD. Online steuert das Gamepad das eigene Tier. Die Tastensymbole im Spiel zeigen Tastatur oder Gamepad, je nachdem, was zuletzt benutzt wurde. Sie stammen aus Kenneys „Input Prompts“ (CC0).

Beim Start und beim Wechsel in einen neuen Garten zeigt ein Ladebildschirm die illustrierte Obstwiese, bis Modelle und Shader bereit sind. Die Zeit läuft erst danach.

Zwischen den Halmen im Dorf wächst Klee. Auf der Alm wechseln sich Blauschwingel, Borstgras und die gefächerten Blätter des Frauenmantels ab. Im Wind läuft eine Welle durch die Büschel. An den Hufen weichen die Halme zur Seite, beim Zupfen neigen sie sich zur Schnauze. Beim Mähen fliegen grüne Grasspitzen auf, beim Knabbern an einer Latsche dunkle Nadeln. Im Schlosspark erkennst du hohes Gras an den goldenen Ähren. Beim ersten Biss wird es kurz, beim zweiten bleiben Stoppeln stehen. Die Stoppeln liegen in Mährichtung. Im Dorf bleiben niedrige Kleeblätter zurück, auf der Alm einzelne strohfarbene Halme und an der Küste die dickeren Blätter der Salzwiese. Beim Wenden legt das Schaf neben die erste Bahn einen Streifen in der Gegenrichtung. Im Online-Koop sehen beide dasselbe Muster. [Mähspuren in den drei Welten](art/maehspuren.webp)

Frühlicht fällt durch den Obstgartenzaun, auf der Alm steht die Sonne höher und an der Küste ist das Licht weich. Im Winter werfen Bäume und Tiere lange Schatten über Schnee und Reifgras. Beim Mähen wandert der Schatten des Schafs über Halme und Stoppeln. [Die Wiese vor und nach der Überarbeitung](art/weidelicht.webp)

Im Pfarrgarten besucht das Tagpfauenauge die geschützten Beete. Auf der Alm fliegt der Apollo von Blüte zu Blüte, an der Küste der Hauhechel-Bläuling. Im Winter hüpft ein Rotkehlchen zwischen den Pflanzen. Kommen Schaf, Ziege oder Kuh nahe, fliegen die Besucher auf. Wird eine Pflanze abgefressen oder zertreten, bleiben ihre geknickten Blätter stehen. Aus dem Enzian lösen sich blaue oder violette Blütenblätter, aus dem Strandhafer helle Ährchen. [Die vier Besucher im Spiel](art/bluetenbesucher.webp)

Schaf, Ziege und Lämmer haben schmale Augen mit waagerechten Pupillen. An den beiden großen Tieren kannst du sehen, wie sich beim Blinzeln das Oberlid senkt oder sich ein einzelnes Ohr aufrichtet. Beim Gehen hebt die Ziege abwechselnd die diagonalen Hufpaare. Am roten Halstuch des Schafs reichen kurze Wolllocken bis an den Saum. [Die drei Tiere in Nahaufnahme](art/weidetiere.webp) · [Schaf und Ziege in Bewegung](art/tiergang.webp)

Das Schaf senkt den Kopf ins Gras und hebt ihn mit einem Büschel zwischen den Lippen wieder an. Beim seitlichen Kauen verschwinden die Halmspitzen im Maul. Die Ziege hat einen dunklen Rückenstreifen, eine helle Blesse und einen zweigeteilten Bart, der sich beim Kauen mitbewegt. Beim Sprung über den Bach zieht sie die Hufe an und streckt sie vor der Landung wieder aus. [Schaf und Ziege beim Fressen in Bewegung](art/fressbewegung.webp) · [Sprung über die Furt](art/bachfurt.webp)

An den Brombeerranken hängen rote und reife dunkelviolette Früchte. Die Ziege dreht sich zum Strauch und zieht einen Trieb zwischen die Lippen. Je kürzer der Strauch wird, desto tiefer greift sie mit der Schnauze. Zuerst lösen sich Früchte und Blattspitzen, dann liegen die Zweige frei. Läufst du weiter, erkennst du beim Zurückkommen, wie viel noch steht. An Disteln fliegt heller Samenflaum auf, am Almsteg lösen sich Nadelpaare und am Strand kurze Stücke Blasentang. [Brombeerhecke vorher und nachher](art/brombeerhecke.webp) · [Die Ziege in der Obstwiese, auf der Alm und am Strand](art/ziegenfutter.webp)

An den Apfelbäumen hängen die Früchte außen an kurzen Stielen. Im Frühling stehen rosaweiße Blüten an den Zweigspitzen. Im Sommer siehst du die Kirschpaare unter den Blättern, bevor die Ziege den Baum schüttelt. [Wiese und Baumkronen im Spiel](art/wiese-und-baeume.webp)

Die Dorfgärten stehen auf einem gesäumten Leinentuch. Im Schlosspark breiten sich unter den acht Brunnenstrahlen kleine Wellenringe aus. Auf der Alm fließt der Bach zwischen Trittsteinen hindurch und über den Weiderand ins Geröll. An der Viehtränke kräuselt sich das Wasser unter dem Holzrohr. [Wasser im Spiel ansehen](art/gartenwasser.webp)

Die Almweiden sind größer als der Bildschirm. Die Kamera folgt dem gewählten Tier und hält am Zaun an, im Koop behält sie beide im Bild. Mit Q oder LB gedrückt siehst du die ganze Weide. Ist das andere Tier außer Sicht, zeigt sein Porträt am Bildrand in seine Richtung. Ein Klick darauf wechselt zu ihm.

Jenseits der Kreuzzäune wachsen Lärchen und einzelne Grasbüschel zwischen den Felsbrocken. An den Almhütten kann die Ziege mit der Flanke eng am Dach entlangstreifen. Läuft sie mit den Hörnern voraus darauf zu, hält sie schon an der Traufe. [Die Ziege am Föhnhang](art/dachkante.webp)

Ist der Garten fertig, treffen sich Schaf und Ziege mit Hase, Igel und Ente am Picknickkorb. Im Garten begleitet eine gezupfte Melodie mit Streichern und Glockenspiel das Mähen, auf der Alm ein Walzer, unter dem der Bach rauscht. In den Menüs und in der Pause hörst du eine leisere Fassung. In den Einstellungen regelst du Musik und Effekte getrennt. **Ton** oben rechts schaltet beides stumm. [Gartenmusik](assets/audio/music.wav) · [Menüfassung](assets/audio/music_menu.wav)

An der Küste zeigt bei Ebbe feuchter Schlick den Verlauf der Priele. Bei Flut schimmern Wellen darüber. Die Ziege scheucht Silbermöwen auf und hebt das Sieltor, damit das Schaf den Koog mähen kann. Nach der Hallig legt am Kai ein Krabbenkutter mit Möwen im Gefolge ab. [Ebbe, Möwen und Siel im Spiel](art/kueste.webp) · [Den Kutter ansehen](art/kutter.webp)

Im Winter (Garten 16 bis 20) liegt Schnee über dem Gras. Wo die Ziege läuft, scharrt sie ihn weg, und das Schaf mäht hinter ihr her. Oben steht, wie viel Prozent der Wiese noch unter Schnee liegen. Wo es schneit, zählt dort kurz vor dem nächsten Schneefall ein Countdown herunter. Im freigescharrten Streifen erkennst du die geteilten Hufabdrücke der Ziege zwischen den bereiften Halmen. Auf dem blauen Eis verraten Risse und gefrorene Luftblasen, wo das Schaf ins Rutschen gerät. Nach dem Winterhof versammeln sich beide am geschmückten Stall, während die Laternen angehen. [Wintergärten im Spiel](art/winter.webp) · [Winterfest](art/winterfest.webp) · [Weltplanung Winter](planung-winter.md)

Im Frühling (Garten 21 bis 25) wächst die Herde. Lämmer warten hüpfend auf der Wiese. Kommt das Schaf nah genug, laufen sie links und rechts neben ihm her und mähen mit, Blumen lassen sie stehen. Oben steht, wie viele Lämmer du schon gefunden hast. Der Garten ist erst geschafft, wenn keins mehr fehlt. Pusteblumen säen sich aus: Kurz vor dem Samenflug lösen sich weiße Schirmchen, dann keimt neben jeder stehenden Pusteblume eine neue. Am niedrigen Durchlass im Holzzaun schlüpfen die Lämmer allein in den Pferch. Auf der Maiwiese springen sie zum Abschluss mit bunten Bändern um den Maibaum. [Weltplanung Frühling](planung-fruehling.md)

Im Sommer (Garten 26 bis 30) fahren Schaf und Ziege auf ein altes Gut am See und helfen sich gegenseitig. Die Ziege schüttelt die Kirschbäume. Wer die Kirschen frisst, mäht eine Weile breiter, oben läuft dann das Kirschglück ab. Um die Rosen schneidet die Ziege den dornigen Saum, der zur Wiese zählt wie jedes andere Gras. Pforten in hohen Hecken gehen nur auf, solange ein Tier oder ein Heuballen auf der Trittplatte steht, hinaus kommt jeder allein. Auf dem Spielplatz schickt die Ziege das Schaf mit der Wippe über die Hecke. Eine Uhr gibt es im Sommer nicht: Es ändert sich nur etwas, wenn ihr etwas tut. Am Seegut steigen die Tiere auf ein geschmücktes Floß. Zwischen Schilf und Schwalben treiben sie ins Abendlicht. [Weltplanung Sommer](planung-sommer.md)

[Lämmerweide, Heckenzimmer und die beiden Feste im Spiel](art/jahreszeiten.webp)

## Gärten und Sterne

| Garten | Neu darin |
| --- | --- |
| 1 Die Obstwiese | Brombeeren in der Mauerlücke, die Ziege springt über die Mauer |
| 2 Der Pfarrgarten | Blumenbeete, die das Schaf nicht fressen darf |
| 3 Der Schrebergarten | Disteln, an denen das Schaf nicht vorbeikommt, bis die Ziege sie frisst |
| 4 Der Schlosspark | Hohes Gras, über das das Schaf zweimal muss |
| 5 Der Vorgarten | Rasensprenger, vor denen das Schaf flieht, solange sie laufen |
| 6 Die Almwiese | Ein Bach, über den das Schaf nur auf dem Steg kommt. Latschen versperren ihn, die Ziege springt an den schmalen Stellen mit den hellen Trittsteinen hinüber |
| 7 Der Kuhweg | Kühe ziehen ihre Runden, schieben das Schaf zur Seite und zertrampeln Enzian. Kommt die Ziege nah, trotten sie davon und machen dabei einen Bogen um die Beete |
| 8 Die Heuwiese | Heuballen versperren die Durchgänge zwischen den Koppeln. Nur die Ziege schiebt sie, eine Zelle pro Stoß, und keiner darf klemmen |
| 9 Der Föhnhang | Föhnböen treiben laufende Tiere davon und reißen gehaltene Bahnen ab. Wer stehen bleibt, hält sich. Kurz vorher legt sich das Gras flach, hinter Felsen und der Hütte ist Windschatten |
| 10 Die Gipfelalm | Alles zusammen: Bach und Steg, Kühe, Heuballen und Föhn. Die Glocke an der Hütte ruft die Kühe in den Stall, sobald der Weg frei ist. Zum Abschluss zieht der Almabtrieb durchs Tor |
| 11 Der Strand | Seetang im Spülsaum, in den das Schaf nicht tritt, und Strandhafer, der stehen bleiben muss |
| 12 Die Salzwiese | Priele: Bei Flut laufen sie voll, bei Ebbe kommt das Schaf hindurch. Die Ziege springt immer |
| 13 Der Seedeich | Möwenschwärme halten das Schaf von ihrem Platz und dem Gras darunter fern. Die Ziege scheucht sie auf, dann fliegen sie dorthin, wo sie am weitesten weg ist, aber nicht auf das Schaf |
| 14 Der Koog | Ein gefluteter Koog. Öffnet die Ziege das Siel am Deich, läuft er leer |
| 15 Die Hallig | Ebbe und Flut, Möwen, Siel und Seetang rund um die Warft |
| 16 Die Winterweide | Schnee liegt über dem Gras. Die Ziege scharrt ihn weg, erst dann kann das Schaf mähen |
| 17 Der Dorfteich | Der Teich ist zugefroren. Auf dem Eis rutscht das Schaf geradeaus, bis es ans Ufer kommt oder anstößt |
| 18 Der Tannenhof | Alle 24 Sekunden schneit es. Was freigescharrt, aber noch nicht gemäht ist, liegt wieder unter Schnee, nur unter den Tannen nicht |
| 19 Der Rodelhang | Schneekugeln stecken in den Durchgängen. Die Ziege rollt sie weg wie Heuballen, und sie nehmen den Schnee unter sich mit |
| 20 Der Winterhof | Schnee, Eis, Schneekugel und Schneefall auf einem großen Hof |
| 21 Die Löwenzahnwiese | Pusteblumen halten das Schaf auf wie Disteln. Alle 12 Sekunden fliegen ihre Samen, und jede stehende Pusteblume sät eine neue |
| 22 Die Lämmerweide | Drei Lämmer warten auf das Schaf. Eingesammelt laufen sie neben ihm her und mähen mit |
| 23 Der Aprilgarten | Alle 22 Sekunden zieht ein Schauer durch. Danach steht in den feuchten Senken alles Ungemähte hoch und braucht zwei Bisse |
| 24 Der Lämmerpferch | In die eingezäunten Pferche passen nur die Lämmer. Am Schlupf laufen sie hinein, grasen allein und warten dort, bis das Schaf sie abholt |
| 25 Die Maiwiese | Lämmer, Pferche, Pusteblumen und Regenschauer rund um den Maibaum |
| 26 Der Kirschgarten | Die Ziege schüttelt die Kirschbäume. Frisst das Schaf die Kirschen, mäht es eine Weile viel breiter und lässt die Blumen trotzdem stehen |
| 27 Der Rosengarten | Um die Rosenbüsche liegt dorniges Gras. Das Schaf frisst es nicht, die Ziege schneidet den Saum im Vorbeigehen |
| 28 Die Heckenzimmer | Pforten in hohen Hecken gehen nur auf, solange jemand auf der Trittplatte steht. Hinaus kommt jeder allein |
| 29 Der Spielplatz | Steht das Schaf auf der Wippe und springt die Ziege aufs andere Ende, fliegt das Schaf über die Buchshecke |
| 30 Das Seegut | Kirschen, Rosensäume, Pforten und Wippe am See |

![Pfarrgarten, Schrebergarten, Schlosspark und Vorgarten aus der Spielkamera](art/gaerten.webp)

Die Gartenauswahl führt ins Dorf, auf die Alm, an die Küste, in den Winter, in den Frühling und in den Sommer. Bild auf und Bild ab, LB und RB oder ein Klick auf den Reiter blättern um. Auf der Karte steht das Schaf am nächsten offenen Garten. Wähle eine Station, um ihre Besonderheit, Sterne, Bestzeit und Zielzeit anzusehen. Auch für gesperrte Gärten kannst du die Vorschau ansehen. [Dorfkarte](assets/ui/map.png) · [Almkarte](assets/ui/map_alm.png) · [Küstenkarte](assets/ui/map_kueste.png) · [Winterkarte](assets/ui/map_winter.png) · [Frühlingskarte](assets/ui/map_fruehling.png) · [Sommerkarte](assets/ui/map_sommer.png)

Ab 90 Prozent leuchten die letzten Halme golden. Ist keiner davon im Bild, zeigt ein Grasbüschel mit goldenen Spitzen am Bildrand zum nächsten, den das Schaf gerade mähen kann. Ein Klick darauf wählt das Schaf. Muss dort erst die Ziege ran, etwa an Schnee, Dornen oder Möwen, wählt er die Ziege. Ist genug gemäht, aber ein Lamm fehlt noch oder Unkraut steht, sagt der Tipp, was noch zu tun ist. Ist der Auftrag erfüllt, erscheint unten **Fertig**. **Enter** (am Gamepad Y) beendet den Garten, oder du mähst weiter. Im Abschlussbild gibt es drei Sterne: einen fürs Schaffen, einen für eine Zeit bis zur Zielzeit oben rechts und einen fürs saubere Arbeiten mit 95 Prozent gemähter Wiese und keiner kaputten Blume, ob gefressen oder zertreten. Schnell und sauber zugleich ist das Kunststück.

![Schaf, Ziege und ihre Gäste beim Abschlusspicknick](art/picknick.webp)

`cargo run --release -- --bot` lässt einen Bot alle Gärten durchspielen, ohne Fenster. Er misst solo und im Koop, wann das Ziel und wann 95 % erreicht sind, und schlägt daraus Zielzeiten vor. Weil er perfekt spielt, rechnet er seine Zeit auf einen Menschen um: 37 Sekunden zum Zurechtfinden plus 0,84 Sekunden je Bot-Sekunde. Auf größeren Weiden wachsen die 37 Sekunden mit der Wurzel der Fläche. Die Formel ist an echten Runden geeicht (Obstwiese 0:52, Schrebergarten 1:03, Schlosspark 1:20, Almwiese 1:48). Der Bot weicht Blumen nicht aus, seine Zeit gilt also für einen schnellen Lauf ohne Sauber-Stern. Die Zielzeiten im Spiel liegen 15 % darüber.

`cargo run -- --garden 3` startet direkt in einem Garten, `cargo run -- --unlock-all` öffnet alle Gärten zum Ausprobieren, ohne das im Spielstand zu speichern.

## Online-Koop über Steam

**Einladen** oben rechts öffnet das Steam-Overlay mit deiner Freundesliste. Wer einlädt, ist Gastgeber und spielt das Schaf. Der Freund spielt die Ziege und tritt über die Einladung bei oder in der Steam-Freundesliste über „Spiel beitreten“. Beide laufen mit WASD, den Pfeiltasten oder per Klick. Die Leertaste hält beim Schaf die Bahn und lässt die Ziege springen. Pause, Neustart, Fertig und der nächste Garten gelten für beide. **Verlassen** beendet die Partie.

Beide brauchen dieselbe Spielversion und einen laufenden Steam-Client. Ohne Steam fehlt der Button, der Rest des Spiels läuft wie gewohnt. Solange das Spiel keine eigene Steam-App-ID hat, verwendet es Valves Test-App 480. Steam zeigt dann „Spacewar“ als laufendes Spiel an, und der Freund muss Bleat & Tidy schon gestartet haben, bevor er die Einladung annimmt. Die App-ID steht als `STEAM_APP_ID` in [src/online.rs](src/online.rs). Ob die Verbindung zum laufenden Steam-Client klappt, prüft `cargo test --locked -- --ignored steam`.

## Modelle bearbeiten

Die Obstwiese, beide Tiere, Gras und Brombeeren liegen als eigene Collections in der ersten Blender-Datei. Die zweite enthält die vier weiteren Gärten, die Wiesenpflanzen vom Klee bis zu den Stoppeln, den Distelbusch, den Sprenger mit seinen Wasserbögen und den Hintergrund. In der dritten Datei liegen Picknickdecke und Gäste. Über das Szenenmenü oben rechts lässt sich jedes neue Modell einzeln öffnen. [Obstwiese.blend](art/Obstwiese.blend) · [Gaerten.blend](art/Gaerten.blend) · [Picknick.blend](art/Picknick.blend)

Die fünf Almweiden, die Bergkulisse, die Festkühe und die Almgräser liegen in einer vierten Blender-Datei. Im Szenenmenü lässt sich jede Weide einzeln öffnen. In der Szene **Almabtrieb** spielt die Leertaste den Festzug ab. Alle fünf Almweiden sind als Garten 6 bis 10 spielbar. Den Almabtrieb spielt das Spiel nach der Gipfelalm als Animation ab.

In der fünften Blender-Datei liegen die Küstengärten, ihre Pflanzen, die beiden Möwenposen, das Hubtor und der animierte Krabbenkutter. Die ursprünglichen Spielmarkierungen aus `assets/gardens` sind in die Gartenmodelle übernommen. In der Szene **Der Kutter legt ab** startet die Leertaste die Abfahrt. [Kueste.blend](art/Kueste.blend) · [Küstenplanung](planung-kueste.md)

[Blick auf die Gipfelalm](art/alm.webp) · [Alm.blend](art/Alm.blend) · [Almabtrieb ansehen](art/almabtrieb.webp) · [Almkarte](assets/ui/map_alm.png) · [Weltplanung](planung-alm.md)

Schaf, Ziege und Weidekuh haben in Blender eigene Formschlüssel für die beiden Schritte und zum Senken des Kopfs. Der Formschlüssel `Chew` bewegt den Unterkiefer von Schaf und Ziege beim Grasen. Die Ziege zieht beim Sprung zusätzlich die Beine an. Bei Schaf und Ziege gibt es für den Lidschlag und beide Ohren jeweils eine Pose mit erhobenem und eine mit gesenktem Kopf. Die Blender-Skripte erzeugen die Quelldateien und die zugehörigen GLB-Exporte. Das Porträt-Skript rendert Kopf und Halstuch beider Tiere aus der geöffneten Obstwiese. [Spielmodelle](assets/models)

Zu jeder Gartenkulisse gehören auch die unsichtbaren Spielmarkierungen, etwa `Schaf` und `Ziege` für die Startpunkte, `Luecke` für einen Mauerdurchgang sowie `Sprenger` für ein Wasserfeld und `Picknick` für die Decke. Blende in Blender die Overlays ein, um die Markierungen zu bearbeiten. Position, Skalierung und benutzerdefinierte Eigenschaften werden zusammen mit dem Garten als GLB exportiert. Diese Befehle übernehmen Änderungen aus den gespeicherten Blender-Dateien.

```sh
blender --background art/Obstwiese.blend --python-exit-code 1 --python art/export_models.py
blender --background art/Gaerten.blend --python-exit-code 1 --python art/export_models.py
blender --background art/Picknick.blend --python-exit-code 1 --python art/export_models.py
blender --background art/Alm.blend --python-exit-code 1 --python art/export_models.py
blender --background art/Kueste.blend --python-exit-code 1 --python art/export_models.py
```

Für einen vollständigen Neuaufbau aus den Skripten und den ursprünglichen Markervorlagen gelten diese Befehle. Dabei werden die Blender-Dateien neu geschrieben. [Markervorlagen](assets/gardens)

```sh
blender --background --python-exit-code 1 --python art/build_garden.py
blender --background --python-exit-code 1 --python art/build_gardens.py
blender --background --python-exit-code 1 --python art/build_picnic.py
blender --background --python-exit-code 1 --python art/build_alm.py
blender --background --python-exit-code 1 --python art/build_coast.py
blender --background --python-exit-code 1 --python art/build_seasons.py
blender --background art/Obstwiese.blend --python-exit-code 1 --python art/render_portraits.py
blender --background --python-exit-code 1 --python art/render_grass_icon.py
```

Die zehn Frühlings- und Sommergärten lassen sich in [Fruehling.blend](art/Fruehling.blend) und [Sommer.blend](art/Sommer.blend) bearbeiten. Jedes Gartenmodell enthält die Spielmarker seiner Vorlage. Die Abschlussfilme beginnen an den Markern `Maifest` und `Floss`.

Der `Block` einer Almhütte umfasst auch die überstehenden Dachbalken. Mit der Eigenschaft `dach` berücksichtigt das Spiel an diesen Kanten die Körperform der Tiere. Die visuellen Marker `Stroemung` und `Wasserkreis` liegen auf der Wasseroberfläche. Ihre Ausrichtung und Größe bestimmen, wo die Strömung schimmert oder ein Strahl Ringe schlägt.

`blender --background --python-exit-code 1 --python art/render_alm.py` nimmt die fünf Alm-Medaillons aus den exportierten Spielmodellen neu auf. `python art/test_alm.py` prüft Weidemaße, Dachkanten, den Abstand der Kuhwege, Trittsteine, Tierposen, Bodenursprünge und den Tor-Durchgang der vier Figuren.

`blender --background --python-exit-code 1 --python art/render_coast.py` rendert die fünf Küstenmedaillons. `python art/test_coast.py` prüft die Marker gegen ihre Vorlagen, die beiden Möwenposen, die Modellursprünge und die Abfahrt am Kai.

Das Hauptmenü zeigt eine illustrierte Obstwiese und einen eigenen Schriftzug mit beiden Tieren. In Blender lässt er sich mit F12 neu rendern. Die fünf Medaillons auf der Dorfkarte zeigen Ausschnitte aus der Spielkamera. [Logo-Quelldatei](art/logo.blend) · [Menügrafiken](assets/ui)

Öffne zum Bearbeiten des Windows-Spielsymbols `art/icon.blend`, rendere mit F12 und speichere das Renderbild als `art/icon.png`. Mit Pillow erzeugt `python art/make_icon.py art/icon.png` die sieben Größen für `art/icon.ico`. Der nächste Windows-Build bettet sie in die EXE ein. [Blender-Datei](art/icon.blend) · [Original-PNG](art/icon.png) · [Zeichenaufträge](zeichnen.md)

Mit NumPy und SciPy erzeugt `python art/make_music.py` beide Musikfassungen neu. `python art/make_alm_audio.py` erzeugt den Almwalzer und die sechs Almgeräusche. Mit `python art/make_coast_audio.py` entstehen die Küstenweise und die vier Küstengeräusche.

Die Spiellogik lässt sich mit `cargo test --locked` prüfen. Die Lizenzen für DM Serif Text und Barlow liegen neben den Schriftdateien in [assets/fonts](assets/fonts).
