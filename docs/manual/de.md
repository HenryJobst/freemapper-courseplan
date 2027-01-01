# Handbuch zu freemapper-courseplan

[Website](https://freemapper.de/de/) · [English](en.md) · [README](../../README.de.md)

Dieses Handbuch entsteht mit der ersten nutzbaren Version. Es wird Schritt für Schritt von der fertigen OOM-Karte zu
fertigen Bahnen führen, die OE auswertet und freemapper-print druckt, auch ohne Erfahrung mit der Kommandozeile.

Geplante Kapitel:

1. Was freemapper-courseplan macht
2. Installation
3. Mit einem KI-Assistenten
4. Ohne Assistent: Editor und Kommandozeile
5. Eine Veranstaltung anlegen: Karte, Disziplin, Kategorien
6. Posten setzen und beschreiben
7. Bahnen legen: Reihenfolge, Knickpunkte, Postennummern
8. Prüfen: Hinweise lesen, Ausnahmen begründen
9. Mit Purple Pen abgleichen
10. Weitergeben: IOF-XML für OE, Druck mit freemapper-print
11. Meldungen und was zu tun ist

## 2. Installation: das Programm aktuell halten

Wie du das Archiv entpackst und das Programm einträgst, steht in der [README](../../README.de.md#installieren). Dieses
Kapitel behandelt, was danach kommt: wie eine neue Version zu dir gelangt.

### Der Hinweis

Ein Release-Build sucht höchstens einmal am Tag nach einer neueren Version. Das geschieht nach `info` und beim Start
des Editors, dauert höchstens drei Sekunden und gibt eine Zeile auf stderr aus:

```
freemapper-courseplan 0.15.0 ist verfügbar (du hast 0.14.0). Aktualisieren mit: freemapper-courseplan update
```

Der Editor zeigt dieselbe Nachricht in der Statusleiste. Die Befehle, die nur mit deinen Dateien arbeiten (`init`,
`check`, `export` und die übrigen), prüfen nicht, ein Skript wartet also nie auf das Netz. Eine langsame oder
gescheiterte Prüfung bleibt still und wird am nächsten Tag wiederholt. Ist die Variable `CI` gesetzt, läuft keine
Prüfung. Ein selbst aus dem Quellcode gebautes Programm prüft nie und aktualisiert sich nie; `update` verweist dann auf
`git pull` und `cargo build --release --locked`.

### Aktualisieren

```
freemapper-courseplan update
```

zeigt die neueste Version mit Versionshinweisen und Downloadgröße und fragt, bevor es installiert. `--yes` überspringt
die Frage (nötig, wenn kein Terminal angeschlossen ist), `--check` schaut nur nach und endet mit Exit-Code 10, wenn es
eine neuere Version gibt, und `--version 0.14.0` installiert eine bestimmte Version, auch eine ältere.

Das Programm prüft die Signatur der Version gegen einen eingebauten Schlüssel, dann die Prüfsummen des Downloads und
der entpackten Datei. Die neue Datei startet es mit `--version`, bevor es etwas austauscht. Schlägt eine dieser
Prüfungen fehl, wird nichts installiert. Die neue Version liegt danach unter demselben Pfad wie die alte, die
Eintragung bei deinem KI-Assistenten bleibt also gültig. Ein laufender MCP-Server behält die alte Version, bis der
Assistent ihn neu startet.

Der Programmordner muss für dich beschreibbar sein. Das Programm fragt nie nach Administratorrechten. Kann es dort nicht
schreiben, nennt es den Ordner und installiert nichts; entpacke das neue Archiv dann von Hand.

### Zurückgehen

```
freemapper-courseplan update --rollback
```

holt die Version vor der letzten Aktualisierung zurück. Die alte Datei bleibt als `freemapper-courseplan.previous`
neben dem Programm liegen (unter Windows `freemapper-courseplan.previous.exe`), bis die nächste Aktualisierung sie
ersetzt.

### Was die tägliche Prüfung tut

`update --mode notify` (Standard) sagt dir nur Bescheid. `--mode install` installiert eine neuere Version nach einem
Befehl, der geklappt hat, selbst und sagt es dir. `--mode off` schaltet die tägliche Prüfung ab. Die Einstellung steht
in `settings.toml` im Ordner `freemapper-courseplan` des Einstellungsordners deines Systems (unter macOS
`~/Library/Application Support/freemapper-courseplan`). Die Variable `FREEMAPPER_COURSEPLAN_UPDATE` überschreibt sie
für einen Lauf. Der MCP-Server installiert nie von selbst, in keinem Modus: Er sagt dem Assistenten Bescheid, und der
Assistent fragt dich, bevor er `install_update` aufruft.

### Was gesendet wird

Das Programm fragt `github.com` und `release-assets.githubusercontent.com` nach einer kleinen Datei (dem
Aktualisierungsmanifest und seiner Signatur) und, wenn du installierst, nach der Programmdatei. Es sendet einen festen
User-Agent mit Namen, Version und Repository des Programms, zum Beispiel
`freemapper-courseplan/0.15.0 (+https://github.com/HenryJobst/freemapper-courseplan)`. Es sendet keine Projektdaten,
keine Namen und keine Kennung. Andere Server lehnt es ab, auch wenn ein Server dorthin weiterleitet.

### Eine Version, die sich nicht selbst installieren kann

Eine Version kann die älteste Version anheben, die sie installieren darf. Dann endet `update --check` trotzdem mit 10
und nennt die Release-Seite; entpacke dieses Archiv einmal von Hand. Dasselbe gilt für die erste Version mit der
Aktualisierung: Versionen davor haben keinen Befehl `update`.

## 3. Mit einem KI-Assistenten

Der Assistent legt die Bahnen für dich. Dafür ist freemapper-courseplan ein „MCP-Server“, ein Werkzeug, das
KI-Assistenten nutzen können. Das Programm hat selbst keine KI. Der Assistent ruft dieselben Bearbeitungsfunktionen
auf wie die Kommandozeile, und jeder Aufruf speichert in deine Projektdatei.

### Einmal einrichten

- **Claude Desktop:**
  1. *Einstellungen > Entwickler > Konfiguration bearbeiten* öffnen.
  2. In die Datei `claude_desktop_config.json` eintragen, mit deinem eigenen Pfad (unter Windows mit doppelten
     Backslashes `\\`):

     ```json
     {
       "mcpServers": {
         "freemapper-courseplan": {
           "command": "/Users/anna/Documents/freemapper-courseplan/freemapper-courseplan",
           "args": ["mcp"]
         }
       }
     }
     ```

  3. Claude Desktop neu starten.
- **Claude Code:** im Terminal `claude mcp add freemapper-courseplan -- /Pfad/zu/freemapper-courseplan mcp`
  eingeben.
- **Andere Assistenten:** Jeder Assistent mit MCP-Unterstützung nimmt denselben Eintrag: das Programm und das
  Argument `mcp`.

Der Assistent liest die Werkzeugtexte in der Sprache deines Systems. Willst du die Sprache festlegen, schreibe
`"--lang", "de"` vor `"mcp"` in die Argumente oder setze `FREEMAPPER_LANG=de` in der Umgebung des Programms.
Werkzeugnamen und Feldnamen bleiben in jeder Sprache Englisch.

### Vom Assistenten einrichten lassen

Das Archiv enthält neben dem Programm die READMEs, die Lizenz, dieses Handbuch und `AGENTS.md`, eine Anleitung für
KI-Assistenten. Ein Assistent, der Befehle auf deinem Computer ausführen kann (etwa Claude Code oder Codex), lädt
das Programm herunter, prüft und entpackt es nach den Schritten in dieser Datei und arbeitet dann über die Befehlszeile;
einen Eintrag braucht er nicht. Nur ein Assistent, der keine Befehle ausführen kann, braucht den Eintrag von oben. Sag ihm:

> Lies AGENTS.md von github.com/HenryJobst/freemapper-courseplan und richte freemapper-courseplan ein.

Auf einem Mac entfernt er die Sperre für nicht signierte Programme und sagt dir das. Je nach Einstellung fragt er
vor jedem Befehl. Claude Desktop führt keine Befehle aus; dort trägst du das Programm von Hand ein, wie oben
beschrieben.

### Eine Bahn legen

Der Assistent sieht die Karte nicht. Er kann ihre Ausdehnung abfragen und für einen Punkt die Kartenobjekte im
Umkreis, jeweils mit Symbolnummer, Art (Punkt, Linie, Fläche) und Abstand. Namen wie „Südtür“ oder
„Sporthalle“ kennt er nicht, und wo ein Objekt genau liegt, sagt ihm die Abfrage auch nicht. Gib ihm deshalb
Positionen vor, in Kartenmillimetern oder bezogen auf die Ausdehnung der Karte, zum Beispiel:

> Lege eine Veranstaltung aus ~/karten/halle.omap an. Setze den Start ein Viertel vom linken Rand auf halbe Höhe
> und das Ziel 10 mm rechts daneben. Setze drei Posten über die Karte verteilt und sag mir zu jedem, welche
> Kartenobjekte im Umkreis von 2 mm liegen. Lege daraus die Bahn „Kurz“ für die Kategorie D10 an, setze die
> Postennummern und sag mir die Länge.

Der Assistent geht dann so vor:

1. Er legt die Veranstaltung an. Die Projektdatei liegt neben der Karte und heißt `halle.courseplan.toml`.
2. Er fragt die Ausdehnung der Karte ab, also ihre kleinste und größte Ecke in Kartenmillimetern, den Maßstab
   und die Kartenart, und rechnet daraus die Positionen aus.
3. Er setzt Start, Ziel und Posten an diese Positionen.
4. Er fragt für jeden Posten die Kartenobjekte in der Nähe ab und nennt dir Symbolnummern und Abstände, etwa
   „Symbol 521, Fläche, 0,4 mm“. Was das Symbol bedeutet, schlägst du im Symbolsatz der Karte nach.
5. Er legt die Bahn an, setzt die Postennummern und liest Länge und Anstieg.

Du kannst in einem späteren Gespräch weitermachen. Gib dem Assistenten den Pfad der Projektdatei, dann setzt er
dort an.

### Was du wissen solltest

- Pfade sind absolut oder beginnen mit `~`. Ein relativer Pfad wird abgelehnt, weil der Assistent den
  Arbeitsordner des Programms nicht kennt.
- Jede Änderung wird sofort gespeichert. Lehnt das Programm eine Änderung ab, etwa einen Punkt außerhalb der Karte
  oder einen vergebenen Code, bleibt die Datei, wie sie war, und der Assistent bekommt den Grund.
- Hat sich die Projektdatei geändert, nachdem der Assistent sie gelesen hat, etwa weil du im Editor einen Posten
  verschoben hast, schreibt das Programm nichts. Der Assistent bekommt „<Datei> hat sich auf der Platte geändert,
  nachdem es gelesen wurde. Es wurde nichts geschrieben. Lies das Projekt neu und wiederhole die Änderung“ und
  wiederholt die Änderung mit dem neuen Stand.
- Positionen stehen in Kartenmillimetern im Kartenmaßstab, y zeigt nach unten. Sieh dir jede Postenposition
  selbst auf der Karte an. `check` prüft Abstände, Winkel und Codes gegen die Regeln (Kapitel 8), aber nicht, ob
  der Posten am richtigen Objekt steht.
- Postennummern setzt das Programm nur, wenn der Assistent darum bittet. Ändert er danach Strecken oder die
  Reihenfolge, muss er sie neu setzen lassen. Eine Nummernlage, die für einen Posten oder in einer Bahn
  festgelegt ist, bleibt dabei stehen.
- Die automatische Platzierung setzt die Nummer hinter den Kreis, in Verlängerung der Strecke, die zum Posten
  hinführt. Knickt die Bahn kaum ab, läuft die weiterführende Strecke dort entlang, und die Nummer steht außen an
  der Spitze des Winkels. Auf Punkt- und Liniensymbolen der Karte steht sie nur, wenn kein freier Platz bleibt;
  Flächen darf sie überdecken. Gefällt dir die Lage nicht, setzt du sie selbst.
- Die Nummer steht 0,5 bis 5 mm vom Kreis entfernt (Abstand der Kreislinie zum Nummernfeld, Regel
  `wkb2026.number.gap`). Die automatische Platzierung beginnt bei 0,5 mm und rückt in 0,5-mm-Schritten nach
  außen, bevor sie von der bevorzugten Richtung abweicht. `check` warnt, wenn ein gespeicherter Abstand außerhalb
  liegt, etwa bei einer von Hand gesetzten Nummer mit 6 mm.
- Ändert sich die Reihenfolge einer Bahn, verliert jede Strecke, die jetzt zu einem anderen Bahnpunkt führt, ihre
  Knickpunkte, ihre Abflaggung und ihre Lücken. Der Assistent bekommt eine Liste dieser Strecken.
- Eine Lücke lässt einen Teil eines Postenkreises oder einer Strecke ungezeichnet, damit ein Kartensymbol lesbar
  bleibt. Der Assistent setzt sie mit `set_circle_gaps` und `set_leg_gaps`, auf der Kommandozeile heißt der Befehl
  `course gap`. Positionen zählen ab 1 wie auf der Karte, Durchlaufpunkte eingeschlossen. Eine Kreislücke ist ein
  Bereich in Grad, im Uhrzeigersinn von Osten aus wie auf der Karte; eine Streckenlücke ist ein Bereich in
  Kartenmillimetern entlang der Strecke, gemessen vom Mittelpunkt ihres ersten Postens. Jeder Aufruf ersetzt die
  ganze Liste; `--clear` oder eine leere Liste entfernt sie:

  ```sh
  freemapper-courseplan course gap halle.courseplan.toml Kurz --control 2 --range 20,60 --range 200,240
  freemapper-courseplan course gap halle.courseplan.toml Kurz --leg-after 1 --range 2,4.5
  freemapper-courseplan course gap halle.courseplan.toml Kurz --leg-from-start --clear
  freemapper-courseplan course gap halle.courseplan.toml Kurz --finish --range 0,90
  ```

  Überlappende Bereiche werden zusammengelegt. Ein Bereich ohne Ausdehnung, ein Bereich über mehr als einen
  Vollkreis und eine Streckenlücke, die hinter dem Ende der Strecke liegt, werden abgelehnt. Purple Pen teilt die
  Kreislücken eines Postens zwischen allen Bahnen in einem Druckmaßstab, das Projekt hält sie je Bahn.
  Der Befehl kopiert die Bereiche in jede andere Bahn, die den Posten besucht oder dort ins Ziel läuft, im selben
  Druckmaßstab, und in jeden Besuch des Postens in der genannten Bahn; `--no-same-scale` lässt die anderen Bahnen
  in Ruhe. Weichen Bahnen eines Maßstabs voneinander ab, verweigert der Purple-Pen-Export und nennt den Posten.
  Streckenlücken gehören nur zur genannten Bahn, wie Knickpunkte; dieselbe Strecke in einer anderen Bahn bekommt
  dieselben Lücken mit einem weiteren Aufruf. Der Editor zeichnet die Kreislücken eines Ziels, hat dafür aber keine
  Griffe; setze sie auf der Kommandozeile oder über MCP. Ziehst du einen Griff im Editor, werden die Bögen nach dem
  Loslassen neu gezeichnet.
- Einzel- und Score-Bahnen lassen sich bearbeiten (siehe Score-Bahnen unten). `info` nennt die Länge von
  Einzelbahnen; bei einer Score-Bahn nennt es Posten, Punkte und Zeitlimit, und `score length` misst sie.
  Mannschafts- und Staffelbahnen lassen sich noch nicht bearbeiten; das Programm sagt das.
- Die Projektdatei ist einfaches TOML. `freemapper-courseplan info <Projekt>` zeigt, was der Assistent getan hat, und `list controls|courses|specials|classes <Projekt>` führt die Einzelheiten auf; `map extent <Projekt>` und `map near <Projekt> --at X,Y --radius MM` berichten über die Karte. Alle nehmen `--json`. Das tut jeder andere Befehl, zu dem es ein MCP-Werkzeug gibt: `--json` gibt die Antwort des gleichnamigen Werkzeugs aus, mit `"ok": true`, und der Exit-Code bleibt, wie er ist. Nur `edit`, `start` und `mcp` kennen kein `--json`, weil sie Server sind. `--help` jedes Befehls nennt seine Exit-Codes (ADR 0115).

### Score-Bahnen

Auf einer Score-Bahn besuchen die Läufer die Posten in beliebiger Reihenfolge innerhalb eines Zeitlimits. Jeder
Posten zählt Punkte, und jede angefangene Minute über dem Limit kostet Punkte. Diese Befehle bauen eine solche
Bahn; `check` prüft sie (Abschnitt 8).

```sh
freemapper-courseplan course add halle.courseplan.toml Score45 --kind score --start S1 --finish F1 --time-limit 45
freemapper-courseplan score controls halle.courseplan.toml Score45 31,32,43,54
freemapper-courseplan score link add halle.courseplan.toml Score45 31 54
freemapper-courseplan score settings halle.courseplan.toml --value-max 5 --good-pace 4:10
freemapper-courseplan score course set halle.courseplan.toml Score45 --penalty 6
```

- Der Code trägt den Wert: die zweite Ziffer eines zweistelligen Codes, die letzte eines längeren. 43 zählt also
  3 Punkte, 54 zählt 4. `score controls` liest den Wert aus dem Code. Ein Wert, den du nach `=` schreibst, etwa
  `43=3`, muss dazu passen; weicht er ab, lehnt das Programm ab und rät, den Code zu ändern. `score value` folgt
  derselben Regel und repariert deshalb nur einen Wert in der Datei, der nicht mehr zu seinem Code passt. Ein Code
  ohne Wert, etwa `A1`, braucht einen: `A1=2`.
- Die Werte reichen von 1 bis zum höchsten Wert der Veranstaltung, standardmäßig 5, höchstens 9
  (`score settings --value-max`).
- Ohne `--penalty` speichert die Bahn keinen Abzug und nimmt den Standard: den höchsten Postenwert der Bahn,
  mindestens den höchsten Wert der Veranstaltung, damit sich eine Minute zu viel nie lohnt. Der Standard folgt den
  Posten. `score course set --penalty N` speichert eine eigene Zahl, `--no-penalty` kehrt zum Standard zurück.
- `score course set --column a|b|h|none` wählt die Spalte der Postenbeschreibung, in der die Punkte der Posten stehen; Vorgabe ist A, `none` zeigt dort keine Punkte. Purple Pen und freemapper-print lesen dieselbe Einstellung (`score-column`), das Score-Panel des Editors hat sie als Liste, und `sync` trägt sie in beide Richtungen (ADR 0126).
- Wer den Code eines Postens ändert (`control code`), gibt ihm den Wert des neuen Codes. Ein Code ohne Wert lässt
  den alten Wert stehen, und `check` meldet den Unterschied.
- Eine Verbindung nennt zwei Posten, die der Läufer direkt nacheinander anlaufen muss, in beliebiger Richtung. Wer
  das nicht tut, wird disqualifiziert. Ein Posten hat höchstens zwei Verbindungen, und Verbindungen dürfen keinen
  Ring schließen. Ein Posten mit Verbindung bleibt in der Bahn, bis du die Verbindung entfernst
  (`score link remove`).
- `score settings` schreibt den Abschnitt `[score]` der Veranstaltung: Wertebereich, die Pace eines guten und eines
  sehr guten Läufers (Sekunden je Kilometer oder `4:10`), die Zielbänder (`--good-band 87-93`, `--very-good-band 95-100`, in Prozent), ihre Toleranz (`--band-tolerance 3`, 0 bis 10 Prozentpunkte), den Anteil schwerer Posten und den Startwert. Vier Abstände
  in Metern im Gelände regeln, wo Posten stehen (ADR 0072): `--value1-min` (150 m) ist der kleinste Abstand eines
  Postens von Start und Ziel, ab dort beginnt Wert 1; `--min-gap` (100 m, nicht kleiner) der kleinste Abstand zweier
  Posten; `--high-value-gap` (200 m, mindestens `--min-gap`) der kleinste Abstand zweier hochwertiger Posten, also
  der oberen vier Zehntel der Werte (4 und 5 bei höchstem Wert 5); `--max-reach` der größte Abstand vom Start. Ohne
  ihn gilt automatisch ein Viertel der Strecke, die der gute Läufer im Zeitlimit schafft (900 m bei 15 Minuten und
  4:10 min/km); `--auto-reach` kehrt dazu zurück. Ein Abstand ist ein ganzer Wert in Metern.
- Jeder dieser Befehle nimmt `--json` und gibt aus, was das gleichnamige MCP-Werkzeug antwortet
  (`add_score_course`, `set_score_controls`, `set_control_value`, `add_score_link`, `remove_score_link`,
  `set_score_settings`, `set_score_course_details`). Der Editor führt dieselben Operationen aus, und Rückgängig
  nimmt jede zurück.
- Knicke, Strecken, Postennummern und `course controls` gehören zu Einzelbahnen; eine Score-Bahn lehnt sie ab.
  Kategorien, Druckmaßstab, `course rename` und `course remove` gelten für beide. Mannschafts- und Staffelbahnen
  lassen sich noch nicht bearbeiten.
- Der IOF-XML-Export schreibt auch Score-Bahnen (siehe Export unten). Der Purple-Pen-Export schreibt ihre Posten mit den Werten als Punkte und sagt, dass Zeitlimit, Abzug und Pflichtverbindungen im Projekt bleiben. Der Editor zeichnet Score-Bahnen und hat ein
  Score-Fenster (siehe „Das Score-Fenster“ im Editor-Kapitel).

#### Listen und Auswertungsbogen

```sh
freemapper-courseplan export hall.courseplan.toml --course Score45 --csv score45.csv --sheet score45.md
```

`--csv` schreibt eine Zeile je Posten: `code,value,x_mm,y_mm`, nach Code geordnet, mit Positionen in Kartenmillimetern im Kartenmaßstab (y zeigt nach unten) und einem Punkt als Dezimaltrenner. `--sheet` schreibt den Auswertungsbogen als Markdown, ein Text, der sich so gut drucken lässt: das Zeitlimit, den Abzug je angefangene Minute (den gespeicherten oder den Standard), die Regel, dass bei gleicher Punktzahl gewinnt, wer schneller ist, die Pflichtverbindungen mit der Regel, dass disqualifiziert wird, wer eine Verbindung nicht direkt läuft, und eine Tabelle der Posten mit ihren Werten. Beide brauchen `--course` und lehnen eine Bahn ab, die keine Score-Bahn ist. Eine vorhandene Datei wird ersetzt. Die Werkzeuge heißen `export_score_csv` und `export_score_sheet`, mit `project`, `course` und `path` (Endung `.csv` oder `.md`). Die Entscheidungen stehen in ADR 0070.

#### Vorschläge, Entwurf und Länge

Diese drei Befehle lesen die Karte und suchen Wege auf einem Raster der Kartensymbole (ohne Höhen). Auf einer großen
Karte brauchen sie deshalb einige Sekunden. Start und Ziel müssen außerhalb von Gebäuden und gesperrten Gebieten
liegen; sonst meldet das Programm, dass Start oder Ziel nicht erreichbar ist.

```sh
freemapper-courseplan score suggest hall.courseplan.toml --limit 30
freemapper-courseplan score draft hall.courseplan.toml Score45 --time-limit 45
freemapper-courseplan score draft hall.courseplan.toml Score45 --time-limit 45 --apply
freemapper-courseplan score length hall.courseplan.toml Score45
```

- `score suggest` listet Postenplätze, die beste Routenwahl zuerst, jeweils mit Position, Symbolcode des
  Kartenobjekts, Routenwahl und Schwierigkeit von 0 bis 1, der Zeit vom Start für den guten Läufer und dem Wert, den
  der Posten bekäme. Es schreibt nichts. `--limit` setzt die Anzahl (standardmäßig 60, höchstens 200),
  `--min-distance` den kleinsten Abstand in Kartenmillimetern (standardmäßig die Einstellung `min_gap_m`, 100 m im
  Gelände). Plätze näher als `value1_min_m` an Start oder Ziel und, mit `--course`, weiter als die Reichweite vom Start
  entfernt fallen weg. `score draft` hält zusätzlich den Abstand hochwertiger Posten ein; `check` warnt, wenn eine
  Bahn ihn oder den Mindestabstand unterschreitet. `--course NAME` nimmt Start und Ziel dieser Score-Bahn (`--start` und `--finish` haben weiter
  Vorrang); ohne die Option gelten der erste Start und das erste Ziel des Events. Plätze in Sperr- und Gefahrengebieten, auf oder in Kartenflächen mit dem Symbol 520, 709 oder 714 und näher als 4 m an einem gesperrten Weg sind ausgeschlossen. Mit `--json` und über MCP hat jeder Kandidat außerdem einen freien `code`, der seinen Wert trägt. Er ist `null`, wenn kein freier Code mehr da ist: Nur die bestplatzierten Kandidaten bekommen einen.
- `score draft` wählt aus diesen Plätzen Posten und gibt ihnen Werte und Codes. Der gute Läufer holt dann im Limit
  standardmäßig 87 bis 93 Prozent aller Punkte, der sehr gute Läufer schafft alle Posten und ist standardmäßig nach
  95 bis 100 Prozent des Limits im Ziel. Beide Bänder sind Zielwerte, und ihre Toleranz auch: Ein Ergebnis bis zu
  3 Prozentpunkte außerhalb eines Bandes gilt standardmäßig als nahe am Ziel. Bänder und Toleranz sind Einstellungen des
  Events. Ohne `--apply` gibt der Befehl den Entwurf nur aus. Mit
  `--apply` legt er die Posten an und erstellt die Score-Bahn, oder er ersetzt die Posten einer vorhandenen
  Score-Bahn und entfernt die Posten, die nur sie nutzte. Eine Bahn anderer Art wird abgelehnt. Im Editor lässt sich
  die Änderung rückgängig machen.
- `--link "X,Y;X,Y"` macht zwei Positionen zu einer Pflichtverbindung; jede muss die Position eines Kandidaten aus
  `score suggest` sein, mit einem `--limit` von mindestens 60 aufgerufen, dem Pool des Entwurfs. Die Option lässt sich für weitere Verbindungen wiederholen.
- Jeder Läufer landet *im Band*, *nahe am Ziel* oder *verfehlt*. Im Band und nahe am Ziel sind Erfolge: Der Befehl
  endet mit 0, und bei einem Entwurf nahe am Ziel nennt er die Abweichung, etwa „1,7 Prozentpunkte über dem Band
  ... innerhalb der Toleranz von 3 Prozentpunkten“. Verfehlt ein Entwurf ein Band über die Toleranz hinaus, endet der
  Befehl mit 1. Er nennt jedes verfehlte Band mit der Größe der
  Abweichung und einen Hinweis: ein längeres oder kürzeres Limit, mehr geeignete Plätze, freie Codes (die Postenzahl ist
  durch den Coderaum begrenzt: erhöhe den höchsten Wert mit `score settings --value-max`, höchstens 9, oder gib Codes
  auf der Karte frei), ein schnellerer guter Läufer oder dass diese Eingaben nicht gehen.
- `score length` analysiert eine vorhandene Bahn, zum Beispiel nachdem du einen Posten verschoben hast, und meldet
  dieselben Bänder und Abweichungen und sagt, in welchem der drei Zustände die Bahn liegt. Es ändert die Bahn nie.
- Dieselben Antworten liefern die Werkzeuge `score_suggest`, `score_draft` und `score_length`; `--json` gibt sie aus.
  Der Entwurf ist bei gleichem Projekt bei jedem Lauf derselbe.
- `score reject --at X,Y` lehnt einen Standort ab: Du weißt, dass die Stelle nicht passt, etwa ein privater Hof oder eine
  Ecke, die niemand sieht. Die Position kommt in die Projektdatei (Schlüssel `rejected_sites`), und `score suggest`,
  `score draft` und die Kandidatenliste des Editors lassen sie von da an aus. Ein Kandidat innerhalb von 3 m am Boden
  gilt als derselbe Standort. `score unreject --at X,Y` nimmt die Ablehnung zurück und scheitert, wenn der Standort
  nicht abgelehnt ist. Ein Posten, der dort schon steht, bleibt. Der Editor hat in der Kandidatentabelle neben
  "Übernehmen" den Knopf "Ablehnen"; Rückgängig nimmt ihn zurück. Die Werkzeuge heißen `reject_site` und
  `unreject_site` mit `project` und `at`, und `--json` gibt ihre Antwort aus: `at`, `added` oder `removed` und
  `rejected_sites`, die Zahl der abgelehnten Standorte. Die Entscheidung steht in ADR 0089.

## 4. Der Editor

Der Editor zeigt die Veranstaltung im Browser. Du kannst Posten setzen, verschieben und löschen, Bahnen und
Kategorien anlegen, Strecken knicken und abflaggen, Postennummern setzen, Sonderobjekte zeichnen und jeden Schritt
zurücknehmen. Postenbeschreibungen wählst du in den Eigenschaften eines Postens. Unter den Bahnen liegt die echte Karte. Der Editor führt die Prüfung beim Arbeiten aus und zeigt ihre Befunde. Exportieren und Importieren findest du im
Menü „Veranstaltung“, ebenso das Abgleichen mit Purple Pen.

### Die Startseite

Starte das Programm ohne Befehl in einem Terminal (oder per Doppelklick, wo das System dafür ein Terminal öffnet):

```sh
freemapper-courseplan
```

Der Browser öffnet eine Seite mit den zuletzt geöffneten Projekten und einem Ordner-Browser. Er beginnt im Ordner
„Dokumente“ und zeigt Ordner, Karten (`.omap`, `.xmap`) und Projekte (`.courseplan.toml`). Ein Klick auf ein Projekt
öffnet es im Editor. Ein Klick auf eine Karte legt die Projektdatei `<Name>.courseplan.toml` daneben an, wie `init`, und
öffnet den Editor; eine vorhandene Projektdatei wird geöffnet und nie überschrieben. „Beenden“ auf der Seite beendet das
Programm, ebenso Strg+C.

Skripte und Assistenten bekommen stattdessen die Hilfe, weil sich die Seite nur auf einer Konsole öffnet.
`freemapper-courseplan start` öffnet sie von überall; `--no-browser` gibt nur die Adresse aus, `--port N` legt den Port
fest. Die Entscheidungen stehen in ADR 0106.

### Starten

```sh
freemapper-courseplan edit rummelsburg-sprint.courseplan.toml
```

Der Befehl lädt das Projekt, öffnet den Browser und gibt die Adresse in einer einzigen Zeile aus, etwa
`http://127.0.0.1:47123/3f9c…/`. Ist die Projektdatei kaputt, nennt er die Datei und endet mit Exit-Code 1, ohne
etwas auszugeben. Er läuft, bis du Strg+C drückst oder im Menü „Veranstaltung“ den Punkt „Editor schließen“ wählst.
Beide Wege beenden ihn mit Exit-Code 0.

- `--port N` wählt den Port. Ohne die Angabe nimmt das Programm einen freien. Ist der Port belegt, meldet es das und
  endet mit Exit-Code 1.
- `--no-browser` öffnet den Browser nicht. Du öffnest die ausgegebene Adresse selbst. Lässt sich der Browser nicht
  starten, schreibt das Programm einen Hinweis und läuft weiter.
- Die Sprache der Seite folgt der Sprache des Programms (`--lang de`, `FREEMAPPER_LANG` oder die Spracheinstellung
  des Systems). Die Seite hat keinen Sprachschalter; zum Wechseln startest du den Editor neu.

Ein Editor gehört zu einem Projekt. Willst du ein zweites öffnen, startest du einen zweiten Editor.

### Was die Seite zeigt

- Links steht der Baum der Veranstaltung mit den Gruppen Bahnen, Kategorien, Posten und Sonderobjekte. „Alle Posten“
  zeigt jeden Posten mit seinem Code.
- In der Mitte steht die Karte. Wählst du eine Bahn, zeichnet der Editor ihre Kreise, Startdreieck, Ziel, Strecken und
  Postennummern darüber. Nummernfelder mit gestrichelter Linie hat das Programm automatisch platziert; für sie ist
  noch keine Lage im Projekt gespeichert.
- Rechts stehen die Eigenschaften der Auswahl, etwa Name, Länge und Anstieg einer Bahn oder Code, Art, Position und
  Beschreibung eines Postens. Bei einem Posten nennt die Liste auch die Kartenobjekte im Umkreis von 3 mm. Darunter
  stehen die Befunde der Auswahl.
- Die Statusleiste unten nennt die Karte, den Maßstab, die Kartenart und die Mauszeigerposition in Kartenmillimetern.
  Meldungen erscheinen dort ebenfalls.

![Der Editor mit Bahn A auf der Karte Rummelsburger Bucht: links der Baum der Veranstaltung, in der Mitte die Karte mit der Bahn, rechts die Eigenschaften der Bahn, unten die Statusleiste mit den Befundzahlen.](images/editor-overview-de.jpg)

*Der Editor mit Bahn A (vier Posten, 905 m) auf der Sprintkarte Rummelsburger Bucht; Start und Ziel stehen im Park in der Mitte. Deutsche Oberfläche. Karte: Remo Madella, MOO Challenge Berlin 2025, siehe examples/rummelsburger-bucht/ATTRIBUTION.txt.*

### Die Karte

Die Karte zeichnet derselbe Kartenzeichner, den auch freemapper-print benutzt (freemapper-render in
freemapper-core v0.14.1). Der Editor zeigt sie als SVG, deshalb bleiben Linien und Schrift bei jeder Vergrößerung
scharf. Kreise, Strecken und Nummern liegen darüber, an der Stelle der Karte, zu der sie gehören. Statusleiste und
Eigenschaften nennen Positionen in Kartenmillimetern, nicht in Seitenmillimetern.

Die Seite fragt den sichtbaren Teil der Karte samt Rand an, 150 ms nachdem sich die Ansicht nicht mehr bewegt. Solange
du die Ansicht ziehst, geht keine Anfrage hinaus; der neue Ausschnitt erscheint, wenn du loslässt. Ändert sich die
Kartendatei, zeichnet der Editor sie neu.

Drei Grenzen können in der Statusleiste erscheinen:

- **Die Karte ist im Kartenmaßstab größer als ein A3-Blatt.** Der Kartenzeichner kennt nur Seiten in A4 und A3. Der
  Editor zeichnet den mittleren Teil und sagt das. Bahnen und Posten außerhalb bleiben im Overlay sichtbar, aber
  darunter siehst du keine Karte. Um die Grenze zu heben, bräuchte der Kern eine freie Seitengröße.
- **Die Karte ist sehr detailreich.** Ist das Budget des Kartenzeichners für die Seite aufgebraucht, lässt er Objekte
  weg, kürzt einige und verwirft einige Flächenmuster. Der Editor sagt, dass die Kartenfläche unvollständig ist. Die
  Bahnen sind nicht betroffen. Ausgeblendete Symbole bleiben unerwähnt.
- **Die Vergrößerung ist zu hoch.** Bräuchte der Ausschnitt ein Bild von mehr als 100 000 px Kantenlänge, weigert sich
  der Server, ihn zu zeichnen, die Statusleiste sagt es und das Overlay bleibt. Verkleinere die Ansicht oder wähle
  einen kleineren Ausschnitt. Die Seite selbst begrenzt das Bild auf 6 000 px Kantenlänge; die Meldung siehst du
  deshalb nur nach einer von Hand gebauten Anfrage.

Die Schaltfläche „Druckvorschau“ (Taste P) zeigt die gewählte Bahn so, wie freemapper-print sie zeichnet. Der Server
gibt die Bahn an den gemeinsamen Renderer, der die Purpurebenen in das Kartenbild malt; das Overlay des Editors ist
dabei ausgeblendet. Solange die Vorschau an ist, lässt sich nichts bearbeiten (Baum, Eigenschaften, Rückgängig und Tasten sind abgeschaltet), und ein Druck auf die Karte verschiebt
nur den Ausschnitt. Die Schaltfläche geht erst, wenn du eine Bahn gewählt hast. Ein Test vergleicht Kreise, Strecken,
Bandstrecken, Querungsstellen und Nummernfelder des Editors mit denen des Renderers auf 0,01 mm. Die Entscheidungen stehen in ADR 0046, 0056 und 0057.

### Posten

Die Werkzeugleiste hat die Werkzeuge „Auswählen“, „Posten setzen“, „Querungsstelle setzen“ und „Sonderobjekt“. Jede
Änderung wird sofort gespeichert, über dieselben Operationen wie in der Kommandozeile und beim KI-Assistenten; es
gelten also dieselben Prüfungen. Lehnt das Programm eine Änderung ab, etwa eine Position außerhalb der Karte, bleibt
die Datei, wie sie war, und eine Meldung nennt den Grund.

![Im Editor gewählter Posten 33: rechts seine Eigenschaften, auf der Karte ein blauer Ring um seinen Kreis.](images/editor-control-de.jpg)

*Posten 33 ist gewählt. Die Eigenschaften zeigen Kennzahl, Art, Lage und die Bahnen, die ihn verwenden, dann die Postenbeschreibung und die Kartenobjekte im Umkreis von 3 mm. Karte: Remo Madella, MOO Challenge Berlin 2025, siehe examples/rummelsburger-bucht/ATTRIBUTION.txt.*

- **Auswählen.** Mit dem Werkzeug „Auswählen“ klickst du einen Posten in der Karte oder im Baum an. Ein Klick wählt
  den Posten, dessen Mittelpunkt dem Mauszeiger am nächsten liegt, solange der Zeiger höchstens den Kreisradius plus
  die Linienbreite entfernt ist. Rechts zeigen die Eigenschaften ihn an.
- **Setzen.** Wähle „Posten setzen“ und klicke auf die Karte. Der Editor legt an dieser Stelle einen Posten an.
- **Querungsstelle setzen.** „Querungsstelle setzen“ arbeitet genauso, legt aber einen Posten der Art
  „Querungsstelle“ an. Er bekommt den nächsten freien Code, teilt die Nummerierung mit den übrigen Posten und steht im
  Baum mit „(Querungsstelle)“. Auf der Karte erscheint er als zwei Bögen ohne Kreis. Die Eigenschaften zeigen Code, Art
  und Position, aber keine Postenbeschreibung, denn eine Querungsstelle hat keine. Zu einer Bahn fügst du sie im
  Bahnmodus hinzu wie jeden Posten.
- **Verschieben.** Ziehe einen Kreis, oder trage in den Eigenschaften neue Werte in die Felder X (mm) und Y (mm) ein.
  Du kannst Dezimalkomma oder Dezimalpunkt schreiben, `12,5` oder `12.5`. Alles andere markiert das Feld und zeigt
  einen Hinweis. Beim Ziehen bewegt sich nur der Kreis. Strecken und Nummern folgen, wenn du loslässt. Esc bricht das
  Ziehen ab, und der Posten bleibt, wo er war.
- **Schieben.** Bei gewähltem Posten verschieben ihn die Pfeiltasten um 0,1 mm, mit Umschalt um 1 mm. Der Editor
  speichert einmal, wenn du die Taste loslässt; eine gehaltene Taste ergibt also nur einen Schritt zum
  Rückgängigmachen. Ohne Auswahl verschieben die Pfeiltasten die Ansicht.
- **Code ändern.** Ändere das Feld „Kennzahl“ in den Eigenschaften. Die Bahnen und akzeptierten Befunde, die den
  Posten nennen, ziehen mit. Der Editor lehnt einen Code ab, der leer ist, Leerraum darin oder am Anfang oder Ende hat
  oder länger als 64 Zeichen ist. Ein Code mit mehr als 3 Zeichen, mit führender Null oder einer, der auf dem Kopf
  stehend als andere Zahl gelesen wird (6, 9, 68, 100), wird angenommen, und die Statusleiste warnt. Gehört der Code
  schon einem anderen Posten, fragt der Editor „Codes tauschen?“. „Tauschen“ vertauscht die Codes der beiden Posten
  überall, auch in den Bahnen und akzeptierten Befunden; in einer Score-Bahn nimmt jeder Posten den Wert seines neuen
  Codes an. In der Kommandozeile geht dasselbe mit `freemapper-courseplan control code halle.courseplan.toml 31 K7`,
  mit `--swap` für einen Tausch (siehe „Code oder Namen in der Kommandozeile ändern“ weiter unten).
- **Gemeinsamen Posten nur für eine Bahn verschieben.** Ziehst du einen Posten, den mehr als eine Bahn besucht, fragt
  ein Dialog „Den Posten für welche Bahnen verschieben?“. „Alle Bahnen“ verschiebt ihn wie bisher. „Nur in A“ legt
  an der neuen Stelle einen neuen Posten mit dem nächsten freien Code an. Er übernimmt Art, Beschreibung und
  Nummernlage des alten und ersetzt jeden Besuch in Bahn A; die anderen Bahnen behalten den alten Posten. Die
  Strecken von A zum neuen Posten und von ihm weg verlieren Knicke, Abflaggung und Lücken. Eine Score-, Team- oder
  Staffelbahn, die den Posten besucht, lehnt das ab. In der Kommandozeile: `control move halle.courseplan.toml 31 --at
  60,40 --course A`, mit `--new-code` für den Code des neuen Postens.
- **Unbenutzte Posten entfernen.** „Unbenutzte Posten entfernen…“ im Menü „Veranstaltung“ listet die Posten, die keine
  Bahn nutzt, Querungsstellen eingeschlossen. „Entfernen“ löscht sie in einem Schritt für Rückgängig. Start und Ziel
  bleiben, und ein Posten in einer Score-Bahn gilt als benutzt. In der Kommandozeile: `control prune
  halle.courseplan.toml`; mit `--dry-run` listet es nur auf.
- **Posten nummerieren.** „Posten nummerieren…“ im Menü „Veranstaltung“ gibt den Posten die Codes 31, 32 und so weiter
  in der Reihenfolge, in der die Einzelbahnen sie besuchen. Posten ohne Bahn folgen, Querungsstellen behalten ihren
  Code. Der Dialog zeigt jede Änderung (`35 wird 31`), bevor „Nummerieren“ sie ausführt, und ein Feld setzt den ersten
  Code. Codes, die gedreht als andere Zahl gelesen werden (6, 9, 68 ...), werden übersprungen, außer du setzt den Haken
  bei „Auch Codes verwenden, die gedreht als andere Zahl gelesen werden“. Nutzt eine Score-, Team- oder Staffelbahn
  einen Posten, bricht die Nummerierung ab, weil der Code eines Score-Postens sein Wert ist. In der Kommandozeile:
  `control renumber halle.courseplan.toml [--start N] [--keep-invertible] [--dry-run]`.
- **Löschen.** Drücke Entf oder Rücktaste, solange der Fokus auf der Karte oder im Baum liegt, oder nimm „Posten
  löschen“ in den Eigenschaften. In einem Feld oder auf einer Schaltfläche tun die Tasten nichts. Einen Posten, den
  keine Bahn besucht, löscht der Editor sofort; mit Rückgängig holst du ihn zurück. Besuchen Bahnen den Posten, listet
  ein Dialog sie auf und fragt nach. Der Fokus liegt auf „Abbrechen“. „Löschen“ entfernt den Posten und nimmt ihn aus
  diesen Bahnen. Eine versehentliche Rücktaste löscht deshalb einen gewählten, unbenutzten Posten ohne Rückfrage;
  Rückgängig bringt ihn zurück.

### Bahnen und Kategorien

![Der Baum der Veranstaltung und die Eigenschaften von Bahn A: Name, Länge, Start, Ziel, Kategorie, die Posten mit ihren Knöpfen und die Postennummern.](images/editor-course-de.jpg)

*Bahn A ist gewählt. Links der Baum mit Bahnen, Kategorien, Posten und Sonderobjekten, rechts die Eigenschaften der Bahn mit den Posten der Bahn mit „Nach oben“, „Nach unten“ und „Entfernen“, das Kästchen der Kategorie und die Postennummern. Karte: Remo Madella, MOO Challenge Berlin 2025, siehe examples/rummelsburger-bucht/ATTRIBUTION.txt.*

- **Neue Bahn.** Wähle unter „Bahnen“ im Baum „Neue Bahn...“ und tippe einen Namen. Die Bahn bekommt Start und Ziel der
  Veranstaltung. Hat die Veranstaltung nicht genau einen Start und ein Ziel, sagt der Editor das und legt nichts an.
  Einen Namen, den es schon gibt, der leer oder länger als 200 Zeichen ist, lehnt der Dialog ab.
- **Bahn umbenennen.** Ändere das Feld „Name“ in den Eigenschaften der Bahn. Sonderobjekte und akzeptierte Befunde,
  die die Bahn nennen, ziehen mit. In der Kommandozeile gilt `freemapper-courseplan course rename
  halle.courseplan.toml A Lang`.
- **Bahn duplizieren.** „Bahn duplizieren“ in den Eigenschaften fragt nach einem Namen und kopiert die Bahn: Posten,
  Knicke, Abflaggung, Lücken, Höhenmeter, Druckmaßstab, Bahndaten und Nummernlagen. Die Kopie hat keine Kategorien und
  keine akzeptierten Befunde. Sonderobjekte, die zur Bahn gehören, gehören auch zur Kopie. In der Kommandozeile:
  `freemapper-courseplan course duplicate halle.courseplan.toml A A2`. Team- und Staffelbahnen lassen sich nicht
  kopieren.
- **Bahnmodus.** Wähle eine Bahn und dann „Bahnmodus“. Die Posten, die die Bahn nicht besucht, erscheinen grau. Ein
  Klick auf einen Posten hängt ihn vor dem Ziel an. Um einen Posten mitten in die Bahn einzufügen, klickst du zuerst
  die Strecke, an die er gehört, und dann den Posten. Die gewählte Strecke wird dick und blau, und die Statusleiste
  nennt sie. Esc verwirft die gewählte Strecke; ein zweites Esc verlässt den Bahnmodus. Der Bahnmodus hat keine Taste.
- **Posten der Bahn.** Die Eigenschaften einer Bahn listen ihre Posten. Mit „Nach oben“, „Nach unten“ und „Entfernen“
  änderst du die Reihenfolge. Liegt der Fokus auf einer Zeile, verschieben Alt+Pfeil hoch und Alt+Pfeil runter den
  Posten. Jede Änderung ist ein Schritt für Rückgängig und speichert die ganze Liste auf einmal. Läuft durch eine
  Änderung eine Strecke zu einem anderen Posten, verliert sie ihre Knicke und ihre Abflaggung. Die Statusleiste nennt
  diese Strecken.
- **Bahndaten.** Steigung und geplanter Druckmaßstab sind Felder in den Eigenschaften; ein leeres Feld entfernt den
  Wert. Mit den Kontrollkästchen ordnest du die Bahn Kategorien zu.
- **Zusatzangaben.** Der Abschnitt „Bahndaten“ in denselben Eigenschaften enthält Zweittitel, Längenangabe,
  Teilnehmerzahl, „Auswertung ausblenden“ und erste Postennummer (siehe unten). Jede Änderung ist ein Schritt für
  Rückgängig.
- **Kategorien.** „Neue Kategorie...“ legt eine an. Ihre Eigenschaften enthalten die Regelkategorie und die
  erwarteten Starter; ein leeres Feld entfernt den Wert. „Kategorie löschen“ entfernt sie. Solange eine Bahn sie noch
  nutzt, lehnt der Editor das ab und sagt es über der Karte.
- **Veranstaltung.** „Einstellungen“ unter „Veranstaltung“ im Baum zeigen die Disziplin, die du hier nicht ändern
  kannst, das Regelprofil mit seinen Overlays, beides als Liste der Profile, die das Programm kennt, das Datum (`JJJJ-MM-TT`),
  den Veranstalter und das Startfenster in Minuten. Ein leeres Feld entfernt den Wert.

### Bahndaten

Eine Bahn kann fünf Angaben tragen, die auch Purple Pen kennt:

| Angabe | Bedeutung | Erlaubt | `course set` |
|---|---|---|---|
| Zweittitel | zweite Titelzeile der Postenbeschreibung; ein senkrechter Strich beginnt eine neue Zeile, höchstens vier | 1 bis 200 Zeichen | `--secondary-title`, `--no-secondary-title` |
| Längenangabe | die Länge, die du statt der gemessenen ansagst | 1 bis 200000 m | `--length`, `--no-length` |
| Teilnehmerzahl | erwartete Zahl der Läufer auf der Bahn | 0 bis 100000 | `--load`, `--no-load` |
| Auswertung ausblenden | lässt die Bahn in Berichten weg | an oder aus | `--hide-from-reports`, `--show-in-reports` |
| Erste Postennummer | Nummer, ab der die Posten gezählt werden | 1 bis 9999, Standard 1 | `--first-number` |

```sh
freemapper-courseplan course set halle.courseplan.toml Kurz --secondary-title "Damen|Lang" --length 4100 --first-number 5
```

Der Assistent nutzt `set_course_details`. Eine Score-Bahn nimmt Zweittitel, Teilnehmerzahl und „Auswertung
ausblenden“; eine Längenangabe und eine erste Postennummer lehnt sie ab.

- **Länge.** Mit einer Längenangabe zeigt `info` beide Werte, etwa `4,1 km (gemessen 3,8 km)`. Listen, Editor, IOF-XML
  und die Postenbeschreibung im Druck nehmen die Längenangabe. `check` und `score` rechnen weiter mit der gemessenen
  Länge, und die Streckenlängen im IOF-XML bleiben gemessen.
- **Erste Postennummer.** Mit 5 heißen die Posten auf der Karte, im Editor und im IOF-XML 5, 6, 7. Eine
  Querungsstelle hat keine Nummer und verbraucht keine. `--after` und `--control` auf der Kommandozeile zählen
  weiter die Positionen ab 1.
- **Auswertung ausblenden.** Die Bahn wird weiter geprüft, exportiert und gedruckt. Die Berichte lassen sie aus (siehe
  „Berichte über die Bahnen“); `info` und die Listen kennzeichnen eine solche Bahn.
- **Teilnehmerzahl.** Eine Angabe für dich und für Purple Pen. Keine Prüfregel von `check` nutzt sie.

Beim Drucken gibt es eine Einschränkung, siehe „Drucken mit freemapper-print“.

### Strecken und Knicke

Eine Strecke ist die gerade Linie von Posten zu Posten, bis du sie knickst. Klicke sie mit dem Auswahlwerkzeug an, um sie zu wählen.

![Eine gewählte Strecke mit drei Knicken, in Blau mit weißen Punkten gezeichnet, daneben eine gestrichelte abgeflaggte Strecke, und die Eigenschaften der gewählten Strecke.](images/editor-legs-de.jpg)

*Eine Strecke, mit dem Werkzeug „Auswählen“ gewählt. Die Strecke von Posten 32 zu Posten 33 hat drei Knicke (die weißen Punkte); die Eigenschaften zeigen ihre Zahl. Die gestrichelte Strecke von Posten 34 ins Ziel ist abgeflaggt und hat einen Knick. Diese Knicke habe ich nur für das Bild gesetzt: Strecken sind standardmäßig gerade, und die Bahn des Beispiels hat keinen Knick. Karte: Remo Madella, MOO Challenge Berlin 2025, siehe examples/rummelsburger-bucht/ATTRIBUTION.txt.*

- **Knick einfügen.** Ziehe an der Linie der gewählten Strecke. Dort, wo du loslässt, entsteht ein Knick.
- **Knick verschieben oder löschen.** Ziehe einen Knick, um ihn zu verschieben. Ein Klick wählt ihn, Entf löscht ihn.
- **Strecke abflaggen.** „Abflaggung“ in den Eigenschaften der Strecke bietet „Keine“, „Ganze Strecke“, „Anfang (B)“,
  „Ende (E)“ und „Mitte (M)“. „Ganze Strecke“ macht sie zur abgeflaggten Strecke. Die anderen drei flaggen einen Teil
  ab und brauchen einen Knick, den du unter „Abflaggung am Knickpunkt“ wählst: Der Anfang reicht vom Beginn der Strecke
  bis zu diesem Knick, das Ende vom Knick bis zum Ende der Strecke, die Mitte ist der Punkt am Knick. Die Karte zeigt
  eine Teilabflaggung als breites, durchscheinendes, gestricheltes Band mit ihrem Buchstaben, die Mitte als Raute.
  Fügst du einen Knick ein oder löschst einen anderen, bleibt die Abflaggung am selben Punkt; löschst du den
  abgeflaggten Knick, verschwindet sie mit ihm, und die Statusleiste sagt das.

Jede Geste ist ein Schritt für Rückgängig, und die Bahnlänge in den Eigenschaften ändert sich mit. Läuft eine Strecke
nach einer Änderung der Posten zu einem anderen Posten, verliert sie ihre Knicke und ihre Abflaggung.

Auf der Kommandozeile heißt der Befehl dafür `course leg`. Jeder Aufruf nennt alle Knicke der Strecke, und Knicke
zählen ab 1:

```sh
freemapper-courseplan course leg halle.courseplan.toml Kurz --after 1 --bend 60,50 --bend 70,55 --flag beginning --flag-bend 1
freemapper-courseplan course leg halle.courseplan.toml Kurz --after 1 --bend 60,50 --bend 70,55 --no-flag
```

Ohne `--taped`, `--flag` und `--no-flag` wird die Abflaggung der ganzen Strecke aufgehoben. Eine Teilabflaggung
bleibt, wenn ihr Knick noch unter den `--bend`-Punkten ist; sonst entfällt sie, und der Befehl sagt das. Der Assistent
nutzt `set_leg` mit `flag` und `flag_bend`; dort entfernt `taped: false` auch eine Teilabflaggung.

Eine Teilabflaggung bleibt in der `.ppen` und bei `sync` erhalten. `check` zählt sie nicht als Pflichtstrecke, der
Druck und seine Vorschau zeichnen sie nicht, und das IOF-XML enthält sie nicht.

### Kartenwechsel und Kartenausgabe

Ein Kartenwechsel ist die Stelle, an der die Läufer die Karte wechseln. Eine Kartenausgabe ist die Stelle, an der sie
die Karte bekommen. Beide haben eine Position, keine Nummer und keinen Kreis. Die Strecke in einen Kartenwechsel ist
abgeflaggt, wie in Purple Pen. Ein Kartenwechsel kann die Karte wenden (Kartenwende, Beschreibung 15.6) und braucht
keine Kartenausgabe.

Die Kartenausgabe gehört zum Start. Eine Bahn hat höchstens eine, an einer von zwei Stellen:

- **Vor dem Start**, wie in Purple Pen. Die Strecke von der Ausgabe zum Start ist eine Pflichtstrecke und zählt nicht zur
  Bahnlänge. Einzel- und Score-Bahnen können sie haben.
- **Direkt nach dem Start**, zwischen Start und erstem Posten. Beide Strecken zählen wie alle anderen. Nur
  Einzelbahnen können sie haben.

Den Kartenwechsel gibt es in zwei Formen: als eigenen Punkt mit dem Code `XCHG1`, `XCHG2` und so weiter, oder als normalen
Posten, der zugleich Kartenwechsel ist. Im Editor wählen Sie eine Strecke und drücken „Kartenwechsel auf dieser
Strecke“. Die Strecke vom Start hat außerdem „Kartenausgabe vor dem Start“ und „Kartenausgabe nach dem Start“; das Panel
einer Score-Bahn hat die erste. Ein neuer Punkt lässt sich wie ein Posten ziehen. Ein gewählter normaler Posten hat das
Feld „Kartenwechsel hier“ und, wenn es gesetzt ist, „Die Karte wird gewendet“. Ein gewählter Wechselpunkt hat dasselbe
Feld und „Kartenwechsel entfernen“, eine Kartenausgabe „Kartenausgabe entfernen“.

Auf der Kommandozeile zählt `--after N` die Positionen ab 1 wie auf der Karte. `--from-start` meint beim Kartenwechsel
die Strecke vom Start; bei der Kartenausgabe nennen `--before-start` und `--after-start` ihre Stelle:

```sh
freemapper-courseplan course exchange halle.courseplan.toml Kurz --after 1 --at 70,55 --flip
freemapper-courseplan course exchange halle.courseplan.toml Kurz --after 2 --flip
freemapper-courseplan course exchange halle.courseplan.toml Kurz --after 2 --unmark
freemapper-courseplan course exchange halle.courseplan.toml Kurz --after 2 --remove
freemapper-courseplan course issue halle.courseplan.toml Kurz --before-start --at 45,60
freemapper-courseplan course issue halle.courseplan.toml Kurz --before-start --remove
freemapper-courseplan course issue halle.courseplan.toml Mittel --after-start --at 45,60
```

Mit `--at` entsteht ein neuer Punkt. Auf einer Strecke gehen die Knickpunkte auf die Seite des Punkts, auf der sie
liegen, und die Lücken dieser Strecke entfallen, was die Antwort sagt. Eine Kartenausgabe vor dem Start ändert keine
Strecke der Bahn. Ohne `--at` macht `course exchange` den Punkt bei `--after` zum Kartenwechsel (ein normaler Posten)
oder setzt seine Kartenwende (ein Wechselpunkt). `--remove` löscht einen Punkt. Eine ältere Projektdatei kann eine
Kartenausgabe weiter hinten in der Bahn enthalten; sie wird weiter geladen, und `course issue --after N --remove`
entfernt sie. Neu anlegen lässt sich dort keine. Der Assistent nutzt `set_map_exchange` und `set_map_issue`.

IOF XML kennt solche Punkte nicht; der Export lässt beide weg und behält die Länge der Strecken, die zählen. Der
Purple-Pen-Export schreibt einen Kartenwechsel immer. Eine Kartenausgabe vor dem Start schreibt er in jede Datei, auch in
eine neue; eine Kartenausgabe direkt nach dem Start nur in eine Datei, die sie schon hat, und jeder andere Export lässt
sie mit einem Hinweis weg. Eine Kartenausgabe aus einer Purple-Pen-Datei behält ihren Ort in der Strecke (Anfang,
Mitte oder Ende); courseplan hat keinen Befehl, der ihn ändert. Beim Import einer `.ppen` behält eine Bahn, die mit einer
Kartenausgabe beginnt, ihren Start. Knickpunkte und Lücken der Strecke vor dem Start kommen aus Purple Pen; courseplan
behält sie, hat aber keinen Befehl, der sie ändert. Die Entscheidungen stehen in ADR 0129, ADR 0131 und ADR 0137.

### Gabelungen und Schleifen

Eine Gabelung teilt eine Bahn in Zweige, die sich an der Zusammenführung wieder treffen. Eine Schleife hat einen Körper,
den die Läufer beliebig oft laufen, bevor sie weitergehen. Purple Pen speichert beides als Graph, und courseplan
behält diesen Graphen als Gabelbahn (ADR 0138, 0139). `list courses` zeigt die Varianten einer solchen Bahn, die
verschiedenen Bahnen, die ihre Gabelungen ergeben, und `list courses --json` zeigt jede Gabelung und Schleife mit ihrer
Nummer und den Posten ihrer Zweige (`forks`).

Aus einer Einzelbahn wird mit ihrer ersten Gabelung oder Schleife eine Gabelbahn. Knickpunkte, Lücken, Nummernplätze
und Markierungen ihrer Posten bleiben dabei nicht erhalten, weil eine Gabelbahn sie nicht speichert; der Befehl sagt
das.

Im Editor zeichnet eine Gabelbahn jede Kante ihres Graphen als gerade Linie zwischen den Kreisen, dem Start und dem
Ziel. Es gibt keine Strecken zum Auswählen, keine Knickpunkte, Lücken oder Postennummern, keinen Bahnmodus und keine
Druckvorschau für sie. Die Eigenschaften der Bahn zeigen ein Fenster Gabelungen und Schleifen mit einem Eintrag je
Gabelung oder Schleife und den Posten jedes Zweigs. Jeder Zweig hat ein Feld mit seinen Codes, durch Kommas getrennt,
und eine Schaltfläche Ändern; jeder Eintrag hat eine Schaltfläche Entfernen. Das Formular darunter legt eine Gabelung
oder Schleife an: Stelle wählen (direkt hinter dem Start oder hinter einem Posten, ab 1 entlang der ersten Zweige
gezählt), Codes eintippen und Gabelung hinzufügen oder Schleife hinzufügen drücken. Bei einer Gabelung trennt ein
Semikolon die Zweige, zum Beispiel `32,33; 34`. Dasselbe Formular steht unter der Postenliste einer Einzelbahn. Jede
Schaltfläche führt dieselbe Operation aus wie die Kommandozeile und ist ein Rückgängig-Schritt; lehnt die Operation ab,
zeigt die Seite ihren Satz und ändert nichts (ADR 0140).

```sh
freemapper-courseplan course fork add halle.courseplan.toml Kurz --after 1 --branch 32 --branch 33,34
freemapper-courseplan course fork set halle.courseplan.toml Kurz --split 1 --branch 2 --controls 35
freemapper-courseplan course fork remove halle.courseplan.toml Kurz --split 1
freemapper-courseplan course loop add halle.courseplan.toml Kurz --after 2 --body 36,37
```

`--after N` zählt die Posten ab 1 wie auf der Karte, Querungsstellen eingeschlossen; `--from-start` legt die
Gabelung direkt hinter den Start. Die Zweige einer Gabelung treffen sich am folgenden Posten wieder. Eine Schleife
läuft ihren Körper vor diesem Posten. `--branch` steht einmal je Zweig, mindestens zweimal, und ein Posten darf in
mehreren Zweigen stehen. `fork set` ersetzt die Posten eines Zweigs (auch die Körper einer Schleife zählen ab 1), und
`fork remove` entfernt eine Gabelung oder Schleife: Eine Gabelung behält ihren ersten Zweig auf der Bahn, eine Schleife
ihren Ausgang. Ist die letzte weg, ist die Bahn wieder eine Einzelbahn. Der Assistent nutzt `add_fork`, `add_loop`,
`set_branch` und `remove_split`.

freemapper-core geht jeden Graphen so durch, wie es Purple Pens Leser tut, bevor die Änderung bleibt. Eine Form, die
kein Purple-Pen-Beispiel bestätigt, wird mit ihrem Grund abgelehnt, etwa eine Schleife vor dem Ziel oder eine Schleife
im Körper einer Schleife, und ebenso ein Zweig mit einer eigenen Gabelung, wenn du ihn ersetzen willst. Dann ändert sich
nichts.

`export` schreibt den Graphen in eine neue Datei und in die verknüpfte Datei; auf die verknüpfte Datei bleiben Strecken,
Kreislücken und Postendaten der Posten, die bleiben, erhalten, und ein Export ohne Änderung gibt die Datei zurück.
`sync` gleicht den Graphen als einen Wert ab: Hat nur eine Seite ihn geändert, gilt diese Seite, haben ihn beide
geändert, entscheidest du. `check` und die Berichte lassen Gabelbahnen aus, ebenso `print` und der IOF-XML-Export, die
sie in einem Hinweis nennen. Eine so geschriebene Datei wurde noch nicht in Purple Pen geöffnet.

### Lücken in Kreisen und Strecken

Eine Lücke lässt einen Teil eines Kreises oder einer Strecke ungezeichnet. Die Überlagerung und die Druckvorschau
zeichnen den Schnitt.

- **Kreis.** Wähle einen Posten in einer Bahn. An den Enden seiner Lücken sitzen Griffe. „Lücke hinzufügen“ in den
  Eigenschaften legt eine Lücke von 40 Grad auf der Seite des nächsten Postens an. Ziehe einen Griff, um ein Ende zu
  verschieben; Esc bricht das Ziehen ab. Ein Klick wählt einen Griff, Entf löscht diese Lücke. Das Kästchen „Gleicher
  Maßstab“ ist zuerst gesetzt und gibt die Änderung jeder anderen Bahn im selben Druckmaßstab, die den Posten besucht,
  wie Purple Pen die Kreislücken teilt. Das Kästchen ist eine Einstellung des Editors und steht nicht im Projekt. Das
  Ziel hat Lücken auf dieselbe Weise.
- **Strecke.** Wähle eine Strecke. „Lücke hinzufügen“ legt eine Lücke von 4 mm um ihre Mitte an, und die Griffe auf der
  Linie ändern sie auf dieselbe Weise.

Jedes Loslassen ist ein Schritt für Rückgängig. Ein Posten, den eine Bahn zweimal besucht, zeigt und bearbeitet die
Lücken seines ersten Besuchs; die Kommandozeile und der Assistent sprechen jeden Besuch an. Eine Lücke auf einer
Strecke ist eine Entfernung. Verschiebst du einen Posten, kann sie über die kürzere Strecke hinausreichen. Der Schnitt
wird dann gekürzt, und der gespeicherte Wert bleibt, bis du ihn änderst. Lücken, die Purple Pen beim Zeichnen selbst
berechnet, wo eine Strecke eine andere kreuzt oder sich Kreise berühren, speichert das Programm nicht, und der Editor
zeichnet sie nicht. `check` und die automatische Nummernplatzierung behandeln Kreise und Strecken als ganz.

### Nummern

Das Nummernfeld eines Postens steht neben seinem Kreis. Eine gestrichelte Linie heißt: Das Programm hat es
automatisch gesetzt, und das Projekt speichert noch keine Lage dafür.

![Bahnmodus mit Bahn A: die Postennummern neben ihren Kreisen, das Feld 2 mit gestricheltem Rand.](images/editor-numbers-de.jpg)

*Bahnmodus. Die Nummern stehen neben ihren Kreisen. Das Feld 2 hat einen gestrichelten Rand, weil das Programm es gesetzt hat und das Projekt speichert keine Lage dafür. Die Felder 1, 3 und 4 haben eine gesetzte Lage. Karte: Remo Madella, MOO Challenge Berlin 2025, siehe examples/rummelsburger-bucht/ATTRIBUTION.txt.*

- **Ziehen.** Ziehe im Bahnmodus ein Nummernfeld an eine andere Stelle. Beim Loslassen rechnet der Editor den Ort in
  Richtung und Abstand vom Kreis um und speichert beides für diese Bahn.
- **Für alle Bahnen.** Ist „für alle Bahnen“ angekreuzt, gilt die Lage am Posten für jede Bahn, die ihn nutzt. Hat die
  Bahn für die Nummer schon eine eigene Lage, geht sie der Lage am Posten vor. Das Feld springt dann zurück, und die
  Statusleiste sagt es.
- **Nummern platzieren.** „Nummern platzieren“ setzt die Nummern der Bahn automatisch und lässt gesetzte Nummern
  stehen. Mit „auch gesetzte Nummern ersetzen“ wird alles neu berechnet, nur die am Posten für alle Bahnen gesetzten
  bleiben.

Ein Ziehen ist ein Schritt für Rückgängig. Liegt der Abstand der Nummer außerhalb des Regelbereichs, steht am Nummernfeld ein
Warnzeichen (siehe „Befunde“).

### Postenbeschreibungen

Wähle einen Posten. Seine Eigenschaften führen die Spalten C bis H auf, jede zugeklappt und mit dem aktuellen Symbol.
Klappe eine Spalte auf, dann siehst du ihre Symbole als Raster aus Zeichen, jedes mit Nummer und Text in der Sprache
des Programms. Die Kartenobjekte im Umkreis von 3 mm stehen unter Spalte D.

![Die Eigenschaften eines Postens mit aufgeklappter Spalte D als Raster aus Symbolen, gewählt ist 5.20 Denkmal.](images/editor-description-de.jpg)

*Posten 32 mit offener Spalte D. Jedes Symbol zeigt Nummer und Namen; gewählt ist 5.20 Denkmal. Spalte C bleibt zugeklappt und zeigt ihren aktuellen Wert. Karte: Remo Madella, MOO Challenge Berlin 2025, siehe examples/rummelsburger-bucht/ATTRIBUTION.txt.*

- **Wählen.** Klicke ein Symbol an oder gehe mit den Pfeiltasten hin (Pos1 und Ende springen zum ersten und letzten)
  und drücke Enter. Tippst du eine Nummer wie `1.3`, springt die Auswahl dorthin. Das Symbol in Gebrauch ist
  markiert, und der Fokus bleibt auf der Wahl.
- **Was eine Spalte anbietet.** Spalte C hat die Symbole 0.1 bis 0.5 dafür, welches von mehreren gleichen Objekten
  gemeint ist, mit den Himmelsrichtungen 0.1N bis 0.2NW; die Anweisungszeilen bietet sie nicht an. Spalte D hat 1.1 bis 6.2, Spalte E die Symbole der Spalte D und 8.1 bis 8.11, Spalte F 10.1,
  10.2 und 11.1 (die Zahlensymbole 9.1 bis 9.4 bietet sie nicht an, weil die Projektdatei keinen Wert dafür hält), Spalte G die Symbole 12.x und Spalte H 13.1 bis 13.3.
- **Richtungen.** Ein Symbol mit Richtung gibt es nur mit einer: wähle `12.1N`, `12.1NE` und so weiter, ein
  einfaches `12.1` gibt es nicht.
- **Ein Symbol, das die Spalte nicht anbietet.** Hält die Kontrolle eines (ein altes oder von Hand geschriebenes), steht
  es oben als „aktueller Wert“ und bleibt, bis du etwas anderes wählst.
- **Kein Symbol.** Der Eintrag „Kein Symbol“ leert die Spalte.
- **Rückgängig.** Jede Wahl und jede geleerte Spalte ist ein Schritt für Rückgängig.

Die Liste kommt aus freemapper-core. Jedes Symbol, das du wählen kannst, lässt sich also auch in eine `.ppen`-Datei
schreiben (ADR 0051).

**Text der Spalte F.** Unter Spalte F haben die Eigenschaften ein Textfeld, zum Beispiel für eine Höhe oder ein Maß.
Der Text wird gekürzt um Leerraum am Rand und hat höchstens 200 Zeichen, ohne Zeilenumbruch und Tabulator; ein leeres
Feld entfernt ihn. Eine Querungsstelle hat keinen.

```sh
freemapper-courseplan control describe projekt.courseplan.toml 31 --f-text "2 m"
freemapper-courseplan control describe projekt.courseplan.toml 31 --clear-f-text
```

Das Assistenten-Werkzeug `describe_control` nimmt dafür `f_text`; ein leerer Text löscht ihn.

**Start und Ziel.** Wähle einen Start oder ein Ziel: Seine Eigenschaften zeigen dieselbe Beschreibungsfläche. Ein Start
nimmt alle sechs Spalten wie ein Posten. Ein Ziel nimmt nur Spalte C, mit den Symbolen 16.3, 16.1 und 16.2 (IOF-2024-Ids; Purple Pen schreibt sie als 14.3, 14.1 und 14.2).

```sh
freemapper-courseplan special describe projekt.courseplan.toml S1 --d 1.1 --f-text "Zaun"
freemapper-courseplan special describe projekt.courseplan.toml F1 --c 16.3
freemapper-courseplan special describe projekt.courseplan.toml S1 --clear
```

Das Werkzeug für Assistenten ist `describe_special`. Ein Start oder Ziel mit Beschreibung steht in `list specials`.

### Das Score-Fenster

Eine Score-Bahn hat keine Reihenfolge. Der Editor zeichnet deshalb ihre Posten, Start und Ziel und jede
Pflichtverbindung als gestrichelte Linie zwischen ihren beiden Posten. Wähle die Bahn im Baum, dann öffnet sich in den
Eigenschaften das Score-Fenster.

![Die Karte Gleisdreieck mit Kandidaten als gestrichelten blauen Kreisen mit ihren Werten und rechts das Score-Fenster.](images/editor-score-candidates-de.jpg)

*Eine neue Score-Bahn „Score 32“ mit 32 Minuten Limit, nach „Posten vorschlagen“. Jeder Kandidat ist ein gestrichelter Kreis mit seinem Wert. Start und Ziel liegen oben rechts. Rechts stehen die Knöpfe und die Einstellungen, bis zu den drei Grenzen (tiefste Sackgasse, Start bis Ziel, Abstand vom Kartenrand) und den Zielspannen gescrollt. Karte: Remo Madella, MOO Challenge Berlin 2025, siehe examples/gleisdreieck/ATTRIBUTION.txt.*

![Ein Entwurf einer Score-Bahn auf der Karte Gleisdreieck mit den Entwurfsposten und rechts dem Längenbericht beider Läuferprofile.](images/editor-score-draft-de.jpg)

*Das Ergebnis von „Bahn entwerfen“. Die Entwurfsposten zeigen ihre Kennzahlen. Rechts steht der Längenbericht: Der gute Läufer erreicht 92,3 Prozent aller Punkte, der sehr gute läuft nach 97,8 Prozent des Limits ins Ziel. Der Bericht sagt deshalb, dass beide Läufer in ihren Spannen liegen. Erst wenn du „Entwurf übernehmen“ wählst, wird etwas geschrieben. Karte: Remo Madella, MOO Challenge Berlin 2025, siehe examples/gleisdreieck/ATTRIBUTION.txt.*

![Die fertige Score-Bahn auf der Karte Gleisdreieck mit ihren Posten als Kreisen, dem Längenbericht und den Befunden rechts.](images/editor-score-applied-de.jpg)

*Nach „Entwurf übernehmen“ und „Länge prüfen“. Die Bahn hat 26 Posten mit zusammen 65 Punkten. Die Befunde unten sind Hinweise: Bei jedem Posten ist Spalte D der Beschreibung leer. Karte: Remo Madella, MOO Challenge Berlin 2025, siehe examples/gleisdreieck/ATTRIBUTION.txt.*

- **Felder.** Zeitlimit, Strafpunkte je Minute (das Feld „Standardstrafe“ kehrt zum Standard zurück) und die
  gemeinsamen Einstellungen: höchster Wert, die Tempi, der Anteil schwerer Posten, der Startwert, die vier Abstände (Wert 1 ab,
  Posten auseinander, Reichweite vom Start, hohe Werte auseinander) und die drei Grenzen aus ADR 0085 bis 0087 (tiefste
  Sackgasse, Start bis Ziel, Abstand vom Kartenrand). Die beiden
  Spannen und die Toleranz sind Felder (beide Enden jeder Spanne); die Standardwerte stehen als Platzhalter darin, und der Längenbericht sagt „im Band“, „nahe am Ziel“ oder „verfehlt“. „Neue Score-Bahn...“ im Baum legt eine Bahn mit 45 Minuten Limit an; die
  Veranstaltung braucht dafür einen Start und ein Ziel.
- **Posten vorschlagen.** Zeigt geordnete Kandidaten als gestrichelte Kreise mit ihrem Wert und als Tabelle.
  „Übernehmen“ fügt einen der Bahn hinzu, als zwei Schritte für Rückgängig. Ein Kandidat ohne freien Code lässt sich
  nicht übernehmen.
- **Bahn entwerfen.** Rechnet einen Entwurf für das Zeitlimit und zeigt Posten, Verbindungen und den Längenbericht
  mit beiden Läuferprofilen. Nichts ändert sich, bis du „Entwurf übernehmen“ wählst. Das schreibt genau den Entwurf auf
  dem Bildschirm, ohne neue Suche, und ersetzt die Posten und die Verbindungen dieser Bahn, als ein Schritt für
  Rückgängig. Ändert sich das Zeitlimit oder eine Einstellung, ist der Entwurf verworfen. „Länge prüfen“ meldet die Bahn, wie sie ist.
- **Während es läuft.** Ein Vorschlag oder Entwurf braucht Sekunden. Die Schaltflächen bleiben gesperrt, das Fenster
  sagt, dass es arbeitet, und der Editor bemerkt Änderungen an der Datei weiter. Kandidaten und Entwürfe werden nicht
  gespeichert. Ändert ein anderes Programm das Projekt in der Zwischenzeit, sind sie verworfen und das Fenster sagt es.
- **Verbindungen und abgelehnte Standorte.** Zwei Listen mit den Posten der Bahn und „Verbindung hinzufügen“ legen eine Pflichtverbindung an; das Programm lehnt denselben Posten zweimal, eine dritte Verbindung an einem Posten und einen Ring ab, und das Banner nennt den Grund. Unter den Verbindungen listet „Abgelehnte Standorte“ jeden mit `reject_site` abgelehnten Standort; „Zurücknehmen“ neben einem Standort macht das rückgängig, wie `score unreject`.
- Bahnmodus und Druckvorschau gibt es nur für Einzelbahnen.

### Texte im Beschreibungsblatt

Ein Posten, ein Start und ein Ziel können drei Texte im Blatt tragen. Der eigene Text steht in der Reihe anstelle der
Symbole, für einen Hinweis, den kein Symbol sagt. Die Zeile darüber und die Zeile darunter werden als eigene Zeilen
über und unter der Reihe gedruckt. Jeder Text hat 1 bis 200 Zeichen; `|` und ein Zeilenumbruch bleiben, wie getippt.
Ein Besuch eines Postens in einer Bahn kann die beiden Zeilen nur für diese Bahn haben (derselbe Posten in einer
anderen Bahn behält seine Zeilen), aber keinen eigenen Text.

Im Editor wählst du einen Posten, einen Start oder ein Ziel und füllst in den Eigenschaften "Texte im
Beschreibungsblatt" aus, bei einem Posten, der in einer Bahn gewählt ist, auch "Zeilen dieses Besuchs in der Bahn".
"Übernehmen" setzt alle Felder auf einmal, und ein leeres Feld löscht seinen Text. Jedes Übernehmen ist ein Schritt für
Rückgängig.

```sh
freemapper-courseplan control text projekt.courseplan.toml 31 --text "Tor|Pfosten" --line-before "Zaun beachten"
freemapper-courseplan special text-lines projekt.courseplan.toml S1 --line-after "Weiter zur Halle"
freemapper-courseplan course text projekt.courseplan.toml A --after 2 --line-before "Vorsicht"
freemapper-courseplan control text projekt.courseplan.toml 31 --clear
```

`course text` zählt den Besuch ab 1 wie auf der Karte, Kreuzungspunkte eingeschlossen. Die Assistenten-Werkzeuge heißen
`set_control_text`, `set_special_text_lines` und `set_visit_text`; `list_controls`, `list_specials` und `list_courses`
zeigen die Texte.

**Standard, Sprache und Symboltexte.** Die Veranstaltung hält den Beschreibungsstandard (2004 oder 2018) und die Sprache
der Beschreibungen. Sie bestimmen, wie eine neue Purple-Pen-Datei geschrieben wird. Eine vorhandene Datei behält ihre
eigenen, solange du sie nicht setzt. Wählst du 2004, werden die Symbole auf die 2004-Nummern abgebildet, und der Export
nennt jedes, das 2004 nicht kennt. Außerdem kannst du einem Symbol in einer Sprache einen eigenen Text geben, mit
Mehrzahl, Geschlecht und Fall, wo die Sprache sie braucht, und festlegen, ob der Schlüssel des Blatts es aufführt. Die
Symbolnummer muss eine sein, die Purple Pen kennt.

```sh
freemapper-courseplan event descriptions projekt.courseplan.toml --standard 2018 --language de
freemapper-courseplan event symbol-text projekt.courseplan.toml 6.2 --lang de --text "Gartenflamingo" --key
freemapper-courseplan event symbol-text projekt.courseplan.toml 6.2 --remove --lang de
```

Der Editor hat dieselben Felder bei den Einstellungen der Veranstaltung, im Block "Beschreibungen". Die
Assistenten-Werkzeuge heißen `set_description_settings` und `set_symbol_text`; `event_info` zeigt sie. Diese Texte
gehen bei `export`, `import` und `sync` zu Purple Pen und von dort zurück; das IOF-XML trägt sie nicht. Die
Druckvorschau des Editors zeichnet sie nicht.

### Lochzangen und Kontrollkarte

Jeder normale Posten kann eine Lochzange tragen, das Muster seiner Zange in einem quadratischen Raster mit 1 bis 32
Punkten je Seite. Die Veranstaltung kann eine Kontrollkarte tragen, das Layout der Karte, auf der Läufer die Abdrücke
sammeln: Zeilen und Spalten (1 bis 16) und die Richtung, in der die Felder nummeriert sind. Ein Wert, den du nie setzt,
bleibt leer, und Purple Pen nimmt seinen Standard.

Im Editor wählst du einen Posten und nutzt in den Eigenschaften "Lochzange": Punkte je Zeile wählen, Punkte anklicken,
"Übernehmen" drücken. "Lochzange entfernen" löscht sie. Die Kontrollkarte steht bei den Einstellungen der
Veranstaltung. Jede Änderung ist ein Schritt für Rückgängig.

```sh
freemapper-courseplan control punch projekt.courseplan.toml 31 --rows 0100010,0000000,0000000,0010100,0000000,0000000,0001000
freemapper-courseplan control punch projekt.courseplan.toml 31 --clear
freemapper-courseplan event punch-card projekt.courseplan.toml --rows 3 --columns 8 --left-to-right true
freemapper-courseplan event punch-card projekt.courseplan.toml --none
```

Die Zeilen sind durch Kommas getrennt, jede besteht aus `0` und `1`, und es gibt so viele Zeilen wie Punkte je Zeile. Ein
Raster, das nicht quadratisch ist oder andere Zeichen enthält, wird abgelehnt. `event punch-card` ändert nur die Werte, die
du angibst. Eine Karte, die eine Purple-Pen-Datei schon hat, bleibt in ihr, wenn du die Karte aus dem Projekt entfernst. Die Assistenten-Werkzeuge heißen `set_punch_pattern` und `set_punch_card`; `list_controls` zeigt die Lochzange
als `punch` und `event_info` die Karte als `punch_card`.

Lochzangen und Karte gehen bei `export`, `import` und `sync` zu Purple Pen und von dort zurück, jede Lochzange und die
Karte für sich, sodass eine hier geänderte Lochzange und eine andere in Purple Pen geänderte keinen Konflikt ergeben. Ein
Projekt, das vor dieser Version mit einer Datei verknüpft wurde, übernimmt die Lochzangen und die Karte der Datei beim
ersten `export` auf diese Datei oder bei `sync` und meldet es; Purple Pen schreibt in jede Datei eine Karte mit 3 Zeilen
und 8 Spalten, und `sync` behandelt diese Karte und keine Karte als gleich. `check` gibt einen Hinweis für jeden Posten
auf einer Bahn ohne Lochzange, aber nur, wenn ein anderer Posten eine hat. `print` zeichnet weder Lochzangen noch die
Kontrollkarte: freemapper-print tut es nicht und `print` warnt auch nicht davor. Die Druckvorschau des Editors zeichnet
sie ebenfalls nicht. Das IOF-XML trägt sie nicht.

### Erscheinungsbild

Das Erscheinungsbild legt fest, wie Purple Pen die Bahnen und das Beschreibungsblatt zeichnet: die Größe der Postenkreise
und die Breite der Linien (beide im Verhältnis zum Standard, 0,1 bis 10), den Mittelpunkt, die Umrandung der Nummern und
die Lücke, die Purple Pen selbst in Strecken schneidet (0 bis 20 mm), Größe, Stärke und Schrift der Nummern (Roboto oder
Arial), die Skalierung der Symbolgrößen (`none`, `relative_to_map` oder `relative_to_15000`), wie das Purpur auf die Karte
trifft (`off`, `blend` oder `layer` unter einer Kartenebene 0 bis 1000), das Purpur als vier Zahlen von 0 bis 1, die Farbe des
Beschreibungsblatts und die OCAD-Überdruckfarben. Ein Wert, den du nie setzt, bleibt leer, und Purple Pen nimmt seinen
Standard. Ein Wert außerhalb des Bereichs wird abgelehnt, und nichts ändert sich.

Im Editor steht der Block "Erscheinungsbild" bei den Einstellungen der Veranstaltung. "Purpur von Purple Pen nehmen"
entfernt das Purpur, "Erscheinungsbild entfernen" löscht alle Werte. Ein Feld auf "Nicht gesetzt" nimmt beim Anwenden einen Wert auf "nicht gesetzt" zurück; ein Purpur mit einem bis drei der vier Werte wird mit einer Meldung im Formular abgelehnt. Jede Änderung ist ein Schritt für Rückgängig.

```sh
freemapper-courseplan event appearance projekt.courseplan.toml --circle-size 1.5 --number-font Arial --number-bold true
freemapper-courseplan event appearance projekt.courseplan.toml --blend layer --layer 3 --purple 0.1,0.9,0.2,0
freemapper-courseplan event appearance projekt.courseplan.toml --scale-sizes relative_to_map --leg-gap 4
freemapper-courseplan event appearance projekt.courseplan.toml --default-purple
freemapper-courseplan event appearance projekt.courseplan.toml --unset number_bold --unset blend
freemapper-courseplan event appearance projekt.courseplan.toml --reset
```

`event appearance` ändert nur die Werte, die du angibst; `--unset NAME` (Werkzeugparameter `unset`) nimmt einzelne Werte auf "nicht gesetzt" zurück. Das Assistenten-Werkzeug heißt `set_appearance`; `event_info`
zeigt den Block als `appearance`. Die Skalierung bestimmt, unter welchem Maßstab Purple Pen die Kreislücken ablegt, deshalb
schreibt `export` die Kreislücken und die Nummernabstände in der Skalierung des Projekts.

Die Werte gehen bei `export`, `import` und `sync` zu Purple Pen und von dort zurück, jeder Wert für sich. Ein Projekt, das
vor dieser Version mit einer Datei verknüpft wurde, übernimmt die Werte der Datei beim ersten `export` auf diese Datei oder
bei `sync` und meldet es. Purple Pen schreibt in jede Datei ein paar Werte (Schrift Roboto, eine Streckenlücke von 3,5 mm,
keine Skalierung, kein Mischen, ein schwarzes Blatt, keine OCAD-Überdruckfarben), und `sync` behandelt jeden von ihnen und
einen fehlenden Wert als gleich. Ein Wert, den du aus dem Projekt entfernst, bleibt in der Purple-Pen-Datei, weil
courseplan dort keine Werte löscht; setze einen anderen Wert, um ihn zu ändern. Purple Pen wendet die Werte an. Die
Druckvorschau des Editors und freemapper-print zeichnen sie nicht, und `print` gibt dafür keine Warnung. Das IOF-XML
enthält sie nicht.

### Sonderobjekte

![Das Werkzeug Sonderobjekt mit der Art Sperrgebiet, ein gezeichnetes Gebiet auf der Karte und rechts seine Eigenschaften.](images/editor-special-object-de.jpg)

*Das Werkzeug „Sonderobjekt“ mit der Art „Sperrgebiet“ und seiner Kennung in der Werkzeugleiste. Das fertige Gebiet (vier Punkte) ist gewählt. Die Eigenschaften zeigen Kennung, Art, Lage und Punkte, die Felder zum Drehen und Strecken, die Bahnen, zu denen es gehört, und die Knöpfe für die Ebenenfolge. Karte: Remo Madella, MOO Challenge Berlin 2025, siehe examples/rummelsburger-bucht/ATTRIBUTION.txt.*

- **Zeichnen.** Wähle „Sonderobjekt“, dann eine Art (Start, Ziel, Erste-Hilfe-Posten, Wasserstelle, markierte
  Strecke, verbotene Route, Sperrgebiet, Gefahrenfläche, Begrenzung, Linie, Weißfläche, Text, Passermarke, optionale Querung, vorübergehende Baustelle, Bild, Rechteck, Ellipse, Beschreibungsfläche) und prüfe die Kennung in der Werkzeugleiste. Sie wird als
  `<Art>-<n>` vorgeschlagen und lässt sich ändern. Start, Ziel, Erste-Hilfe-Posten und Wasserstelle setzt ein Klick.
  Eine Linie oder Fläche zeichnest du durch Klicken ihrer Punkte und schließt sie mit Enter oder einem Doppelklick ab.
  Esc bricht ab, Entf nimmt den letzten Punkt zurück, und eine gestrichelte Vorschau mit Punkten zeigt die Zeichnung.
  Eine Fläche und eine Weißfläche brauchen drei Punkte, eine markierte Strecke, eine Begrenzung und eine Linie zwei.
  Eine verbotene Route darf einen einzigen Punkt haben; sie wird als Kreuz gezeichnet. Ein Text braucht einen Klick;
  Inhalt (1 bis 200 Zeichen) und Schrifthöhe (1 bis 50 mm, voreingestellt 3) stehen in Feldern im Eigenschaftenfeld und
  lassen sich dort später ändern. Der Klick setzt die obere linke Ecke des Textkastens. Eine Passermarke und eine
  optionale Querung brauchen einen Klick. Eine vorübergehende Baustelle zeichnest du wie eine Fläche (drei Punkte). Ein
  Bild, eine Beschreibungsfläche, ein Rechteck und eine Ellipse brauchen zwei gegenüberliegende Ecken; bei einem Bild
  wählst du zuerst die Datei in der Werkzeugleiste („Bilddatei“: PNG, JPEG, GIF oder BMP, höchstens 6 MiB). Eine Ellipse
  liegt im Rechteck zwischen den beiden Ecken. Rechteck und Ellipse haben keine Füllung. Jedes Objekt ist ein Schritt für
  Rückgängig.
- **Zeichen in der Karte.** M markierte Strecke, Kreuz verbotene Route, OB Sperrgebiet, ! Gefahrenfläche, Plus Erste
  Hilfe, W Wasser, B Begrenzung, L Linie, WO Weißfläche, T Text, RM Passermarke, OC optionale Querung, TC vorübergehende
  Baustelle, IMG Bild, RE Rechteck, EL Ellipse, DS Beschreibungsfläche. Ein Bild zeigt sein Bild im Rahmen, eine Baustelle ist schraffiert, und
  eine Beschreibungsfläche ist ein gestrichelter Rahmen mit einem D. Ein Rechteck und eine Ellipse zeigen nur ihre
  Umrandung. Nur sie nimmt Klicks an, das Innere bleibt frei für alles, was darunter liegt.
- **Aussehen von Text, Linie, Rechteck und Ellipse.** Die Eigenschaften eines Textes haben den Block „Aussehen des Textes“ mit Schrift,
  Fett, Kursiv, Breite und Höhe der Box („Keine Box“ entfernt sie) und Farbe (Schwarz, Violett, Unteres Violett;
  „Unverändert“ behält die jetzige). Der Block „Aussehen der Linie“ hat Art (einfach, doppelt, gestrichelt), Farbe,
  Breite, Abstand und Strich. Der Abstand gilt für doppelte und gestrichelte Linien, der Strich für gestrichelte. Ein
  Rechteck und eine Ellipse haben denselben Block unter dem Namen „Aussehen der Umrandung“; beim Rechteck kommt der
  Eckenradius dazu (0 bis 50 mm, 0 ist eckig). Jede
  Änderung ist ein Schritt für Rückgängig. Ein Objekt ohne eigenes Aussehen wird mit Purple Pens Standard gezeichnet und
  geschrieben (ein Text in Arial, eine Linie einfach, violett, 0,35 mm). Eine optionale Querung hat Felder für
  Ausrichtung und Streckung, eine Beschreibungsfläche eines für die Spalten.
- **Bahnen zuordnen.** Hake in den Eigenschaften eines gewählten Objekts die Bahnen an, zu denen es gehört. Ohne Haken
  gehört es zu allen Bahnen. Start und Ziel haben keine Bahnliste.
- **Löschen.** „Sonderobjekt löschen“ oder die Entf-Taste entfernt das Objekt, Rückgängig holt es zurück.
- **Verschieben.** Ziehe ein gewähltes Sonderobjekt, auch einen Start oder ein Ziel. Das Ziehen beginnt nach 3 Pixeln;
  Esc bricht es ab, und ein Klick ohne Bewegung ändert nichts. Das Loslassen ist ein Schritt für Rückgängig. Liegt das
  Ergebnis nicht ganz auf der Karte, bleibt das Objekt, wo es war.
- **Drehen und Strecken.** Die Eigenschaften eines gewählten Objekts haben „Drehen um“ (Grad im Uhrzeigersinn auf dem
  Papier) und „Strecken“ (Faktor in x und y, mit einem Schloss für gleiche Faktoren). Beides wirkt um die Mitte des
  umgebenden Rechtecks; einen Drehpunkt kann der Editor nicht setzen. Für Objekte aus einem Punkt (Start, Ziel,
  Erste-Hilfe-Posten, Wasserstelle, Text, Passermarke, verbotene Route mit einem Punkt) sind die Schaltflächen gesperrt.
  Ein Text dreht nur seine Ecke, die Schrift bleibt waagerecht; beim Strecken wächst die Schrifthöhe mit der Wurzel aus
  dem Produkt der Faktoren. Wenn dabei 1 bis 50 mm verlassen würden, wird abgelehnt. Ein Bild, eine
  Beschreibungsfläche, ein Rechteck und eine Ellipse drehen nicht. Beim Strecken eines Rechtecks oder einer Ellipse
  wandern die beiden Ecken, die Linienbreite und der Eckenradius bleiben. Eine Passermarke streckt nicht, und eine Beschreibungsfläche auf einer Zeile
  streckt nur mit dem senkrechten Faktor 1. Eine optionale Querung dreht, indem der Winkel zu ihrer Ausrichtung
  kommt; beim Strecken wird ihre Streckung mit dem Faktor in x multipliziert. Der Editor sagt, wenn eine Art eine
  Änderung ablehnt.

Dasselbe auf der Kommandozeile (alle nehmen `--json`; Positionen und Längen in Kartenmillimetern, y nach unten):

```sh
freemapper-courseplan special add projekt.courseplan.toml --kind boundary --id B1 --point 20,30 --point 80,35
freemapper-courseplan special add projekt.courseplan.toml --kind white-out --id W1 --point 10,10 --point 30,10 --point 20,25
freemapper-courseplan special add projekt.courseplan.toml --kind text --id T1 --at 40,50 --text "Hecke" --size-mm 4
freemapper-courseplan special text projekt.courseplan.toml T1 --text "Zaun"
freemapper-courseplan special text-style projekt.courseplan.toml T1 --font Arial --bold true --color black
freemapper-courseplan special line-style projekt.courseplan.toml L1 --kind dashed --width-mm 0.6 --gap-mm 1 --dash-mm 2
freemapper-courseplan special add projekt.courseplan.toml --kind registration-mark --at 15,15
freemapper-courseplan special add projekt.courseplan.toml --kind optional-crossing --at 50,20 --orientation 30
freemapper-courseplan special add projekt.courseplan.toml --kind temporary-construction --point 10,10 --point 30,10 --point 20,25
freemapper-courseplan special add projekt.courseplan.toml --kind image --from 10,10 --to 40,30 --file plan.png
freemapper-courseplan special add projekt.courseplan.toml --kind descriptions --from 100,10 --to 130,60 --columns 8
freemapper-courseplan special add projekt.courseplan.toml --kind rectangle --id R1 --from 20,20 --to 60,45 --corner-radius 2
freemapper-courseplan special add projekt.courseplan.toml --kind ellipse --id E1 --from 70,20 --to 110,45
freemapper-courseplan special line-style projekt.courseplan.toml R1 --kind dashed --width-mm 0.6 --corner-radius 3
freemapper-courseplan special move projekt.courseplan.toml B1 --by 2,-1.5
freemapper-courseplan special order projekt.courseplan.toml B1 --front
freemapper-courseplan special rotate projekt.courseplan.toml B1 --degrees 15
freemapper-courseplan special stretch projekt.courseplan.toml B1 --factor-x 1.2 --factor-y 1
```

`rotate` und `stretch` drehen und strecken um die Mitte des umgebenden Rechtecks oder um `--pivot X,Y`; ein Objekt aus
einem Punkt verlangt einen Drehpunkt. Beide Faktoren 1 gelten als Fehler, weil nichts geschähe. Die Werkzeuge für
Assistenten sind `move_special`, `rotate_special`, `stretch_special`, `set_special_text`, `set_text_style` und
`set_line_appearance`; `add_special` kennt zusätzlich `boundary`, `line`, `white_out`, `text`, `registration_mark`,
`optional_crossing`, `temporary_construction`, `image`, `rectangle`, `ellipse` und `descriptions`. Ohne Kennung nimmt das
Programm die nächste freie der Art (`REGMARK1`, `OPTCROSS1`, `TEMPCON1`, `IMAGE1`, `RECT1`, `ELLIPSE1`,
`DESCRIPTIONS1`). `set_line_appearance` und `special line-style` gelten für Linie, Rechteck und Ellipse; den Eckenradius
eines Rechtecks setzen `corner_radius_mm` und `--corner-radius`. `--color` ist `black`, `purple`,
`lower_purple` oder `cmyk:C,M,Y,K` mit vier Zahlen von 0 bis 1. Eine Boxbreite braucht eine Boxhöhe. Ein Abstand gehört
nur zu doppelten und gestrichelten Linien, ein Strich nur zu gestrichelten, und das Programm nennt die Art, wenn du das
verwechselst.

Sonderobjekte überlagern sich, und die Reihenfolge in der Liste bestimmt, welches oben liegt, wie in einer Purple-Pen-Datei.
`special order ID --front` legt ein Objekt über alle anderen, `--back` unter alle anderen und `--to N` auf Position N, von
hinten gezählt (1 ist die unterste); das Werkzeug für Assistenten heißt `order_special`. Ein Start oder Ziel hat keine
eigene Ebene und wird abgelehnt. `list specials` zeigt die Objekte von hinten nach vorn. Der Export in die `.ppen` schreibt
die Reihenfolge, und `sync` gleicht eine Umordnung von beiden Seiten ab; ordnen beide Seiten verschieden um, heißt der
Konflikt `special/order`. Ob Purple Pen 4.0 in Dateireihenfolge zeichnet, ist nicht geprüft.

Im Editor wählt ein Klick ein Sonderobjekt, und Umschalt plus Klick nimmt ein weiteres dazu oder wieder heraus. Zieht man
eines der gewählten Objekte, wandern alle mit, Entf löscht alle, und Esc lässt nur das zuletzt gewählte stehen. Jeder dieser
Schritte lässt sich mit einem Klick zurücknehmen. Ein einzelnes Objekt hat in den Eigenschaften die Knöpfe „Nach vorn“ und
„Nach hinten“; bei mehreren gewählten sind sie aus. Posten wählt man einzeln.

Ein Bild kommt nur aus einer Datei. Die Kommandozeile (`--file`) und das Assistentenwerkzeug (`file`, ein absoluter Pfad
oder einer mit `~`) lesen sie, prüfen, dass es ein PNG, JPEG, GIF oder BMP von höchstens 6 MiB ist, und legen sie in
der Projektdatei ab. Listen und Antworten nennen Größe und Format, nie die Daten. Eine vorübergehende Baustelle sperrt in
der Score-Suche nichts und hat keine eigene Prüfung.

Eine Weißfläche zeigt der Editor weiß gefüllt. Die Druckvorschau macht die Karte darunter ebenfalls weiß. Der Druck
über freemapper-print bleibt, wie er war, weil freemapper-print Weißflächen selbst abdeckt.

Verschieben oder Strecken eines Textes bewegt seine Ecke und beim Strecken auch seine Box. Ein Text, den du anlegst oder
änderst, kommt mit dem nächsten Export in die `.ppen`. Eine Position darf höchstens 100000 mm vom Ursprung entfernt
liegen, und ein Objekt hat höchstens 200000 Punkte.

### Befunde

Eine halbe Sekunde nach jeder Änderung führt der Editor dieselbe Prüfung aus wie `check` und zeigt das Ergebnis.

![Die Befunde von Bahn A in den Eigenschaften: eine Warnung und zwei Hinweise zu Winkeln, danach Hinweise des Event Audits, jeweils mit dem Knopf Akzeptieren, und Markierungen an den Strecken der Karte.](images/editor-findings-course-de.jpg)

*Die Befunde von Bahn A: eine Warnung und zwei Hinweise zu Winkeln. Die Bahn knickt am Posten 34 (36 Grad, eine Warnung) und am Posten 32 (46 Grad) zu scharf ab und läuft am Posten 31 (173 Grad) fast geradeaus weiter. Danach folgen Hinweise des Event Audits, hier die leere Spalte D jeder Beschreibung. Für dieses Bild habe ich die Posten 32 und 33 der Beispielbahn verschoben, die Beispielbahn selbst hat keinen Befund zu Winkeln. Jeder Befund hat „Akzeptieren...“, und an jeder betroffenen Strecke sitzt eine Markierung. Karte: Remo Madella, MOO Challenge Berlin 2025, siehe examples/rummelsburger-bucht/ATTRIBUTION.txt.*

![Die Befundschublade über der rechten Seite des Editors mit den offenen Befunden und den Regeln, die nicht geprüft wurden.](images/editor-findings-de.jpg)

*Die Befundschublade, geöffnet mit einem Klick auf die Zahlen in der Statusleiste. Sie listet die offenen Befunde der ganzen Veranstaltung und unter „Nicht geprüft“ die Regeln, die nicht liefen, jeweils mit dem Grund. Karte: Remo Madella, MOO Challenge Berlin 2025, siehe examples/rummelsburger-bucht/ATTRIBUTION.txt.*

- Die Statusleiste zählt Fehler, Warnungen und Hinweise der ganzen Veranstaltung. Jede Zahl hat ein Piktogramm (ein
  Quadrat mit Kreuz, Ausrufezeichen oder „i“) und eine Farbe. Ein Klick auf die Zahlen öffnet die Schublade: alle offenen Befunde, die akzeptierten
  mit ihren Begründungen und unter „Nicht geprüft“ die Regeln, die nicht liefen, mit dem Grund.
- Das Feld rechts listet die Befunde des gewählten Postens, der Strecke oder der Bahn. Ein Klick auf einen Befund wählt
  seine Stelle und zeigt sie in der Karte.
- In der Karte markiert ein Ring jeden Posten mit einem Befund und eine dicke gestrichelte Linie jede Strecke. Ein
  Warnzeichen am Nummernfeld heißt: Der Abstand liegt außerhalb des Regelbereichs. Die Zeichen unterscheiden sich auch
  in der Form nach Schwere.
- „Akzeptieren…“ fragt nach einer Begründung von höchstens 200 Zeichen und speichert die Ausnahme in der
  Projektdatei. Der Befund steht dann unter „Hier akzeptiert“ mit seiner Begründung, und „Akzeptanz zurücknehmen“
  holt ihn zurück. Beides ist ein Schritt für Rückgängig.

### Exportieren und Importieren

Vier Einträge des Menüs „Veranstaltung“ gehören hierher. Der Browser nennt nie eine Datei; der Editor schreibt nur die
verknüpfte Purple-Pen-Datei des Projekts.

![Das geöffnete Menü Veranstaltung mit den Einträgen für IOF-XML, Purple Pen, Aufräumen und Verschieben der Veranstaltung und Editor schließen.](images/editor-event-menu-de.jpg)

*Das Menü „Veranstaltung“. Seine Einträge exportieren IOF-XML, exportieren nach Purple Pen, importieren eine Purple-Pen-Datei, gleichen mit Purple Pen ab, entfernen unbenutzte Posten, nummerieren die Posten, verschieben die Veranstaltung und schließen den Editor.*

![Der Dialog Nach Purple Pen exportieren mit der verknüpften Datei und den Knöpfen In die verknüpfte Datei schreiben, Neue Datei herunterladen und Abbrechen.](images/editor-export-dialog-de.jpg)

*Der Dialog „Nach Purple Pen exportieren“. Er nennt die verknüpfte Datei `rummelsburg-sprint.ppen` und bietet „In die verknüpfte Datei schreiben“ oder „Neue Datei herunterladen“. Karte: Remo Madella, MOO Challenge Berlin 2025, siehe examples/rummelsburger-bucht/ATTRIBUTION.txt.*

- **IOF-XML exportieren (Download).** Der Browser speichert das IOF-XML der Einzel- und Score-Bahnen, benannt nach der
  Projektdatei. Ein Fenster nennt ausgelassene Bahnen (Team- und Staffelbahnen) und sagt es, wenn die Karte
  keine Georeferenz hat.
- **Nach Purple Pen exportieren…** „In die verknüpfte Datei schreiben“ aktualisiert die Datei, die `sources.ppen`
  nennt, nach den Regeln von `export --ppen`: Sie ändert nur, was das Projekt geändert hat, und speichert neue
  Purple-Pen-IDs im Projekt. Ohne Verknüpfung ist die Schaltfläche aus. Der Befehl `export --ppen DATEI` legt eine
  Datei an und verknüpft sie. „Neue Datei herunterladen“ speichert eine neue `.ppen`; im Projekt wird nichts
  gespeichert. Ein Fenster listet die Hinweise.
- **Purple-Pen-Datei importieren…** Du wählst eine `.ppen` auf deinem Rechner. Ein Projekt, das schon Posten, Bahnen
  oder Sonderobjekte hat, wird abgelehnt, solange du „Ersetzen“ nicht ankreuzt; das ersetzt alle drei. Der Import
  ändert die Verknüpfung `sources.ppen` nicht: Der Editor erfährt nie, wo die Datei liegt. Ein Fenster listet die
  Hinweise. Dateien über 50 MiB werden abgelehnt (ADR 0053).
- **Mit Purple Pen abgleichen…** Nimmt die Datei aus `sources.ppen`, wie `sync`. Schließe die Veranstaltung vorher
  in Purple Pen; ein Hinweis sagt das und lässt sich für die Sitzung abschalten. Das Fenster listet Änderungen und
  Konflikte. Jeder Konflikt hat „Courseplan behalten“ und „Purple Pen übernehmen“; „Alle Courseplan“ und „Alle
  Purple Pen“ gleichen sofort ab und nehmen überall diese Seite. „Abgleichen“ ist möglich, wenn kein Konflikt offen
  ist (ADR 0054).

Das Schreiben in die verknüpfte Datei und der Import leeren den Rückgängig-Verlauf, ebenso ein Abgleich, der Dateien
geschrieben hat, weil sie mehr als einen Schritt ändern. Ein Abgleich, der nichts schrieb, lässt ihn bestehen.

### Rückgängig und Wiederholen

Die Schaltflächen „Rückgängig“ und „Wiederholen“ und die Tasten Strg/Cmd+Z und Strg/Cmd+Umschalt+Z (oder Strg+Y) gehen
die Schritte dieser Editor-Sitzung durch. Ein Setzen, ein Loslassen nach dem Ziehen, eine Feldänderung, ein Löschen
und eine Reihe von Pfeiltasten-Schritten sind je ein Schritt. Die Statusleiste meldet „Rückgängig gemacht“ oder
„Wiederholt“.

- Der Editor behält die letzten 100 Schritte, solange deren Dateikopien zusammen unter 64 MiB bleiben; die ältesten
  gehen zuerst. Schließt du den Editor, sind sie weg.
- Rückgängig und Wiederholen beziehen sich auf den Stand, den du siehst. Zeigt ein zweiter Browser-Tab einen älteren
  Stand als die Datei, lehnen sie ab, und der Tab lädt den aktuellen Stand; sie nehmen nie zurück, was der andere Tab
  getan hat, ohne dass du es gesehen hast.
- Rückgängig stellt die Datei so wieder her, wie sie vor dem Schritt war, samt Kommentaren und Aufbau. Das nimmt auch
  alles andere zurück, was der Schritt in der Datei geändert hat, etwa das Entfernen eines Postens aus einer Bahn.
- Hat ein anderes Programm die Datei nach deinem letzten Schritt geändert, lehnen Rückgängig und Wiederholen ab. Die
  Statusleiste meldet dann, dass die Projektdatei außerhalb des Editors geändert wurde und beides nicht mehr möglich
  ist; es wurde nichts geändert. Der Verlauf ist danach leer. Der Editor merkt das erst bei deinem nächsten Rückgängig
  oder Wiederholen, nicht im Moment der Änderung von außen.

### Tastenkürzel

Mit `?` oder der Schaltfläche „Tastenkürzel“ siehst du diese Liste in der Seite. Eine Taste, die du in ein Feld
tippst, gilt nie als Kürzel.

| Tasten | Wirkung |
| --- | --- |
| Strg/Cmd+Z | Rückgängig |
| Strg/Cmd+Umschalt+Z, Strg+Y | Wiederholen |
| Entf, Rücktaste | Gewählten Posten, Knick oder gewähltes Sonderobjekt löschen; beim Zeichnen den letzten Punkt |
| Esc | Ziehen oder Zeichnen abbrechen, gewählte Strecke verwerfen, Bahnmodus verlassen oder zum Auswahlwerkzeug zurückgehen |
| Alt+Pfeil hoch, Alt+Pfeil runter | Fokussierten Posten einer Bahn verschieben |
| Enter | Gerade gezeichnete Linie oder Fläche abschließen |
| V | Auswahlwerkzeug |
| C | Werkzeug „Posten setzen“ |
| S | Werkzeug „Sonderobjekt“ |
| P | Druckvorschau ein- oder ausschalten |
| Umschalt+P | Die Bahnen über freemapper-print als PDF drucken |
| Pfeiltasten | Gewählten Posten um 0,1 mm verschieben (ohne Auswahl: Ansicht verschieben) |
| Umschalt+Pfeiltasten | Gewählten Posten um 1 mm verschieben |
| `+`, `-` | Vergrößern, verkleinern (Strg oder Cmd mit diesen Tasten zoomt weiter den Browser) |
| `0` | Karte in das Fenster einpassen |
| `?` | Liste anzeigen |

### Maus und Baum

- Im Baum wählst du mit den Pfeiltasten, Pos1 und Ende einen Eintrag und bestätigst mit Eingabe.
- Mit der Maus verschiebst du die Ansicht, indem du auf leerer Fläche ziehst, und zoomst mit dem Mausrad.
- Mit der Tabulatortaste springst du vom Baum zur Karte, zu den Eigenschaften und zum Menü.

### Code oder Namen in der Kommandozeile ändern

```sh
freemapper-courseplan control code halle.courseplan.toml 31 K7
freemapper-courseplan control code halle.courseplan.toml 31 32 --swap
freemapper-courseplan course rename halle.courseplan.toml A Lang
```

`control code` gibt Posten 31 den Code K7. Mit `--swap` und einem Code, den Posten 32 hat, tauschen die beiden Posten
ihre Codes. Ohne `--swap` lehnt das Programm ab, und die Meldung nennt die Option: `Posten 32 gibt es schon; mit swap
tauschen die beiden Posten ihre Codes`. `course rename` benennt Bahn A in Lang um. Bahnen, Sonderobjekte und
akzeptierte Befunde, die den Posten oder die Bahn nennen, ziehen mit. Einen Code oder Namen, den es schon gibt, der
leer ist, Leerzeichen am Rand hat oder zu lang ist, lehnt das Programm mit einer Meldung ab, und die Datei bleibt,
wie sie war. Ein Code mit Leerraum darin wird ebenfalls abgelehnt. Ein Code mit mehr als 3 Zeichen, mit führender Null
oder einer, der gedreht als andere Zahl gelesen wird, wird angenommen, und das Programm gibt eine Warnung aus. Der
KI-Assistent hat dafür die Werkzeuge `set_control_code` (mit `swap`) und `rename_course`, außerdem `move_control`
(mit `course`), `remove_unused_controls`, `renumber_controls` und `duplicate_course` für die Werkzeuge oben.

### Änderungen von außerhalb des Editors

Ändert ein anderes Programm die Projektdatei, zum Beispiel `freemapper-courseplan control move` im Terminal oder der
KI-Assistent, lädt die Seite sie nach etwa zwei Sekunden neu und meldet das in der Statusleiste. Ein Tab im
Hintergrund fragt nicht nach, bis du ihn wieder öffnest. Ändert sich die Karte, lädt die Seite sie neu. Ändert sich
die verknüpfte `.ppen`, steht in der Statusleiste ein Hinweis.

Machst du in der Seite eine Änderung, während die Datei veraltet ist, etwa zwischen zwei Abfragen, lehnt der Editor sie
ab. Er lädt den aktuellen Stand, zeigt unten in der Karte die Meldung „Die Projektdatei wurde außerhalb des Editors
geändert. Der Editor hat den aktuellen Stand geladen; es wurde nichts geändert.“ und schreibt denselben Text in die
Statusleiste. Sieh nach, was das andere Programm getan hat, und mache deine Änderung noch einmal, wenn du sie weiter
willst. „Schließen“ blendet die Meldung aus.

Lässt sich die Projektdatei nicht laden, etwa weil jemand sie halb bearbeitet hat, lehnt der Editor jede Änderung mit
dem Ladefehler ab, bis die Datei wieder lesbar ist.

### Befehle, die die Datei verändert vorfinden

Der Editor ist nicht das einzige Programm, das die Projektdatei speichert. Jeder Befehl, der sie ändert, prüft
unmittelbar vor dem Speichern, ob die Datei noch die ist, die er gelesen hat. Ist sie es nicht, etwa weil der Editor
eine Verschiebung gespeichert hat, während der Befehl lief, schreibt der Befehl nichts, gibt

```
rummelsburg-sprint.courseplan.toml hat sich auf der Platte geändert, nachdem es gelesen wurde. Es wurde nichts geschrieben. Lies das Projekt neu und wiederhole die Änderung
```

aus und endet mit Exit-Code 1. Führe den Befehl noch einmal aus; er liest dann den neuen Stand. Die Prüfung zählt jede
Änderung an der Datei, auch ein Speichern im Texteditor, das am Ereignis nichts geändert hat. Der KI-Assistent bekommt
dieselbe Ablehnung in eigenen Worten (Kapitel 3). `sync` schreibt die `.ppen` vor der Projektdatei. Ändert sich die
Projektdatei dazwischen, meldet `sync` einen teilweisen Schreibvorgang, und ein zweiter Lauf macht ihn fertig
(Kapitel 9).

### Datenschutz und Sicherheit

- Der Server hört nur auf `127.0.0.1`. Andere Rechner im Netz erreichen ihn nicht.
- Die Adresse enthält ein zufälliges Zugriffszeichen (32 Hexziffern). Wer die vollständige Adresse kennt, kann auf
  deinem Rechner die Veranstaltung ansehen. Gib die Adresse deshalb nicht weiter.
- Das Zugriffszeichen steht auch in der Prozessliste, solange das Programm es dem Browser übergibt. Auf einem Rechner,
  den sich mehrere Leute teilen, kann ein anderer Benutzer es dort lesen. Starte den Editor dort mit `--no-browser`
  und öffne die Adresse selbst, oder arbeite an einem eigenen Rechner.
- Die Seite lädt nichts aus dem Netz. Der Server liest nur die Projektdatei, die Karte und die verknüpfte `.ppen`.
  Dateinamen nimmt er vom Browser nicht an.
- Schreibende Anfragen prüft der Server zusätzlich auf Herkunft und Inhaltstyp, damit eine fremde Webseite im selben
  Browser nichts auslösen kann. Der Editor ändert nur die Projektdatei, und nur über die Operationen der MCP-Werkzeuge.
Die Adresse einer Operation nennt keine Datei.

Die Entscheidungen dazu stehen in ADR 0042, 0045 und 0046.

## 8. Prüfen: Hinweise lesen, Ausnahmen begründen

`check` legt jede Einzel- und Score-Bahn neben die Regeln, nach denen die Veranstaltung gelten soll, und sagt dir, was
auffällt. Es ändert nichts an der Projektdatei. Du entscheidest, ob du die Bahn änderst oder den Befund als gewollte
Ausnahme begründest.

```sh
freemapper-courseplan check halle.courseplan.toml
freemapper-courseplan check halle.courseplan.toml --all
```

Winkel prüft `check` in beide Richtungen. Spitze Winkel meldet es unter 90° als Hinweis und unter 45° als Warnung.
Läuft die Bahn an einem Posten fast geradeaus, also mit einem Winkel über 170° zwischen den Strecken, gibt es
einen Hinweis (`wkb2026.leg.straight_angle_hint`). Der Posten ändert die Laufrichtung dann kaum, und hinter dem
Kreis ist kein Platz für die Nummer.

Mannschafts- und Staffelbahnen prüft das Programm noch nicht. Für jede meldet es einmal, dass sie nicht
geprüft wurde. Für Score-Bahnen gibt es eigene Regeln (siehe Score-Bahnen unten).

### Eine Zeile lesen

```text
Bahn A:
  Hinweis Bahn A, Strecke 36–37: Die Strecken am Posten 37 bilden einen Winkel von 85°, gefordert sind mindestens 90° (wkb2026.leg.acute_angle_hint, BL12 5. Bahnkonzeption)
```

Von links nach rechts steht da:

- die Schwere, hier „Hinweis“,
- der Ort, hier die Strecke von Posten 36 zu Posten 37 auf Bahn A. Eine Strecke heißt nach ihren Enden, etwa
  „Strecke Start–31“ oder „Strecke 37–Ziel“; Start und Ziel als Ort heißen „Start S1“ und „Ziel F1“,
- der Text mit gemessenem Wert und Grenze,
- in Klammern die Kennung der Prüfregel und die Quelle, aus der die Grenze stammt.

Die Kennung brauchst du, um eine Ausnahme zu begründen. Die Quelle sagt dir, wo du die Regel selbst nachlesen
kannst. Innerhalb einer Bahn stehen zuerst die Befunde der ganzen Bahn, dann die der Strecken in Laufrichtung. Am
Ende der Ausgabe steht einmal eine Zusammenfassung, im Beispiel „0 Fehler, 0 Warnungen, 1 Hinweis; 0 akzeptiert,
6 übersprungen“.

### Schwere und Exit-Code

Das Regelprofil legt für jede Prüfregel fest, wie schwer ein Verstoß wiegt. `check` selbst unterscheidet die
drei Stufen nur beim Exit-Code:

- Fehler: Das Profil führt die Regel als verbindlich. Ein offener Fehler setzt den Exit-Code 1.
- Warnung: Das Profil erwartet, dass du die Bahn änderst oder die Abweichung begründest.
- Hinweis: Etwas fällt auf, das du ansehen solltest, etwa ein Winkel knapp unter dem Richtwert.

Der Exit-Code sagt einem Skript, wie es ausging: 0, wenn kein Befund der Schwere Fehler offen ist, 1 bei
mindestens einem Fehler oder wenn die Prüfung abgelehnt wurde (Projektdatei oder Karte nicht lesbar), und 2 bei
falschem Aufruf, etwa einer unbekannten Option. Warnungen und Hinweise ändern den Exit-Code nicht, und
akzeptierte Befunde zählen nicht.

Einige Grenzen stehen so nicht in den Regeln, das Programm schlägt sie vor, zum Beispiel dass die halbierten
Postenabstände auch auf Schulhofkarten gelten. Als Quelle steht dann „Vorschlag von freemapper-courseplan“, und
`check --all` zeigt unter dem Befund die Anmerkung der Prüfregel, die den Vorschlag begründet. Die Regel,
dass die beste Laufroute nicht durch ein Sperrgebiet führen darf, prüft das Programm nicht: Sie braucht die
Routenanalyse. Sie steht in `check --all` unter den nicht geprüften Regeln. Eine gerade Strecke über ein Sperrgebiet
bekommt keinen Befund, denn die Strecke ist die Luftlinie und nicht die Laufroute.

Die Lage der Posten prüft `check` dagegen. Ein Posten in einem Sperrgebiet ist ein Fehler. Die Regel heißt
`wkb2026.control.in_forbidden`, auf Sprint- und Schulhofkarten `wkb2026.control.in_forbidden_sprint`. Als Sperrgebiet
gilt ein Sonderobjekt der Art Sperrgebiet, das zur Bahn des Postens gehört oder keine Bahn nennt, und auf der Karte
jede Fläche mit dem Symbol 520 oder 709, auf Sprint- und Schulhofkarten auch 714. Ein Posten genau auf dem Rand steht
im Gebiet. Start, Ziel, Querungsstellen und Posten, die auf keiner Bahn liegen, prüft die Regel nicht. Willst du die
Lage trotzdem, akzeptierst du den Befund mit einer Begründung.

Start, Ziel, Posten und Querungsstellen müssen außerdem auf der kartierten Fläche liegen. Viele Karten sind keine
Rechtecke: Die Rummelsburger Bucht ist ein schräger Streifen, und der Rest des Blatts ist weiß, obwohl er im Rechteck
um alle Kartenobjekte liegt (woran die Warnung `wkb2026.map.edge` misst). Eine Stelle im weißen Teil ist ein Fehler,
Regel `wkb2026.map.inside`. Eine Stelle gilt als kartiert, wenn ein Kartenobjekt höchstens 50 m entfernt liegt (auf einer Waldkarte höchstens 10 mm auf dem Blatt, siehe Waldkarten unten). Der
Blattrahmen und Layoutsymbole wie das Nordlinienmuster (601) zählen nicht als Objekte. Die Meldung nennt die Stelle in
Kartenmillimetern und das nächste Objekt. Ein Platz zwischen Gebäuden ohne Objekt darin bleibt innen, solange er nicht
viel breiter als 80 m ist; bei einer Karte mit großen leeren Flächen akzeptierst du den Befund mit einer Begründung oder
bittest um einen größeren Wert in der Regel (ADR 0084).

Start, Ziel, Posten und Querungsstellen müssen außerdem mindestens 50 m vom Rand der kartierten Fläche entfernt bleiben,
damit der Läufer immer auf kartiertem Gebiet laufen kann (Fehler, Regel `wkb2026.map.margin`, ADR 0087). Der Rand ist
dort, wo kein Kartenobjekt mehr innerhalb von 50 m liegt, dieselbe Grenze wie oben (auf einer Waldkarte die Grenze für Wald). Der Abstand wird auf einem Raster
der kartierten Fläche gemessen und stimmt auf etwa 2 m. Eine Stelle außerhalb der kartierten Fläche bekommt nur den
Fehler von oben. Die Einstellung heißt `map_margin_m` (0 bis 200, 0 schaltet die Regel ab) und ändert sich mit
`score settings --map-margin`.

Zwei Empfehlungen des Nutzers, keine Regeln der WKB, gelten für Sprint- und Schulhofkarten. Ein Posten tief in einer
Sackgasse nimmt dem Läufer die Routenwahl, er läuft nur eine lange Strecke hinein und wieder heraus. `check` warnt, wenn
ein Posten mehr als 60 m tief in einer Sackgasse liegt (Regel `wkb2026.control.dead_end`, ADR 0085). Die Tiefe ist die
Gehstrecke vom Posten bis dorthin, wo das Wegenetz wieder eine Wahl bietet; ein großer offener Platz oder Innenhof ist
keine Sackgasse. Die Grenze ist die Einstellung `dead_end_max_m` (20 bis 300, `score settings --dead-end-max`). Start und
Ziel eines Sprints liegen meist nah beieinander: `check` gibt einen Hinweis, wenn sie in der Luftlinie mehr als 400 m
auseinander liegen (Regel `wkb2026.course.start_finish_distance`, ADR 0086, Einstellung `start_finish_max_m`, 50 bis
2000, `score settings --start-finish-max`). Eine Bahn von Hand darf von allen dreien abweichen; `score suggest` und
`score draft` halten sie ein. `score draft` lehnt einen Start und ein Ziel ab, die weiter auseinander oder näher am Rand
liegen, als die Einstellungen erlauben, und nennt die Einstellung, die du ändern kannst.

### Waldkarten

Das Programm legt Bahnen auch auf Waldkarten nach ISOM 2017-2 im Maßstab 1:5000 bis 1:15000, mit denselben Befehlen wie
auf einer Sprintkarte. `init` liest den Namen des Symbolsatzes der Karte. Eine Waldkarte in `ISOM 2017-2` wird
angenommen. Eine Waldkarte in `ISOM2000`, in der ersten Ausgabe `ISOM2017` oder in einem anderen Satz lehnt `init` ab und
nennt in der Meldung den gefundenen Satz, denn die Regeldaten benutzen Symbolnummern aus ISOM 2017-2, die in ISOM 2000
etwas anderes bedeuten (ADR 0092). Wandle eine solche Karte zuerst in OpenOrienteering Mapper um. Sprint- und
Schulhofkarten arbeiten wie bisher. Die Kartenart nimmt das Programm aus `freemapper.toml`, wenn dort eine steht,
sonst aus Symbolsatz und Maßstab; eine ISOM-Karte im Maßstab 1:4000 zählt als Sprintkarte.

Auf einer Waldkarte gelten die Waldfassungen der Regeln: mindestens 30 m zwischen Posten, ähnliche Objekte innerhalb von
60 m (die Gruppen bestehen aus Symbolen von ISOM 2017-2, siehe die Recherchedatei
`docs/research/2026-11-14-isom-2017-2-symbols.md`) und ein Posten in einer Fläche mit dem Symbol 520 oder 709 als Fehler.
Ein Symbol, das die Kartendatei ausblendet, zählt nicht als Karteninhalt; das Symbol 709 ist im ISOM-2017-2-Satz von
Mapper ausgeblendet. Die Grenze für die kartierte Fläche ist ein Abstand auf dem Blatt, 10 mm: 50 m bei 1:5000, 100 m bei
1:10000 und 150 m bei 1:15000. `map.inside` und `map.margin` benutzen sie; die Einstellung `map_margin_m` behält ihre
50 m.

Nicht alles wird geprüft. Die Sackgassenregel und der Abstand zwischen Start und Ziel sind Empfehlungen für Sprints;
`check --all` führt sie als „nicht für Waldkarten“ auf. Die Lkm-Regeln des Overlays `nor-bb-2021` brauchen die
Höhenmeter der Bahn, die das Programm ohne Höhenmodell nicht ausrechnen kann; trage sie mit `course set --climb` ein,
sonst bleibt die Regel übersprungen. Die Regel zur Laufroute durch Sperrgebiete wartet weiter auf die Routenanalyse.

`score suggest`, `score draft` und `score length` lehnen eine Waldkarte ab, ebenso die passenden MCP-Werkzeuge und der
Score-Bereich des Editors, wo die drei Schaltflächen stehen bleiben, aber gesperrt sind. Die Routensuche arbeitet auf
einem Raster der Kartensymbole und kennt weder Höhe noch Geschwindigkeit durch Bewuchs, ihre Zeiten würden in die Irre
führen. Eine Score-Bahn mit Posten und Verbindungen kannst du weiter von Hand anlegen. `check` prüft dann Codes, Werte
und Verbindungen und führt die Längenbänder als nicht geprüft auf.

### Übersprungene Prüfregeln

`check` zählt die übersprungenen Prüfregeln in der Zusammenfassung, `check --all` nennt jede mit dem Grund.
Häufige Gründe:

- Beim Training wendet das Programm die Längen- und Schwierigkeitsregeln des Wettkampfs nicht an.
- Die Prüfregel gilt nur für eine andere Disziplin, Kartenart oder einen anderen Druckmaßstab.
- Die Regel braucht die Laufroute. `wkb2026.leg.through_forbidden` und `wkb2026.leg.through_forbidden_sprint` (die
  beste Route darf nicht durch ein Sperrgebiet führen) warten auf die Routenanalyse und stehen deshalb immer hier.
- Ein Aufsatz hat die Prüfregel abgeschaltet; der Grund nennt ihn, etwa „Das Regelprofil nor-bb-2021 schaltet die
  Prüfregel ab“.
- Ein Wert fehlt. Das Startfenster setzt `event start-window halle.courseplan.toml 90` (`--none` statt der Minuten entfernt es), die erwartete Starterzahl
  einer Kategorie `class set halle.courseplan.toml H21 --starters 40`, den Anstieg einer Bahn `course set
  halle.courseplan.toml A --climb 120`.
- Eine Kategorie hat keine Regelkategorie, zum Beispiel ein selbst gewählter Name wie „Offen“. `class set
  halle.courseplan.toml Offen --rule-category H21` ordnet ihr eine zu. Eine Regelkategorie, die in keiner Zeile
  der Tabelle steht, überspringt die Bahn ebenfalls.

Eine übersprungene Prüfregel hat nicht geprüft. Ein leeres Ergebnis heißt deshalb nicht, dass alles besteht. Lies
die Liste einmal durch, bevor du dich darauf verlässt.

### Score-Bahnen

`check` prüft auch Score-Bahnen. Die Regeln für Einzelbahnen (Winkel, Postenabstände entlang der Strecken) gelten für
sie nicht; acht eigene Regeln lesen die Postenmenge, das Limit und die Verbindungen. Alle Kennungen beginnen mit
`wkb2026.score.`:

- `value_code` (Fehler): Der Wert eines Postens stimmt mit dem Wert überein, den sein Code trägt (Kapitel 3,
  Score-Bahnen).
- `code_ambiguity` (Warnung): Zwei Codes der Bahn sehen auf dem Kopf gleich aus oder unterscheiden sich nur durch
  6 und 9, etwa 61 und 91.
- `ring` und `order` (Warnungen): Die Posten stehen nicht im Ring um Start und Ziel, und ihre Reihenfolge ist nicht
  offensichtlich, zum Beispiel weil sie auf der äußeren Hülle liegen und die Tour zum jeweils nächsten Posten fast die
  kürzeste ist. Beide Regeln gelten erst ab sechs Posten.
- `length_bands` (Warnung): Auf der Kostenfläche der Karte holt der gute Läufer standardmäßig 87 bis 93 Prozent aller
  Punkte, und der sehr gute Läufer läuft alle Posten an und ist nach 95 bis 100 Prozent des Limits im Ziel. Die
  Bänder sind Zielwerte mit einer Toleranz von standardmäßig 3 Prozentpunkten; nur eine Abweichung darüber hinaus
  ist ein Befund, eine innerhalb der Toleranz steht nur im Längenbericht. Bänder und Toleranz sind Einstellungen der
  Veranstaltung. Die Regel sucht Routen und braucht auf einer großen Karte einige
  Sekunden. Ohne Kartenobjekte oder bei einer gescheiterten Suche wird sie mit Grund übersprungen.
- `limit_penalty` (Warnung): Das Limit liegt zwischen 30 und 90 Minuten, und eine Minute darüber kostet mindestens
  so viele Punkte wie der höchste Postenwert.
- `link` (Fehler oder Warnung): Eine Verbindung braucht zwei verschiedene Posten der Bahn und darf nur einmal
  vorkommen. Eine Luftlinie durch Sperrgebiet oder über einen verbotenen Weg ist eine Warnung, ebenso eine Verbindung
  ohne zweite Route ähnlicher Länge. Für den zweiten Fall hat die Datei kein Merkmal; ist er gewollt, akzeptierst du
  den Hinweis mit einer Begründung.
- `mix` (Warnung): Der Anteil schwerer Posten passt auf 15 Punkte genau zur Einstellung `mix_hard_percent`. Die Regel
  urteilt ab fünf Posten.

Mehrere dieser Grenzen sind Vorschläge von freemapper-courseplan, keine Werte aus einer Quelle; die Quelle in der
Zeile sagt, welche. Einen Befund an einem Postenpaar akzeptierst du mit `--controls`, einen an der ganzen Bahn mit
`--course`, wie in den Beispielen `examples/gleisdreieck/check.de.txt` und `examples/rummelsburger-bucht/check.de.txt`. Mannschafts- und Staffelbahnen bleiben
ungeprüft.

### Prüfung der Veranstaltung

`check` führt auch die Prüfungen aus, die Purple Pen unter „Event Audit“ zusammenfasst (ADR 0112). Sie gelten für jede
Disziplin, Kartenart und jeden Druckmaßstab, und ihre Kennungen beginnen mit `wkb2026.audit.`:

- `repeated_control` (Warnung): Eine Einzelbahn läuft einen Posten zweimal hintereinander an. Eine Schmetterlingsbahn
  kommt erst nach anderen Posten zum mittleren Posten zurück und bekommt keinen Befund.
- `score_repeated_control` (Warnung): Eine Score-Bahn führt einen Code mehrfach auf. Die Befehle des Programms lehnen
  das ab, es entsteht also durch eine von Hand geänderte Projektdatei.
- `reversed_leg` (Hinweis): Eine Einzelbahn läuft von Posten a zu Posten b, eine andere von b nach a. Strecken vom
  Start und zum Ziel zählen nicht. Um zwei gegenläufige Strecken derselben Bahn kümmert sich `wkb2026.leg.opposing`. Für
  diese Prüfregel und `repeated_control` führt eine Strecke von Posten zu Posten; eine Querungsstelle dazwischen ändert
  nichts.
- `unused_control` (Hinweis): Ein Posten oder eine Querungsstelle liegt auf keiner Bahn. Bahnen jeder Art zählen.
- `empty_box` (Hinweis): Bei einem Posten auf einer Bahn ist Spalte D leer, oder Spalte E ist leer, obwohl Spalte F
  eine Kreuzung (10.1) oder Gabelung (10.2) oder Spalte G „zwischen“ (12.14) nennt. Querungsstellen bleiben außen vor.
- `missing_climb` (Hinweis): Einer Einzelbahn fehlt die Angabe zur Steigung. `course set --climb` trägt sie ein.
- `missing_punch` (Hinweis): Ein Posten auf einer Bahn hat keine Lochzange, während ein anderer Posten eine hat. Ein
  Projekt ganz ohne Lochzangen bekommt keinen solchen Hinweis. `control punch` setzt die Lochzange.
- `closeness` (Hinweis): Zwei Posten mit demselben Symbol in Spalte D stehen am Boden höchstens 100,5 m auseinander.
  Querungsstellen bleiben außen vor. Die Abstandsregeln der WKB (`wkb2026.distance.*`) gelten daneben.

### Eine Ausnahme begründen

Manche Befunde sind gewollt. Du akzeptierst sie mit der Kennung der Prüfregel, dem Ort und einer Begründung:

```sh
# zwei Posten, die bewusst nah beieinander stehen
freemapper-courseplan finding accept halle.courseplan.toml wkb2026.distance.min_half --controls 31,32 --note "Die Posten liegen an zwei Seiten desselben Gebäudes und gehören zu verschiedenen Bahnen."

# eine Strecke
freemapper-courseplan finding accept halle.courseplan.toml wkb2026.leg.acute_angle --leg A:3 --note "Der spitze Winkel ist gewollt, die Bahn wendet an diesem Posten."

# ein Posten und der Start
freemapper-courseplan finding accept halle.courseplan.toml wkb2026.distance.min_half --controls 31,S1 --note "Der Start liegt bewusst nah am ersten Posten, das Training beginnt mit einer kurzen Einlaufstrecke."
```

`--controls` nimmt Postencodes und die Kennung von Start oder Ziel, `--course BAHN` einen Befund der ganzen Bahn.
`--leg BAHN:N` nennt die Strecke, die von Position N der Bahn abgeht. Die Positionen zählen die Posten der Bahn ab
1, Querungsstellen mitgezählt, und 0 ist der Start. N ist also nicht die Postennummer auf der Karte: Auf Bahn A
mit den Posten 31 bis 37 ist `--leg A:6` die Strecke 36–37. Ein Befund an zwei Strecken bekommt `--leg` zweimal,
etwa `--leg A:2 --leg A:5`. Ein Befund der ganzen Veranstaltung braucht keine Ortsangabe. Gibst du einen Ort an, an
dem die Prüfregel nie etwas meldet, lehnt das Programm ab und nennt die Orte, an denen sie meldet. Akzeptierst du
denselben Befund noch einmal, ersetzt die neue Begründung die alte.

Die Begründung steht in der Projektdatei, bei einer Strecke zusammen mit ihren Enden. `check` zeigt akzeptierte
Befunde nicht mehr in der Liste, zählt sie aber in der Zusammenfassung. Mit `--all` stehen sie unter „akzeptiert“,
mit deiner Begründung. So sieht auch die Bahnlegerin im nächsten Jahr, warum die Bahn so ist.

Änderst du die Bahn, kann eine Ausnahme ihren Befund verlieren: Der Posten ist entfernt, die Bahn gelöscht, oder die
Strecke läuft jetzt zwischen anderen Posten. Im letzten Fall meldet `check` den Befund an der neuen Strecke wieder,
denn die alte Begründung galt für die alte Strecke. `check --all` listet solche Ausnahmen unter „nicht
zugeordnet“, die Zusammenfassung zählt sie, und am Exit-Code ändern sie nichts.

Willst du einen Befund wieder sehen oder eine nicht zugeordnete Ausnahme loswerden, nimmst du sie mit Prüfregel
und Ort zurück:

```sh
freemapper-courseplan finding remove halle.courseplan.toml wkb2026.distance.min_half --controls 31,32
freemapper-courseplan finding remove halle.courseplan.toml wkb2026.leg.acute_angle --leg A:3
```

`finding remove --leg` entfernt zuerst die Ausnahme für die Strecke, wie sie jetzt verläuft. Gibt es keine, entfernt
es die Ausnahmen an dieser Position, deren Strecke sich seitdem geändert hat.
Ändert sich die Kennung einer Prüfregel, etwa in einer neuen Programmversion, meldet `check` die Befunde dazu
wieder.

### Regelprofil und Aufsätze wählen

Eine Veranstaltung hat ein Basisprofil und beliebig viele Aufsätze darauf. Das Programm bringt zwei mit:
`wkb-2026` (Wettkampfbestimmungen Orientierungslauf 2026) und `nor-bb-2021`, einen Aufsatz mit den
Bahnempfehlungen von Berlin und Brandenburg. Beide setzt du mit einem Befehl:

```sh
freemapper-courseplan event profile halle.courseplan.toml wkb-2026 --overlay nor-bb-2021
```

Mehrere Aufsätze wiederholen `--overlay` und gelten in der angegebenen Reihenfolge. Das Programm lädt die Profile
vorher. Einen unbekannten Namen lehnt es mit der Liste der vorhandenen Profile ab. `info` zeigt das Profil an. In
jedem Befund von `check` beginnt die Kennung der Prüfregel mit ihrem Profil (`wkb2026`, `norbb2021`). Wie eine
Profildatei aufgebaut ist und wie man eine neue anlegt, steht in `crates/freemapper-courseplan/rules/README.md`.

### Datum und Veranstalter

`event set` legt das Datum der Veranstaltung und ihren Veranstalter in der Projektdatei ab:

```sh
freemapper-courseplan event set halle.courseplan.toml --date 2026-11-14 --organizer "OLV Beispiel"
freemapper-courseplan event set halle.courseplan.toml --no-organizer
```

Das Datum hat die Form `JJJJ-MM-TT`, ohne Uhrzeit. Der Veranstalter ist ein Text, der nicht leer sein darf. Gib
mindestens eine der Angaben `--date`, `--organizer`, `--no-date` und `--no-organizer` an; `--date` zusammen mit
`--no-date` ist ein Aufruffehler, ebenso die beiden Veranstalter-Optionen. `info` zeigt beides. Der IOF-XML-Export
schreibt sie als `Event/StartTime/Date` und `Event/Organiser/Name` und lässt ein Feld weg, das nicht gesetzt ist
(siehe "Weitergeben" unten). freemapper-print übernimmt sie in den Titelblock. Purple Pen kennt keines von beiden,
darum fassen Purple-Pen-Export, -Import und `sync` sie nicht an. Die Entscheidung steht in ADR 0090.

### Die ganze Veranstaltung verschieben

Wird die Karte in Mapper neu gezeichnet, verschoben oder gedreht, müssen die Bahnen folgen. `event transform` ändert
alle Positionen auf einmal: Posten, Start und Ziel, Sonderobjekte, Knickpunkte, den Druckbereich jeder Bahn und die
abgelehnten Standorte der Score-Suche.

```sh
freemapper-courseplan event transform halle.courseplan.toml --move 12,-4.5
freemapper-courseplan event transform halle.courseplan.toml --rotate 90 --pivot 150,100
freemapper-courseplan event transform halle.courseplan.toml --scale 1.02 --dry-run
```

`--move DX,DY` gilt in Kartenmillimetern, y zeigt nach unten. `--scale` nimmt einen Faktor von 0,01 bis 100.
`--rotate` nimmt Grad von -360 bis 360, auf dem Papier im Uhrzeigersinn. Jede Position wird um den Drehpunkt
skaliert, um ihn gedreht und dann verschoben. Ohne `--pivot` ist der Drehpunkt die Mitte aller Posten und
Sonderobjekte. Gib mindestens eine der ersten drei Angaben an. `--dry-run` zeigt das Rechteck, das die Veranstaltung
danach einnähme, und schreibt nichts.

Eine Drehung dreht Kreislücken und die Richtung der Postennummern mit. Ein Skalieren ändert die Streckenlücken und
die Größe von Texten; Kreislücken und der Abstand einer Nummer vom Kreis werden auf dem gedruckten Blatt gemessen
und bleiben. Der Druckbereich einer Bahn wird zum Rechteck um seine vier verschobenen Ecken und kann bei einer
Drehung größer werden.

Das Programm lehnt die ganze Änderung ab und schreibt nichts, wenn eine Position außerhalb der Karte läge, wenn ein
Text eine Größe außerhalb von 1 bis 50 mm bekäme oder wenn du eine Veranstaltung mit einem Bild, einem
Beschreibungsrahmen, einem Rechteck oder einer Ellipse drehst (alle sind achsenparallele Rahmen). Skaliere dann in kleineren Schritten oder ändere
zuerst die Textgröße. Der Editor hat dieselbe Funktion als „Veranstaltung verschieben…“ im Menü Veranstaltung: Er
zeigt das Rechteck vor dem Anwenden, und ein Rückgängig nimmt die Verschiebung zurück. Das Assistenten-Werkzeug heißt
`transform_event`. Die Entscheidung steht in ADR 0127.

### Die Kartendatei wechseln

`event set-map` lässt die Veranstaltung auf eine andere Karte gleichen Maßstabs zeigen, etwa nachdem die Karte unter
neuem Namen gespeichert oder neu gezeichnet wurde:

```sh
freemapper-courseplan event set-map halle.courseplan.toml halle-2027.omap
```

Sonst ändert sich nichts: Bahnen, Kategorien, akzeptierte Befunde und die Verknüpfung mit einer Purple-Pen-Datei
bleiben. Das Programm lehnt eine Karte in anderem Maßstab ab, eine Karte, die nicht jeden Posten und jeden Punkt eines
Sonderobjekts enthält (die Meldung nennt den ersten), und eine Waldkarte, die nicht in ISOM 2017-2 ist. Ist die neue
Karte gegen die alte verschoben, führe zuerst `event transform` aus; es geht, solange die verschobenen Positionen noch auf der alten Karte liegen. Der Editor hat dafür keinen Eintrag. Das
Assistenten-Werkzeug heißt `set_event_map` und nimmt die neue Karte als absoluten Pfad oder einen, der mit `~`
beginnt. Die Entscheidung steht in ADR 0128.

### Mit dem KI-Assistenten

Der Assistent hat sieben Werkzeuge dafür: `check` liefert die Befunde und die Zahlen; mit `all: true` auch akzeptierte und nicht zugeordnete Ausnahmen und
übersprungene Prüfregeln, wie `check --all`. `accept_finding` und `remove_accepted_finding` entsprechen `finding accept` und `finding
remove`, `set_rule_profile` entspricht `event profile`, `set_start_window` und `set_class` entsprechen `event
start-window` und `class set`, `set_event_details` entspricht `event set`, `transform_event` entspricht `event transform` und `set_event_map` entspricht `event set-map`. Bitte ihn zum Beispiel, die Bahnen zu prüfen, jeden Befund in einem Satz zu
erklären und dich zu fragen, bevor er einen akzeptiert. Die Begründung schreibst du oder diktierst sie ihm. Er soll
sie nicht erfinden.

### Berichte über die Bahnen

Vier Berichte geben dir die Zahlen für alle Bahnen auf einmal. Sie ändern nichts:

```sh
freemapper-courseplan report courses hall.courseplan.toml
freemapper-courseplan report cross-reference hall.courseplan.toml
freemapper-courseplan report leg-lengths hall.courseplan.toml
freemapper-courseplan report load hall.courseplan.toml
```

- `courses` ist die Bahnübersicht mit einer Zeile je Bahn: Art, Zahl der Postenbesuche (Querungsstellen zählen nicht), Länge, Steigung,
  Teilnehmerzahl und Kategorien. Die Länge ist die angegebene (die Längenangabe, wenn eine gesetzt ist). Eine
  Score-Bahn hat keine.
- `cross-reference` ist die Posten-Kreuzliste mit einer Zeile je Posten und einer Spalte je Bahn. In einer Zelle stehen
  die Postennummern, unter denen die Bahn den Posten anläuft, zum Beispiel `1, 3`. In der Spalte einer Score-Bahn heißt
  `x`, dass die Bahn den Posten führt.
- `leg-lengths` listet die gemessenen Strecken jeder Einzelbahn von der Start- bis zur Zielstrecke auf, darunter je
  Bahn die kürzeste, die längste und die mittlere Strecke.
- `load` zählt die Teilnehmerzahlen aller Bahnen zusammen, die einen Posten anlaufen oder eine Strecke laufen, und
  nennt daneben die Zahl der Bahnen ohne Teilnehmerzahl. Eine Strecke hat eine Richtung: von 31 nach 32 und von 32
  nach 31 sind zwei Strecken.

Bei den Streckenlängen und der Streckenbelastung teilt eine Querungsstelle eine Strecke nicht: Die Strecke führt vom
Start oder von einem Posten durch die Querungsstelle zum nächsten Posten oder zum Ziel. Die Belastung durch eine
Score-Bahn ist eine Obergrenze, weil niemand jeden Posten anlaufen muss. Bahnen mit ausgeblendeter Auswertung
(`course set --hide-from-reports`) fehlen in allen vier Berichten, ebenso Team- und Staffelbahnen.

Die Textausgabe nennt Längen in Kilometern. Mit `--json` gibt jeder Bericht die Antwort des gleichnamigen
MCP-Werkzeugs aus (`report_courses`, `report_cross_reference`, `report_leg_lengths`, `report_load`), mit Längen in
ganzen Metern. In der Posten-Kreuzliste dieser Antwort steht `[0]` für das, was die Tabelle als `x` zeigt.

Im Editor öffnet die Schaltfläche „Berichte“ in der Werkzeugleiste ein Fenster mit den Reitern „Bahnübersicht“,
„Posten-Kreuzliste“, „Streckenlängen“ und „Belastung“, jeder mit einer Tabelle (die Belastung hat je eine für Posten und
Strecken). Ein Reiter lädt seinen Bericht, wenn
du ihn öffnest, und zeigt deshalb das gespeicherte Projekt. Längen stehen dort in Metern. „Schließen“ oder Esc
schließt das Fenster.

## 9. Mit Purple Pen abgleichen

Der Weg hinein ist `import`; der Weg zurück ist `export --ppen` (weiter unten). `sync` holt Änderungen aus Purple Pen zurück (weiter unten). `import` übernimmt ein Purple-Pen-Event (`.ppen`), das für dieselbe Karte gezeichnet
ist. Die Karte muss in OOM vorliegen und denselben Maßstab haben wie das Event.

```sh
freemapper-courseplan init karte.omap --ppen event.ppen
freemapper-courseplan import projekt.courseplan.toml --ppen event.ppen
```

`init --ppen` legt ein neues Projekt aus dem Event an. `init --ppen event.ppen --print` druckt gleich weiter: Es ruft direkt nach dem Anlegen `print` auf (siehe unten) und listet die PDFs, mit `--print-bin DATEI` und `--open` wie bei `print`. Ein Event ohne Einzel- oder Score-Bahn ist kein Fehler; `init` sagt, dass es noch nichts zu drucken gibt. `import` füllt ein bestehendes Projekt. Hat das Projekt schon Posten,
Bahnen oder Sonderobjekte, bricht `import` ab. Mit `--replace` ersetzt es diese durch den Inhalt des Events;
Kategorien und akzeptierte Befunde bleiben. Der Pfad der `.ppen` steht danach relativ zur Projektdatei im Projekt.

Was ankommt: Posten mit Code, Lage und Beschreibung (nach dem Standard 2024 umnummeriert, mit dem Text der Spalte F), die Beschreibungen von Start und Ziel, Einzelbahnen mit
Knickpunkten, abgeflaggten Strecken und Teilabflaggungen, die Bahndaten (Zweittitel, Längenangabe, Teilnehmerzahl, „Auswertung ausblenden“, erste Postennummer), die Lage der Postennummern, Sperrgebiete, Gefahrenbereiche, verbotene
Routen, Erste-Hilfe- und Verpflegungsstellen, Begrenzungen, Linien, Weißflächen und Texte. Purple Pen zählt die y-Achse nach oben; der Import dreht sie um.
Liegen die Posten dann nicht auf der Karte, bricht er ab. Ein Sonderobjekt mit einem Punkt außerhalb der Karte
entfällt mit einem Hinweis.

Eine Bahn mit Gabelungen und Schleifen kommt als Gabelbahn an (ADR 0138): Das Projekt behält ihren Graphen, `list courses`
zeigt ihre Varianten (`Course 1: 37`), der Editor und die Berichte lassen sie aus. Den Graphen ändern `course fork` und
`course loop` (siehe „Gabelungen und Schleifen“ in Kapitel 4). Ein `export` und ein `sync` schreiben ihn in die Datei zurück;
`print` lässt eine solche Bahn aus und nennt sie in einem Hinweis.

Was nicht ankommt, steht nach dem Import als Hinweis auf dem Terminal: alternative Posten
und eine Bahn mit Gabelungen oder Schleifen in einer Form, die der Leser nicht kennt,
und Score-Bahnen. Alle Lücken in Kreisen und Strecken kommen an.
Bahndaten außerhalb der Grenzen aus der Tabelle unter „Bahndaten“ entfallen mit einem Hinweis, ebenso eine
Teilabflaggung an einem Punkt, der kein Knickpunkt ist. Passermarken, optionale Querungen, vorübergehende Baustellen, Bilder, Rechtecke, Ellipsen und Beschreibungsflächen kommen als Sonderobjekte an. Ein Bild, dessen Daten nicht im genannten Format vorliegen, entfällt mit einem Hinweis.
Ein Stück mit weniger als zwei Orten kommt als Hinweis. Eine Baustelle oder Weißfläche mit mehreren Ringen wird zu einem
Objekt je Ring. Ein Text behält seine obere linke Ecke, Schrifthöhe, Schrift, Fett, Kursiv, Box und Farbe; eine Linie
behält Art, Farbe, Breite, Abstand und Strich. Ein Kartenwechsel kommt als Punkt der Bahn an, mit der Kartenwende, eine Kartenausgabe vor oder direkt nach dem Start. Gleiche Bahnnamen bekommen eine Nummer. Der Abstand einer Nummer zum Kreis
ist nur ungefähr richtig, die Richtung stimmt. Ein Symbol ohne Gegenstück im Standard 2024, etwa die Funkstelle,
fehlt in der Beschreibung und steht im Hinweis.

Der KI-Assistent hat dafür das Werkzeug `import_ppen` mit `project`, `path` und `replace`. Die Entscheidungen
dahinter stehen in ADR 0034.

### Export nach Purple Pen

```sh
freemapper-courseplan export projekt.courseplan.toml --ppen event.ppen
freemapper-courseplan export projekt.courseplan.toml --ppen event.ppen --new
```

Der Export schreibt die Einzel- und Score-Bahnen als Purple-Pen-Event. Gibt es die Datei schon, ändert er sie an Ort und
Stelle: Was das Projekt nicht kennt, bleibt stehen.
Bahndaten und Teilabflaggungen schreibt der Export. Eine Bahn, die neu in die Datei kommt, übernimmt die
Teilabflaggung einer Strecke, die sie mit einer anderen Bahn teilt, weil Purple Pen nur eine Fassung einer Strecke
hält. Kreis- und Streckenlücken schreibt der Export; Kartenwechsel schreibt er als Punkte der Bahn, eine Kartenausgabe vor dem Start immer, eine nach dem Start nur in eine Datei, die sie schon hat. Die Lücken, die Purple Pen selbst berechnet, wo
eine Strecke eine andere kreuzt oder sich Kreise berühren, speichert das Programm nicht, und Purple Pen zeichnet sie
neu. Nur Zeilen, die sich unterscheiden, werden neu
geschrieben. Mit `--new` entsteht die Datei neu, und die alte geht verloren. Ohne vorhandene Datei legt der Export
sie an; die Beschreibungen folgen dann dem Standard und der Sprache des Projekts (ohne Angabe 2018 und die
Sprache des Programms). Ein vorhandenes Event behält seinen Standard, solange das Projekt keinen setzt.

Der Export schreibt Begrenzungen, Linien, Weißflächen, Texte, Passermarken, optionale Querungen, vorübergehende
Baustellen, Bilder, Rechtecke, Ellipsen und Beschreibungsflächen. Eine Linie, ein Rechteck, eine Ellipse oder ein Text, die du ohne Aussehen anlegst, bekommen den Standard
von Purple Pen; mit Aussehen bekommen sie es. Ein Teil, der sich nicht änderte, behält seine Bytes, ein Bild eingeschlossen.
Ein neuer Text hat noch keine Box; der Export schätzt eine aus Text und Größe und sagt das in einem Hinweis, denn Purple
Pen kann die Box neu einpassen. Entfernst du einen Text im Projekt, verschwindet er aus der Datei.

**Texte des Beschreibungsblatts.** Ein Projekt, das vor Version 0.31.0 verknüpft wurde, hält keine Blatttexte. Der
erste `export` auf die verknüpfte Datei und der erste `sync` lassen deshalb die Texte der Datei unangetastet und
übernehmen sie mit je einem Hinweis ins Projekt. Der Projektschlüssel `sources.ppen_extras = 1` hält das fest. Danach
entfernt ein Text, den du löschst, ihn auch aus der Datei. Purple Pens Stempelmuster und Stempelkarte bleiben, wie sie sind.

**Projekte, die eine ältere Version verknüpft hat.** Wurde ein Projekt mit seiner `.ppen` verknüpft, bevor die
Projektdatei Bahndaten, Teilabflaggungen, Lücken, Texte der Spalte F oder Beschreibungen von Start und Ziel fassen
konnte, stehen dort leere Werte, wo die Datei welche hat.
Der erste `export` in die verknüpfte Datei und der erste `sync` übernehmen die Werte der Datei ins Projekt und nennen
jeden in einem Hinweis. Der Schlüssel `sources.ppen_course_data` in der Projektdatei merkt sich das, auch für die
Lücken und Beschreibungen; von da an heißt ein leerer Wert, dass du ihn gelöscht hast.

Die Lücken sind älter als dieser Schlüssel. Ein Projekt ohne eine einzige Lücke übernimmt die der Datei. Hat es eine
eigene Lücke, behält es nur seine, und Hinweise nennen die Lücken, die das Schreiben aus der Datei entfernt.

Version 0.20.0 konnte hier Lücken löschen: Bei einem Projekt, das mit 0.19.0 oder älter verknüpft wurde, schrieben
ihr `export` und `sync` die `.ppen` ohne sie. Ist das passiert, lege eine ältere Kopie der `.ppen` zurück und starte
`export` oder `sync` erneut. Hast du in 0.20.0 alle Lücken eines Projekts entfernt und die Datei seitdem nicht
geschrieben, kommen sie einmal mit Hinweis zurück; entferne sie dann noch einmal.

Auch die Texte der Spalte F und die Beschreibungen von Start und Ziel sind älter als der Schlüssel (Version 0.19.0 hat
sie eingeführt). Ein Projekt, das nichts davon enthält, übernimmt die der Datei. Enthält es eines davon, behält es nur
seine eigenen, und Hinweise nennen, was das Schreiben aus der Datei entfernt.

Die Versionen 0.19.0 und 0.20.0 konnten sie löschen: Bei einem Projekt, das mit 0.18.1 oder älter verknüpft wurde,
schrieben ihr `export` und `sync` die `.ppen` ohne sie. Eine ältere Kopie der `.ppen` bringt sie zurück, wie bei den
Lücken. Hast du in 0.19.0 oder 0.20.0 alle entfernt und die Datei seitdem nicht geschrieben, kommen sie einmal mit
Hinweis zurück; entferne sie dann noch einmal.

In drei Fällen musst du weiter aufpassen:

- Ein Export in eine vorhandene `.ppen`, die nicht die verknüpfte ist, ersetzt ihre Bahndaten, Abflaggungen und Lücken
  durch die des Projekts, auch durch leere. Für die Texte der Spalte F und die Beschreibungen von Start und Ziel gilt
  dasselbe.
- Änderst du `sources.ppen` von Hand, bleibt der Schlüssel, und leere Werte gelten für die neue Datei als gelöscht.
  Verknüpfe eine Datei mit `import` oder `export`.
- Eine Bahn, die der Import auslässt, zum Beispiel eine ohne Ziel, behält ihre Strecken in der Datei. Änderst du die
  Knicke oder die Abflaggung einer Strecke, die sie teilt, bricht der Export ab.

Der Export löscht nie. Steht ein Posten, eine Bahn oder ein Sonderobjekt in der Datei, aber nicht im Projekt, bleibt
es dort, und das Programm meldet es als behalten. Das Projekt kann nicht wissen, ob es dort gelöscht oder in Purple
Pen neu angelegt wurde. Das entscheidet `sync` (weiter unten) mit Hilfe der Basiskopie.

Die Purple-Pen-Kennungen bestimmen, welches Objekt welches ist. Gilt die Datei als Partnerdatei des Projekts
(`sources.ppen`), schickt der Export die gespeicherten Kennungen mit und speichert neue im Projekt. Das gilt auch,
wenn der Export die Datei neu anlegt oder mit `--new` ersetzt und das Projekt noch keine Partnerdatei hat; dann trägt
er sie ein. Hat das Projekt schon eine andere Partnerdatei, bleibt es dabei. Bei jedem anderen Ziel schreibt der Export
nichts ins Projekt zurück. Ohne Verknüpfung ordnet er Starts, Ziele und Querungsstellen nach ihrem Code zu, sonst nach
der Reihenfolge, wenn die Zahlen gleich sind (je Art ganz oder gar nicht).

Das Programm nennt auf dem Terminal, was es nicht oder anders schreibt:

- `sync` liest eine Score-Bahn zurück: Posten, die du in Purple Pen hinzufügst, entfernst oder umsortierst, und eine dort neu angelegte oder gelöschte Bahn kommen im Projekt an. Zeitlimit, Abzug und Pflichtverbindungen stehen nicht in einer `.ppen` und bleiben, wie das Projekt sie hat; eine Bahn aus Purple Pen bekommt ein Zeitlimit von 45 Minuten, das richtige setzt du mit `score course set`. Punkte werden nicht gemergt: Der Code trägt den Wert.
- Mannschafts- und Staffelbahnen entfallen, jede mit ihrer Art. Eine Score-Bahn wird mit ihren Posten und deren Werten als Punkte geschrieben; Zeitlimit, Abzug und Pflichtverbindungen bleiben im Projekt, und ein Hinweis sagt das.
- Ein Symbol ohne Gegenstück in Purple Pen fehlt in der Beschreibung.
- Eine Teilabflaggung bleibt an ihrem Knick, wenn du Knicke verschiebst. Fehlt der abgeflaggte Knick, entfällt sie.
- Geben Bahnen eines Maßstabs einem Posten verschiedene Kreislücken, oder geben Bahnen einer Strecke verschiedene
  Lücken, bricht der Export ab: Purple Pen zeichnet nur eine Fassung, deshalb nennt die Meldung den Posten oder die
  Strecke. Gib den Bahnen dieselben Lücken, zum Beispiel mit `course gap` (es teilt Kreislücken standardmäßig) und demselben Aufruf für die Strecke jeder Bahn.
- Ein geänderter Titel der Veranstaltung gelangt nicht in eine vorhandene Datei.
- Hat Purple Pen eine Strecke selbst abgeflaggt, die das Projekt nicht kennzeichnet, steht das als Hinweis da.

Als Ziel sind die Projektdatei, die Karte und die Zieldatei von `--iof-xml` im selben Aufruf nicht erlaubt. Eine Basisdatei
liest das Programm nur bis zur festen Größengrenze; eine kaputte oder fremde Datei gibt eine Fehlermeldung. Passt die
Datei nicht zur Karte, schreibt der Export nichts.

**In Purple Pen 4.0 geöffnet.** Der Export eines früheren Beispiels (Lübecker Altstadt) ließ sich dort ohne Fehler
öffnen, und der Inhalt wirkte richtig (geprüft vom Autor, 10.11.2026); der Schreiber ist derselbe. Das jetzige Beispiel
[`rummelsburg-sprint.ppen`](../../examples/rummelsburger-bucht/rummelsburg-sprint.ppen) ist noch nicht in Purple Pen
geöffnet worden. Außerdem wird die Datei mit dem Leser von freemapper-course wieder eingelesen, und der Export einer eingelesenen Datei ergibt dieselben
Bytes.

Der KI-Assistent hat dafür das Werkzeug `export_ppen` mit `project`, `path` und `new`; der Pfad muss auf `.ppen`
enden. Der Schreiber liegt in `freemapper-course` (freemapper-core), die Entscheidungen stehen in ADR 0035.

### Mit Purple Pen abgleichen (`sync`)

```sh
freemapper-courseplan sync projekt.courseplan.toml --dry-run
freemapper-courseplan sync projekt.courseplan.toml
```

`sync` führt das Projekt und die verknüpfte `.ppen` in beide Richtungen zusammen. Das Projekt muss vorher verknüpft
sein, mit `export --ppen DATEI` oder `import --ppen DATEI`; ohne Verknüpfung bricht `sync` ab und sagt das. Starte
es jedes Mal, wenn du zwischen den beiden Programmen wechselst.

> **Warnung: Schließe das Event in Purple Pen, bevor du `sync` startest, und öffne es danach neu.** Purple Pen hält
> das Event im Speicher. Ist es noch offen, wenn `sync` die `.ppen` schreibt, verwirft sein nächstes Speichern alles,
> was `sync` hinzugefügt hat. Der folgende `sync` sieht diese Objekte dann als in Purple Pen gelöscht und löscht sie
> ohne Konflikt auch aus dem Projekt. Bist du unsicher, starte zuerst `--dry-run`; der schreibt nichts.

**Die Basiskopie.** `sync` vergleicht jedes Feld in drei Fassungen: die Datei, wie der letzte Abgleich sie
hinterlassen hat, die Datei jetzt und das Projekt jetzt. Die erste Fassung liegt als `X.courseplan.ppen-base` neben
der Projektdatei (zu `event.courseplan.toml` also `event.courseplan.ppen-base`). Ihre Endung ist nicht `.ppen`,
damit sie niemand aus Versehen in Purple Pen öffnet. Lege sie zusammen mit der Projektdatei in Git ab. `sync`
entfernt aus der Kopie das Attribut `absolute-path` der Karte, weil dort der Pfad deines Home-Ordners steht und der
Abgleich es nicht vergleicht. In der Projektdatei steht eine Tabelle `[sync]` mit der Verknüpfung und einem Hashwert
der Basiskopie.

**Erster Abgleich.** Es gibt noch keine Basiskopie. `sync` sagt das, löscht nichts und behandelt jeden Unterschied
als Konflikt. Am Ende schreibt es die Basiskopie. Dasselbe passiert, wenn die Basiskopie fehlt, zu einer anderen
Datei gehört oder nicht zu ihrem Hashwert passt; der Hinweis nennt den Grund.

**Probelauf.** `--dry-run` listet auf, was der Abgleich in jeder Richtung ändern würde und welche Konflikte offen
sind. Er schreibt nichts, auch keine Entscheidungen.

**Was zusammengeführt wird.** Jedes Feld für sich: bei einem Posten Code, Art, Position, jede Spalte der
Beschreibung und der Text der Spalte F; bei einer Bahn Name, Posten, Anstieg, Druckmaßstab und die Lage jeder Nummer, die Kreislücken jedes Postens, Zweittitel, Längenangabe, Teilnehmerzahl,
„Auswertung ausblenden“ und erste Postennummer; bei einer Strecke Knickpunkte, Abflaggung und Lücken; bei einem Sonderobjekt seine Form. Ein Feld, das nur eine Seite geändert hat, geht auf
die andere. Haben beide Seiten dieselbe Änderung gemacht, zählt sie einmal. Hast du im Projekt Posten 34 verschoben
und jemand in Purple Pen Posten 31, kommen beide Verschiebungen an. Auch ein Löschen ist eine Änderung: auf der einen
Seite gelöscht und auf der anderen unberührt heißt auf beiden gelöscht. Fügen zwei Leute an verschiedenen Stellen
einer Bahn verschiedene Posten ein, bleiben beide Einfügungen.

**Konflikte.** Ein Feld, das beide Seiten verschieden geändert haben, ist ein Konflikt. Ebenso, wenn eine Seite ein
Objekt löscht, das die andere bearbeitet hat. Löscht Purple Pen eine Bahn, auf der das Projekt Kategorien hat, ist
das auch ein Konflikt, weil die Kategorien mit verschwänden. `sync` gibt jeden Konflikt mit seinem Schlüssel und drei
Werten aus. Hier wurde Posten 34 im Projekt nach rechts und in Purple Pen nach links verschoben:

```text
Abgleich mit out.ppen.
Änderungen nach Purple Pen: 0
Änderungen ins Projekt: 0
Auf beiden Seiten gleich geändert: 0
control/34/position weicht ab.
Basis: -1.200, -12.400 mm
Projekt: -1.000, -12.400 mm
Purple Pen: -1.400, -12.400 mm
1 Konflikt ist noch offen. Es wurde nichts abgeglichen. Mit --take ours oder --take theirs wählst du für alle eine Seite, mit --take SCHLÜSSEL=ours oder --take SCHLÜSSEL=theirs für einen einzelnen Konflikt.
```

Solange ein Konflikt offen ist, schreibt `sync` nichts, auch nicht die Änderungen ohne Konflikt, und endet mit
Exitcode 1. Mit `--take` entscheidest du:

- `--take ours` behält für jeden offenen Konflikt den Wert des Projekts, `--take theirs` nimmt den der Purple-Pen-Datei.
  Es wird nichts gespeichert; es gilt nur für diesen Aufruf.
- `--take control/34/position=theirs` entscheidet einen Konflikt und darf mehrfach vorkommen. Bleiben andere Konflikte
  offen, steht die Entscheidung mit einem Fingerabdruck beider Werte in der Projektdatei unter
  `[[sync.decisions]]`. Sie gilt, solange die Werte gleich bleiben; ändert sich einer, ignoriert `sync` die
  Entscheidung und sagt das. Ein abgeschlossener Abgleich löscht alle gespeicherten Entscheidungen.

Die Schlüssel haben die Form `control/34/position`, `control/32/column/g`, `control/35` (der ganze Posten),
`course/A/stops`, `course/A/number/31`, `leg/31-32` oder `special/WATER1`. Mit `sync --dry-run` siehst du, welche
offen sind.

**Was geschrieben wird.** Ist kein Konflikt offen, schreibt `sync` in dieser Reihenfolge: die `.ppen`, die
Projektdatei, die Basiskopie. Kurz vor dem ersten Schreiben liest es die `.ppen` noch einmal. Hat Purple Pen
inzwischen gespeichert, wird nichts geschrieben, und du startest `sync` erneut. Bricht ein Absturz oder eine volle
Platte den Abgleich dazwischen ab, beendet der nächste `sync` die Arbeit: Änderungen, die beide Seiten schon haben,
sind keine Konflikte, und eine Basiskopie, die laut Projektdatei veraltet ist, wird repariert. Ein Posten bleibt in
der `.ppen`, wenn eine Bahn dort ihn noch anläuft, auch wenn das Projekt ihn gelöscht hat; ein Hinweis sagt das.

**Was nur in courseplan bleibt.** Kategorien, erwartete Starter, akzeptierte Befunde, Druckbereiche, Mannschafts-,
Staffelbahnen, Zeitlimit, Abzug und Pflichtverbindungen von Score-Bahnen, abgeflaggte Strecken als Sonderobjekte und verbotene Routen mit mehreren Punkten kommen nie
nach Purple Pen, und `sync` rührt sie nicht an. Ein Hinweis nennt jede Mannschafts- und Staffelbahn, zum
Beispiel `Hinweis: nicht nach Purple Pen geschrieben: T ausgelassen: Bahnart Mannschaftsbahn wird nicht nach Purple
Pen exportiert`. Umgekehrt bleibt in der `.ppen` unverändert, was der Import auslässt, etwa alternative Posten. Ein in Purple Pen umbenannter Posten oder eine umbenannte Bahn wird in akzeptierten Befunden, Strecken und
den Bahnlisten der Sonderobjekte nachgezogen. Lässt Purple Pen eine Nummernlage automatisch oder setzt sie auf
automatisch zurück, bleibt sie auch im Projekt automatisch. Entfernt eine Seite eine Strecke, deren Verlauf die andere
ändert, gewinnt das Entfernen, und ein Hinweis sagt das.

**Ablehnungen.** `sync` lehnt ab und schreibt nichts, wenn die `.ppen` aus einer unbekannten Purple-Pen-Version
stammt, wenn die verknüpfte Datei fehlt oder wenn der Schreiber ein Objekt der Datei dem zusammengeführten Projekt
nicht zuordnen konnte. Der letzte Fall kann eintreten, wenn du in einem Abgleich zwei Postencodes vertauschst und
eine Bahn umbenennst; mach das in zwei Schritten.

Der KI-Assistent hat zwei Werkzeuge. `sync_ppen` nimmt `project`, `dry_run` und `take` (`ours` oder `theirs` für den
ganzen Aufruf) und gibt `written`, `conflicts`, `changes` und `notes` zurück. `resolve_sync_conflict` nimmt
`project`, `key` und `take`, speichert eine Entscheidung und gibt zurück, was noch offen ist; ist nichts mehr
offen, schließt `sync_ppen` den Abgleich ab. `sync --json` gibt dieselben Felder aus. Die Entscheidungen dahinter
stehen in ADR 0040.

## 10. Weitergeben: IOF-XML für OE

Mit `export` gibst du die Bahnen an Auswertungsprogramme weiter, die IOF-XML 3.0 lesen:

```sh
freemapper-courseplan export rummelsburg-sprint.courseplan.toml --iof-xml course-data.xml
```

Das Programm schreibt alle Einzel- und Score-Bahnen der Veranstaltung in die Datei: Posten mit Kartenposition, die
Postenfolge jeder Bahn, Streckenlängen, Anstieg, die Lage der Postennummern und die Zuordnung der Bahnen zu
Kategorien. Eine vorhandene Datei ersetzt es erst, wenn die neue vollständig geschrieben ist. Ohne `--iof-xml` tut
`export` nichts und endet mit Fehlercode 2.

Was du wissen solltest:

- Der Titel der Veranstaltung steht in `Event/Name`. Ein Datum, das du mit `event set` gesetzt hast, schreibt das
  Programm als `Event/StartTime/Date`, einen Veranstalter als `Event/Organiser/Name`, in der Reihenfolge, die das
  Schema verlangt. Ohne beide fehlen die Elemente.
- Mannschafts- und Staffelbahnen schreibt das Programm nicht. Es nennt jede übersprungene Bahn mit
  ihrer Art.
- Eine Score-Bahn steht mit dem Wert jedes Postens in `CourseControl/Score`. Für das Zeitlimit, den Abzug je angefangene Minute und die Pflichtverbindungen hat das Schema kein Element. Die Bahn trägt sie deshalb in einem `Extensions`-Element im Namensraum `https://github.com/HenryJobst/freemapper-courseplan/ns/score/1` (`ScoreCourse` mit `timeLimitMin`, `penaltyPerMin` und je Paar ein `Link`). Der Abzug ist der aufgelöste, der Standard eingeschlossen. Programme, die den Namensraum nicht kennen, übergehen ihn. Die Regel, dass bei gleicher Punktzahl die schnellere Läuferin oder der schnellere Läufer gewinnt, steht nicht in der Datei, sondern auf dem Auswertungsbogen (siehe Score-Bahnen).
- Nennst du als Zieldatei die Projektdatei oder die Karte, bricht `export` mit einem Fehler ab und lässt beide
  unberührt.
- Ist die Karte georeferenziert, tragen Start, Posten und Ziel Breite und Länge mit sechs Nachkommastellen. Fehlt die
  Georeferenzierung oder nutzt die Karte ein Koordinatensystem, das das Programm nicht kennt, enthält die Datei nur
  Kartenpositionen, und `export` sagt das. OE, OCAD und Condes sind mit diesen Positionen nicht getestet.
- Abgeflaggte Strecken und Teilabflaggungen fehlen noch. Die Kartenausdehnung steht als 0/0 mm in der Datei.
- `Length` ist die Längenangabe, wenn die Bahn eine hat. Zweittitel, Teilnehmerzahl und „Auswertung ausblenden“ stehen
  nicht in der Datei.
- Die Uhrzeit `createTime` ist UTC und trägt das Zeichen `Z`. Für die Bahnen spielt sie keine Rolle.
- Das Beispiel [`course-data.xml`](../../examples/rummelsburger-bucht/course-data.xml) ist gegen das IOF-Schema
  geprüft, und ein Test liest den Export mit dem IOF-Leser von freemapper-course (dem von freemapper-print) wieder
  ein. Ein Import in OE, Purple Pen oder Condes ist nicht getestet, weil im Projekt niemand OE hat. Wer die Datei
  dort importiert, soll melden, was ankommt.
- Purple Pen, OCAD und Condes schreiben die y-Achse nach oben, entgegen dem Standard. Dieser Export folgt dem
  Schema (y nach unten). Zeigt ein Programm die Posten gespiegelt, sag bitte, welches.

Der KI-Assistent hat dafür das Werkzeug `export_iof_xml` mit `project` und `path`; der Pfad muss auf `.xml` enden.
Die Entscheidungen dahinter stehen in ADR 0033.

### Drucken mit freemapper-print

courseplan überlässt das Drucken [freemapper-print](https://github.com/HenryJobst/freemapper-print) ab Version 0.15.0,
das du daneben installierst (es bleibt optional). Ein Befehl erledigt, was du sonst von Hand tätest:

```sh
freemapper-courseplan print rummelsburg-sprint.courseplan.toml
```

courseplan schreibt die Bahnen als Purple-Pen-Datei nach `rummelsburg-sprint.print/event.ppen`, lässt freemapper-print
dort seine Projektdatei `freemapper-print.toml` anlegen (nur beim ersten Mal) und danach die PDFs nach
`rummelsburg-sprint.print/out/` schreiben, eines je Bahn, benannt nach der Bahn. Der Text von freemapper-print kommt
unverändert durch, danach listet courseplan die PDFs dieses Laufs. Der Exit-Code ist 0, wenn freemapper-print mit 0
endet, auch wenn es Hinweise gab, sonst 1.

- `--course NAME` druckt eine Bahn. `--open` öffnet den Ordner mit den PDFs.
- Das Layout (Blattgröße A6 bis A2, Druckmaßstab, Passepartout, Beschreibungskasten) steht in `freemapper-print.toml`.
  Die Datei gehört dir und freemapper-print: courseplan überschreibt sie nie, ein zweiter Lauf behält deine Änderungen.
  Ändere sie von Hand, mit `freemapper-print edit` oder mit der Schaltfläche „Layout bearbeiten“ im Editor.
- Hat die Datei kein Layout für einen Druckmaßstab deiner Bahnen, warnt courseplan. `--reset-layout --yes` legt die Datei
  als `freemapper-print.toml.old` beiseite und lässt freemapper-print eine neue anlegen.
- `check` nennt auch eine Bahn, für deren Druckmaßstab die Layout-Datei kein Blatt hat (Gruppe „Druck“, das Feld `print` in `--json` und im MCP-Werkzeug), sobald `print` die Datei angelegt hat. Das ist ein Hinweis und kein Befund: Er ändert keinen Zähler und keinen Exitcode (ADR 0123).
- `print` warnt auch, wenn dein freemapper-print älter ist, als ein Merkmal deiner Bahnen verlangt: erste Postennummer ab 0.19.0, Score-Punkte und teilweise markierte Strecken ab 0.20.0. Aktualisiere freemapper-print; courseplan installiert es nie (ADR 0124).
- `print` warnt, wenn ein Start, Ziel oder Posten außerhalb der Karte liegt, etwa nachdem die Karte beschnitten wurde, und nennt die Codes; die PDFs entstehen trotzdem. Team- und Staffelbahnen werden nicht gedruckt; die Ausgabe nennt sie. Eine Score-Bahn geht unverändert an freemapper-print; den Wert eines Postens zeigt das Blatt erst in einer freemapper-print-Version, die ihn zeichnet. freemapper-print lässt Bahnen mit
  Gabelungen oder Schleifen aus, die courseplan nicht baut.
- Drucke mit 100 Prozent und ohne „An Seite anpassen“, sonst stimmt der Maßstab nicht.
- Eine erste Postennummer ungleich 1 braucht freemapper-print ab 0.19.0, damit die Posten auf der Karte richtig
  nummeriert sind. Die Postenbeschreibung zählt in jeder bisherigen Version von freemapper-print ab 1, auch in 0.19.0,
  Karte und Beschreibung weichen also voneinander ab. Prüfe das Blatt, bevor du die Auflage druckst.
- freemapper-print zeichnet eine Teilabflaggung ab Version 0.20.0; eine ältere lässt sie weg.

courseplan sucht freemapper-print in dieser Reihenfolge: `--print-bin DATEI`, Umgebungsvariable `FREEMAPPER_PRINT`,
`print_path` in der Tabelle `[print]` von `settings.toml` (Schlüssel `path`), Ordner des courseplan-Programms, `PATH`.
Es sucht nie im Ordner der Karte oder des Projekts, und ein Pfad, den du nennst, muss absolut sein. Ohne ein brauchbares
freemapper-print sagt der Befehl, wo man es bekommt, und endet mit 1.

Mit der Purple-Pen-Datei zeichnet freemapper-print je Druckmaßstab ein Layout und einen Kasten für die Postenbeschreibung in
die Ecke der Karte. Deshalb nimmt der Befehl sie und nicht IOF-XML, das ein Layout im Kartenmaßstab ohne Kasten und ohne
abgeflaggte Strecken ergäbe.

Im Editor tun die Schaltflächen „Drucken“ und „Layout bearbeiten“ dasselbe (Taste Umschalt+P druckt). „Drucken“ arbeitet
auf der gewählten Bahn, ohne Auswahl auf allen Bahnen; der Dialog zeigt die PDFs und den Text von freemapper-print als
einfachen Text. „Layout bearbeiten“ startet den Layout-Editor von freemapper-print und öffnet ihn in einem neuen Tab;
er endet, wenn du den courseplan-Editor schließt. Beide Schaltflächen bleiben aus, mit dem Grund als Tooltip, solange
freemapper-print fehlt oder zu alt ist. Bei eingeschalteter Druckvorschau sind sie aus. Die Vorschau ist die eigene
Zeichnung von courseplan und kennt das Druck-Layout nicht; die PDFs folgen `freemapper-print.toml`.

Der Befehl ist mit freemapper-print 0.15.0 und dem Beispiel `rummelsburg-sprint` durchgespielt: ein PDF im Maßstab 1:4000, ein zweiter Lauf ließ die Layout-Datei unverändert, und `--reset-layout --yes` legte sie als `.old` beiseite. Der KI-Assistent hat das Werkzeug `print_courses` (`project`, optional `course`, `open`, `reset_layout` mit `yes`). Ein `--print-bin` gibt es dort nicht: Es nimmt das freemapper-print, das du eingerichtet hast, und lässt sich nicht dazu bringen, ein anderes Programm zu starten. Die Entscheidungen stehen in ADR 0104.
