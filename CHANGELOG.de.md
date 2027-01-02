# Änderungen

[English version](CHANGELOG.md) · [Handbuch](docs/manual/de.md)

Hier stehen alle wichtigen Änderungen an freemapper-courseplan, die neueste zuerst. Das Format folgt [Keep a Changelog](https://keepachangelog.com/de/1.1.0/).

## [Unveröffentlicht]

### Geändert

- Die READMEs verlinken die freemapper-Konten auf Instagram und Facebook.
- Die README hat einen Badge, um das Projekt über GitHub Sponsors oder Ko-fi zu unterstützen.
- Englisch steht vorn: `README.md`, `CHANGELOG.md` und die übrigen Dokumente sind englisch, Deutsch steht in `X.de.md`.
- freemapper-core v0.59.0 (vorher: v0.55.0). Er kennt NZTM2000 (EPSG:2193), das Gitter Neuseelands.

### Behoben

- Die Seite des Editors begrenzt die Zahl offener Verbindungen und die Zeit, in der eine Anfrage ihre Kopfzeilen schicken muss.
- Unter Windows versuchen `update` und `update --rollback` es erneut, wenn ein anderes Programm, etwa ein Virenscanner, die Datei noch festhält.

## [0.37.0] - 2026-12-25

### Hinzugefügt

- Der Editor zeichnet Gabelbahnen und bearbeitet sie (ADR 0140). Eine Gabelbahn erscheint als gerade Linien entlang der Kanten ihres Graphen. Ihre Eigenschaften zeigen ein Fenster Gabelungen und Schleifen: ein Eintrag je Gabelung oder Schleife mit den Posten jedes Zweigs, ein Feld und eine Schaltfläche Ändern je Zweig, eine Schaltfläche Entfernen je Eintrag und ein Formular, das an einer Stelle der Bahn eine Gabelung oder Schleife anlegt. Dasselbe Formular steht unter der Postenliste einer Einzelbahn. Jede Schaltfläche führt `add_fork`, `add_loop`, `set_branch` oder `remove_split` aus, ist ein Rückgängig-Schritt und zeigt den Satz einer Ablehnung. Eine Gabelbahn hat im Editor keine Strecken, Knickpunkte, Lücken, Nummern, keinen Bahnmodus und keine Druckvorschau.

## [0.36.0] - 2026-12-25

### Hinzugefügt

- Gabelungen und Schleifen lassen sich anlegen und ändern (ADR 0139): `course fork add|set|remove` und `course loop add` auf der Kommandozeile, `add_fork`, `add_loop`, `set_branch` und `remove_split` im MCP-Server. `list courses` und `list_courses` zeigen sie mit Nummer und den Posten ihrer Zweige (`forks`). Aus einer Einzelbahn wird mit der ersten Gabelung eine Gabelbahn, und mit der letzten entfernten wieder eine Einzelbahn; Knickpunkte, Lücken und Nummernplätze ihrer Posten bleiben beim Umwandeln nicht erhalten, was die Antwort sagt. freemapper-core prüft jeden Graphen, bevor er bleibt; eine Form, die kein Purple-Pen-Beispiel bestätigt, wird mit ihrem Grund abgelehnt. Der Editor zeichnet Gabelungen noch nicht.
- `export --ppen` schreibt Gabelbahnen in eine neue Datei und in die verknüpfte Datei; dort bleiben Strecken, Kreislücken und Postendaten der Posten, die bleiben. Ein Export ohne Änderung gibt die Datei zurück. `sync` gleicht den Graphen als einen Wert ab: Hat nur eine Seite ihn geändert, gilt diese, haben ihn beide geändert, ist es ein Konflikt. Eine so geschriebene Datei wurde noch nicht in Purple Pen geöffnet.

### Geändert

- freemapper-core v0.55.0. `print` und der IOF-XML-Export lassen Gabelbahnen weiter aus und nennen sie in einem Hinweis.

## [0.35.0] - 2026-12-24

### Hinzugefügt

- Bahnen mit Gabelungen und Schleifen aus Purple Pen (Staffeln, Schmetterlinge) kommen jetzt an, statt übersprungen zu werden. Das Projekt behält den Graphen und die Zahl der Varianten (`list courses`, MCP `list_courses`: `kind` `forked`, `variations`, `splits`) und bearbeitet ihn nicht (ADR 0138). `export` auf die verknüpfte Datei und `sync` lassen die Bahn in der Datei, wie sie ist. In eine neue Datei und in `print` geht sie nicht; ein Hinweis nennt sie. Das Schreiben des Graphen und das Bearbeiten von Gabelungen folgen im nächsten Schritt von M4.

### Geändert

- freemapper-core v0.54.0.

### Behoben

- Der erste `sync` eines Projekts mit einer Purple-Pen-Datei meldet keinen Konflikt mehr bei `event/description-language` (oder `event/description-standard`), wenn das Projekt beides nicht setzt. Auf der Projektseite stand ein erfundenes `en` und 2018 gegen die Werte der Datei. Der Wert der Datei bleibt.
- freemapper-print zeichnet eine Teilabflaggung seit 0.20.0; AGENTS.md und das Handbuch sagten das Gegenteil.

## [0.34.0] - 2026-12-23

### Hinzugefügt

- Der Purple-Pen-Export schreibt eine Kartenausgabe vor dem Start jetzt auch in eine neue Datei. Bisher schrieb er sie nur in eine Datei, die sie schon hatte. Der Ort der Kartenausgabe in der Strecke (Anfang, Mitte oder Ende) bleibt aus einer Purple-Pen-Datei erhalten, steht als `issue_at` in der Projektdatei und wird von `sync` abgeglichen. Eine Kartenausgabe direkt nach dem Start kommt weiter nur in eine Datei, die sie hat (ADR 0137).

## [0.33.1] - 2026-12-19

### Behoben

- Die Kartenebene im Erscheinungsbild ist auf 0 bis 1000 begrenzt. `event appearance --layer`, `set_appearance` und die Projektdatei lehnen andere Werte ab; ein Wert außerhalb des Bereichs in einer Purple-Pen-Datei wird beim Import weggelassen und gemeldet (ADR 0136).
- Im Formular des Erscheinungsbilds meldet ein Purpur mit nur einem bis drei der vier Werte jetzt einen Fehler, statt ignoriert zu werden. Ein Klick auf Anwenden ohne Änderung sagt, dass nichts zu ändern ist. Ein gesetzter Wert geht mit "Nicht gesetzt" zurück; dafür gibt es `--unset NAME` und den Parameter `unset` von `set_appearance`.

## [0.33.0] - 2026-12-19

### Hinzugefügt

- Das Erscheinungsbild einer Veranstaltung: Kreisgröße, Linienbreite, Mittelpunkt, Größe, Stärke, Schrift und Umrandung der Nummern, die automatische Streckenlücke, die Skalierung der Symbolgrößen, wie das Purpur auf die Karte trifft, das Purpur selbst, die Farbe des Beschreibungsblatts und die OCAD-Überdruckfarben. Du setzt sie mit `event appearance`, dem Werkzeug `set_appearance` oder im Editor; `event_info` zeigt sie als `appearance`. Sie kommen aus einem Purple-Pen-Event, gehen zurück hinein und werden bei `sync` zusammengeführt, jeder Wert für sich (ADR 0136). Ein Projekt, das eine frühere Version mit einer Datei verknüpft hat, übernimmt die Werte der Datei beim ersten `export` auf diese Datei oder bei `sync`. Ein Wert, den das Projekt entfernt, bleibt in der Datei. Purple Pen wendet sie an; die Vorschau des Editors und freemapper-print zeichnen sie nicht.

### Behoben

- Die Warnung von `print` zu Rechtecken und Ellipsen nennt keine Version mehr, die freemapper-print nicht bestätigt hat. Sie sagt, dass das installierte Druckprogramm sie nicht zeichnet und dass freemapper-print noch nicht gesagt hat, ab welcher Version es das tut (ADR 0133).

## [0.32.0] - 2026-12-19

### Hinzugefügt

- Lochzangen und Kontrollkarte. Ein normaler Posten hat eine Lochzange, ein quadratisches Raster aus 1 bis 32 mal 1 bis 32 Punkten, und die Veranstaltung eine Kontrollkarte mit Zeilen und Spalten (1 bis 16) und der Richtung der Nummerierung; ein Wert, der nie gesetzt wurde, bleibt leer. Gesetzt werden sie mit `control punch` und `event punch-card`, den Werkzeugen `set_punch_pattern` und `set_punch_card` und dem Editor. Sie kommen aus einem Purple-Pen-Event, gehen dorthin zurück und werden bei `sync` je für sich abgeglichen (ADR 0135). Ein Projekt, das eine frühere Version mit einer Datei verknüpft hat, übernimmt die Lochzangen und die Karte der Datei beim ersten `export` auf diese Datei oder bei `sync`, damit das Schreiben sie nicht löscht. `print` zeichnet sie nicht.
- `check` gibt den Hinweis `wkb2026.audit.missing_punch` für einen Posten auf einer Bahn ohne Lochzange, wenn ein anderer Posten eine hat.
- `list_controls` zeigt die Lochzange als `punch`, `event_info` die Karte als `punch_card`.

## [0.31.0] - 2026-12-19

### Hinzugefügt

- Texte im Beschreibungsblatt. Ein Posten, ein Start und ein Ziel haben einen eigenen Text (er ersetzt die Symbole in der Reihe) und je eine Zeile über und unter der Reihe. Ein Besuch eines Postens in einer Bahn hat die beiden Zeilen für diese Bahn. Gesetzt werden sie mit `control text`, `special text-lines` und `course text`, den Werkzeugen `set_control_text`, `set_special_text_lines` und `set_visit_text` und den Eigenschaften des Editors. Sie kommen aus einem Purple-Pen-Event, gehen dorthin zurück und werden bei `sync` je für sich abgeglichen (ADR 0134).
- Die Veranstaltung hält den Beschreibungsstandard (2004 oder 2018), die Sprache der Beschreibungen und eigene Texte für Symbole je Sprache, mit Mehrzahl, Geschlecht und Fall. `event descriptions` und `event symbol-text`, die Werkzeuge `set_description_settings` und `set_symbol_text` und der Block "Beschreibungen" des Editors setzen sie. Eine neue Purple-Pen-Datei wird in diesem Standard und dieser Sprache geschrieben, und bei 2004 nennt der Export jedes Symbol, das 2004 nicht kennt.
- `list_controls`, `list_specials`, `list_courses` und `event_info` zeigen die Texte und Einstellungen.

### Geändert

- Ein Projekt, das vor dieser Version mit einer `.ppen` verknüpft wurde, übernimmt die Texte der Datei beim ersten `export` darauf oder `sync` mit je einem Hinweis und hält das als `sources.ppen_extras = 1` fest. Bis dahin bleiben die Texte der Datei, wie sie sind; danach entfernt ein Text, den du löschst, ihn auch aus der Datei. Purple Pens Stempelmuster und Stempelkarte bleiben unberührt.
- Die Größengrenzen des Editors steigen etwas für die neuen Felder.

## [0.30.0] - 2026-12-18

### Hinzugefügt

- Rechtecke und Ellipsen sind Sonderobjekte. `special add --kind rectangle|ellipse --from X,Y --to X,Y` (Werkzeug `add_special`, das Menü zum Hinzufügen im Editor) zeichnet eines zwischen zwei Ecken, ohne Füllung. Beide haben das Aussehen einer Linie (`special line-style`, Werkzeug `set_line_appearance`, der Block „Aussehen“ im Editor), und ein Rechteck hat einen Eckenradius von 0 bis 50 mm (`--corner-radius`, `corner_radius_mm`). Sie kommen aus einem Purple-Pen-Event, gehen dorthin zurück und werden von `sync` abgeglichen. Keines lässt sich drehen, und `event transform --rotate` lehnt eine Veranstaltung mit einem davon ab, wie bei einem Bild. Beim Strecken wandern die Ecken, Linienbreite und Radius bleiben. `print` warnt, wenn das installierte freemapper-print älter als 0.21.0 ist und eine Bahn eines davon enthält, weil ältere Versionen es nicht zeichnen (ADR 0133).

### Geändert

- freemapper-core v0.47.1 ersetzt v0.46.0.

## [0.29.0] - 2026-12-18

### Geändert

- Der Editor und die Startseite haben das neue Aussehen der Programmfamilie, wie freemapper-print: flache Farben, das Orange der Postenschirme für die Auswahl und die eine Hauptaktion, ein Piktogramm vor jeder Zeile im Baum und vor jedem Befund, eine dunkle Titelleiste, hell und dunkel. Die Karte bleibt auch im dunklen Modus hell. Lila ist nur noch der Bahnaufdruck auf der Karte; Markierungen auf der Karte sind blau (ADR 0132). In schmalen Fenstern (bis 800 px) steht alles in einer Spalte, ohne dass die Eigenschaften die Karte überdecken, und die Statusleiste bricht um, statt Felder abzuschneiden. Das Menü kommt beim Durchgehen mit der Tabulatortaste vor den Spalten. Knöpfe sind mindestens 24 px hoch, und die Schrift folgt der im Browser eingestellten Schriftgröße.
- Die Bilder des Handbuchs zeigen den Editor im neuen Aussehen; die Bildunterschriften nennen die jetzt sichtbaren Befunde und Menüeinträge.

## [0.28.1] - 2026-12-17

Version 0.28.0 wurde nicht veröffentlicht. Ihre Änderungen stehen unten und sind in 0.28.1 enthalten.

### Geändert

- Die Kartenausgabe gehört zum Start einer Bahn, davor (wie in Purple Pen) oder direkt danach. `course issue` nimmt `--before-start` oder `--after-start` statt `--from-start`, das MCP-Werkzeug `set_map_issue` `before_start` oder `after_start`, und der Editor bietet beides auf der Strecke vom Start an. Weiter hinten lässt sich keine neue anlegen; eine in einer älteren Projektdatei wird weiter geladen und kann entfernt werden (ADR 0131).

### Behoben

- Beim Import oder Sync einer Purple-Pen-Bahn, die mit einer Kartenausgabe beginnt, bleibt ihr Start erhalten. Bisher wurde die Kartenausgabe zum Start und der echte Start zu einer Kartenausgabe in der Bahn. Ein so importiertes Projekt wird nicht von selbst repariert: Importiere die `.ppen` erneut.

## [0.28.0] - 2026-12-16

### Hinzugefügt

- `event transform` verschiebt, skaliert und dreht alle Positionen einer Veranstaltung auf einmal: Posten, Start und Ziel, Sonderobjekte, Knickpunkte, Druckbereiche und abgelehnte Standorte (`--move DX,DY`, `--scale F`, `--rotate GRAD`, `--pivot X,Y`, `--dry-run`). Kreislücken und die Richtung der Postennummern drehen mit, Streckenlücken und Textgrößen folgen einem Skalieren. Ein Ergebnis außerhalb der Karte ändert nichts. Das MCP-Werkzeug heißt `transform_event`, und der Editor hat „Veranstaltung verschieben…“ im Menü Veranstaltung, mit Vorschau und einem Rückgängig-Schritt (ADR 0127).
- `event set-map` (MCP `set_event_map`) lässt eine Veranstaltung auf eine andere Kartendatei gleichen Maßstabs zeigen. Es wird abgelehnt, wenn der Maßstab abweicht oder ein Posten oder Sonderobjekt außerhalb der neuen Karte läge (ADR 0128).
- Kartenwechsel und Kartenausgabe sind jetzt Punkte einer Bahn (`course exchange`, `course issue`, MCP `set_map_exchange` und `set_map_issue`, „Kartenwechsel auf dieser Strecke“ im Editor). Ein Kartenwechsel ist ein eigener Punkt oder ein normaler Posten, der zugleich Kartenwechsel ist, und er kann die Karte wenden. Import und Export der `.ppen` übertragen sie, `sync` gleicht sie ab, und die Strecken auf beiden Seiten behalten ihre Lücken. Vorher wurde ein Kartenwechsel zum Knickpunkt einer Strecke, und Lücken und Kartenwende gingen verloren. IOF XML lässt beide weg. Eine Kartenausgabe schreibt das Programm nur in eine Purple-Pen-Datei, die sie schon hat; jeder andere Export lässt sie mit einem Hinweis weg (ADR 0129).
- Die Ebenenfolge der Sonderobjekte: `special order ID --front|--back|--to N` und das MCP-Werkzeug `order_special` legen fest, welches Objekt oben liegt. Die Reihenfolge ist die Listenreihenfolge, wie in einer Purple-Pen-Datei; der Export in die `.ppen` schreibt sie, und `sync` gleicht eine Umordnung von beiden Seiten ab (Konfliktschlüssel `special/order`). Im Editor wählt Umschalt plus Klick mehrere Sonderobjekte; Verschieben und Löschen der Auswahl ist je ein Rückgängig-Schritt. Ein einzelnes Objekt hat die Knöpfe „Nach vorn“ und „Nach hinten“ (ADR 0130).

### Geändert

- Ein Kartenwechsel aus einer `.ppen` ist kein Knickpunkt mehr, deshalb entfallen die drei Importhinweise dazu. Ein altes Projekt mit einem solchen Knickpunkt behält ihn.

## [0.27.0] - 2026-12-16

### Hinzugefügt

- Die Spalte der Postenbeschreibung, die bei einer Score-Bahn die Punkte zeigt, ist jetzt einstellbar: `score course set --column a|b|h|none`, das MCP-Werkzeug `set_score_course_details` mit `score_column` und eine Liste im Score-Panel des Editors. Sie geht an Purple Pen und freemapper-print und kommt mit `import` und `sync` zurück (ADR 0126).
- `AGENTS.md` beschreibt einen Ablauf von der Karte bis zu den PDFs (Karte, `init`, Bahnen, `check`, `print`, Austausch) und verweist auf die anderen beiden Programme. Zwei neue Tests halten das wahr: Jedes MCP-Werkzeug und jeder CLI-Befehl muss darin vorkommen (ADR 0125).
- `print` warnt, wenn das installierte freemapper-print zu alt ist, um etwas zu zeichnen, das deine Bahnen benutzen: eine erste Postennummer ungleich 1 (ab 0.19.0), die Punkte einer Score-Bahn oder eine teilweise markierte Strecke (ab 0.20.0). Die Warnung nennt beide Versionen; die PDFs entstehen trotzdem (ADR 0124).
- `check` nennt auch die Bahnen, die in einem Maßstab drucken, für den das Layout von freemapper-print kein Blatt hat, in der Gruppe „Druck“ (CLI) oder im Feld `print` (MCP, `--json`). Die Hinweise sind keine Befunde: Sie ändern weder die Zähler noch den Exitcode (ADR 0123).
- `print` nennt Punkte, die außerhalb der Karte liegen, etwa nachdem die Karte in freemapper beschnitten wurde, in einer Warnung mit ihren Codes; die PDFs entstehen trotzdem (ADR 0122).
- Ein Schritt von der Karte zu den PDFs: `init --print` (mit `--ppen`, `--print-bin`, `--open`) und das MCP-Werkzeug `init_event` mit `ppen` und `print` legen ein Event an und drucken es in einem Aufruf über freemapper-print. Ein Event ohne Einzel- oder Score-Bahn ist kein Fehler: Das Projekt ist geschrieben, und die Antwort sagt, dass es noch nichts zu drucken gibt (ADR 0121).
- `import` und `sync` lesen Score-Bahnen aus einem Purple-Pen-Event. Eine Änderung in Purple Pen (Posten hinzugefügt, entfernt oder umsortiert, Bahn neu oder gelöscht) kommt jetzt im Projekt an und wird nicht mehr überschrieben. Zeitlimit, Abzug und Pflichtverbindungen stehen nicht in einer `.ppen` und bleiben, wie sie sind; eine neu gelesene Bahn bekommt ein Zeitlimit von 45 Minuten, ein Hinweis bittet dich, das richtige zu setzen. Punkte, die vom Wert des Codes abweichen, entfallen mit Hinweis (ADR 0120).

### Geändert

- Core 0.46.0: Der Pin rückt auf. Der `.ppen`-Export nennt die Punktespalte der Score-Bahnen (A, der Standard von print) und behält eine, die eine Basisdatei enthält. Die Druckvorschau im Editor zeichnet eine teilweise geflaggte Strecke noch ganz, während print den geflaggten Teil jetzt gestrichelt zeichnet (ADR 0119).
- `print` gibt Score-Bahnen jetzt auch an freemapper-print. Print zeichnet die Posten ohne Strecken und mit dem Code als Nummer; den Wert eines Postens zeigt es noch nicht. Eine Score-Bahn hat keinen eigenen Druckmaßstab: Schneidet das Blatt sie ab, setze ihn mit `course set --print-scale` (ADR 0118).

## [0.26.0] - 2026-12-15

### Hinzugefügt

- Der Purple-Pen-Export schreibt Score-Bahnen: Start, Posten mit ihren Werten als `points`, Ziel. Für Zeitlimit, Abzug und Pflichtverbindungen hat Purple Pen keinen Platz; sie bleiben im Projekt, und ein Hinweis sagt das. Braucht freemapper-core 0.44.0. `print` lässt Score-Bahnen weiter aus der Datei für freemapper-print heraus (ADR 0118).

### Dokumentiert

- ADR 0117 hält fest, dass das Kursmodell von core das gemeinsame Modell mit freemapper-print ist und die `.ppen`-Datei der Träger bleibt. Ein Test (`suite_loss_audit`) vergleicht die Ereignisse vor und nach dem Export und listet jede Lücke mit ihrem Verantwortlichen.

## [0.25.1] - 2026-12-15

### Behoben

- Auf Windows lief `check` bei Karten mit mehreren Sonderobjekten in einen Stapelüberlauf des Hauptthreads. Das Programm arbeitet jetzt in einem Thread mit 16 MiB Stapel.

## [0.25.0] - 2026-12-15

### Hinzugefügt

- Fünf weitere Arten von Sonderobjekten: Passermarke, optionale Querung, vorübergehende Baustelle, Bild und Beschreibungsfläche (ADR 0116). Sie kommen aus einem Purple-Pen-Event, lassen sich im Editor, mit `special add` und mit `add_special` anlegen, verschieben und werden in die `.ppen` zurückgeschrieben. Ein Bild kommt nur aus einer Datei (`--file`, `file`, Dateiwahl im Editor). Ein Bild und eine Beschreibungsfläche lassen sich nicht drehen, eine Passermarke nicht strecken. Ohne Kennung zählt jede Art für sich (`REGMARK1`, `OPTCROSS1`, `TEMPCON1`, `IMAGE1`, `DESCRIPTIONS1`).
- Ein Text behält Schrift, Fett, Kursiv, Box und Farbe; eine Linie behält Art (einfach, doppelt, gestrichelt), Farbe, Breite, Abstand und Strich. Neue Befehle `special text-style` und `special line-style`, neue Werkzeuge `set_text_style` und `set_line_appearance` und ein Block „Aussehen“ in den Eigenschaften des Editors.
- Der Editor zeichnet die neuen Arten, Texte mit Schrift und Farbe und Linien mit Art und Breite.
- Die Druckvorschau des Editors macht die Karte unter einer Weißfläche weiß.

### Geändert

- Ein Text, den du anlegst oder änderst, kommt jetzt in die `.ppen`. Ein neuer Text hat keine Box; der Export schätzt eine und nennt den Text in einem Hinweis.
- Eine Linie ohne Aussehen bekommt weiter Purple Pens Standard. Eine Linie mit Aussehen behält es in der Datei.
- Der Import meldet die Beschreibungsfläche nicht mehr als übergangen.
- Alle `freemapper-*`-Abhängigkeiten stehen jetzt auf core v0.42.0.

### Behoben

- Ein Text oder eine Linie, die auf das Standardaussehen von Purple Pen zurückgesetzt wurde, erreicht jetzt auch eine verknüpfte `.ppen`, die ein anderes Aussehen hat; vorher behielt die Datei ihr altes.
- Ein Bild in einer `.ppen`, dessen Bytes nicht dem genannten Format entsprechen, entfällt beim Import mit einem Hinweis. Die temporäre Datei für ein hochgeladenes Bild im Editor bekommt jetzt einen zufälligen Namen und die Rechte 0600 und folgt nie einem symbolischen Link.
- Ein Probelauf von `remove_unused_controls` oder `renumber_controls` über MCP schreibt die Projektdatei nicht mehr neu. Der Seitentest für `runOp`-Aufrufe im Editor liest jetzt einfache Anführungszeichen, Template-Strings und über mehrere Zeilen verteilte Aufrufe, überspringt Kommentare und nennt die Aufrufe, deren Toolname eine Variable ist. Nach einer abgelehnten Rücknahme im Score-Panel bleibt der Fokus, wo er war.

## [0.24.0] - 2026-12-14

### Hinzugefügt

- `--json` für jeden Befehl, zu dem es ein MCP-Werkzeug gibt (ADR 0115). Es gibt die Antwort des gleichnamigen Werkzeugs aus, mit `"ok": true`. Zuletzt fehlte es bei `info`, `check`, `init`, `export`, `import`, `print`, `update --check` und den Befehlen `control`, `special`, `class`, `course`, `finding` und `event`. Die Textausgabe bleibt, wie sie war. Nur `edit`, `start` und `mcp` kennen kein `--json`, weil sie Server sind.
- Jeder Befehl nennt seine Exit-Codes in `--help`, zum Beispiel 1 für eine abgelehnte Änderung und 10 bei `update --check`, wenn eine neuere Version da ist.
- Das Score-Fenster des Editors legt eine Pflichtverbindung zwischen zwei Posten der Bahn an und listet die abgelehnten Stellen, jede mit einer Schaltfläche „Zurücknehmen“ (`add_score_link`, `unreject_site`).
- Paritätstests vergleichen die MCP-Werkzeuge, die CLI-Befehle und die Operationen der Editor-Seite. Ein Werkzeug, ein Befehl oder eine Operation, die es nur auf einer Seite gibt, lässt den Test scheitern, bis eine Tabelle den Grund nennt.

### Geändert

- Das MCP-Werkzeug `check` hat den Parameter `all`. Ohne `all: true` lässt es `accepted`, `unmatched` und die übersprungenen Regeln weg, wie `check` ohne `--all`; die Zahlen bleiben. Mit `all: true` kommt die volle Antwort wie bisher.
- Die Änderungsbefehle lehnen eine Projektdatei, die sich seit dem Lesen geändert hat, mit dem Wortlaut des MCP-Werkzeugs ab: „hat sich auf der Platte geändert, nachdem es gelesen wurde. Es wurde nichts geschrieben. Lies das Projekt neu und wiederhole die Änderung“.
- `course gap --no-same-scale` liest die Karte, wie es das MCP-Werkzeug tut. Eine Karte, die sich nicht lesen lässt, lehnt den Befehl ab.

## [0.23.0] - 2026-12-14

### Hinzugefügt

- Vier Bearbeitungswerkzeuge (ADR 0114). `course duplicate VON NACH` kopiert eine Bahn unter neuem Namen, mit Knicken, Abflaggung, Lücken und Bahndaten, aber ohne Kategorien und akzeptierte Befunde. `control prune [--dry-run]` entfernt die Posten, die keine Bahn nutzt. `control renumber [--start N] [--keep-invertible] [--dry-run]` nummeriert die Posten in der Reihenfolge, in der die Einzelbahnen sie besuchen, und überspringt Codes, die gedreht als andere Zahl gelesen werden. `control move --course NAME [--new-code CODE]` verschiebt einen gemeinsamen Posten nur für eine Bahn: die Bahn bekommt einen neuen Posten, die anderen Bahnen behalten den alten. Die MCP-Werkzeuge heißen `duplicate_course`, `remove_unused_controls` und `renumber_controls` (70 Werkzeuge). Der Editor hat „Bahn duplizieren“ in den Bahneigenschaften, „Unbenutzte Posten entfernen…“ und „Posten nummerieren…“ im Menü „Veranstaltung“ (beide zeigen die Änderungen vor dem Ausführen) und eine Rückfrage, wenn du einen Posten ziehst, den mehrere Bahnen besuchen.
- Coderegeln. Ein Code mit Leerraum darin wird abgelehnt. Ein Code mit mehr als 3 Zeichen, mit führender Null oder einer, der gedreht als andere Zahl gelesen wird, wird angenommen und als Warnung gemeldet (`warnings` bei `add_control` und `set_control_code`, eine Zeile bei `control add` und `control code` und die Statusleiste des Editors). Codes, die schon in einer Datei stehen, werden nicht geprüft.
- `control code --swap` und `swap` bei `set_control_code` tauschen die Codes zweier Posten, wenn der neue Code vergeben ist. Ohne diese Angabe sagt die Fehlermeldung das. Der Editor fragt „Codes tauschen?“.

### Geändert

- `move_control` antwortet mit `code`, `split`, `cleared_legs` und `dropped_acceptances` und nimmt `course` und `new_code`.

## [0.22.0] - 2026-12-11

### Hinzugefügt

- `check` führt die Prüfungen aus, die Purple Pen unter „Event Audit“ zusammenfasst (ADR 0112). Es warnt, wenn eine Bahn einen Posten zweimal hintereinander anläuft oder eine Score-Bahn einen Code doppelt aufführt. Einen Hinweis gibt es für eine Strecke, die zwei Bahnen in entgegengesetzter Richtung laufen, für einen Posten auf keiner Bahn, für eine leere Spalte D oder E der Postenbeschreibung, für eine Bahn ohne Steigung und für zwei Posten mit demselben Symbol in Spalte D, die höchstens 100,5 m auseinander stehen. Bestehende Veranstaltungen bekommen dadurch neue Hinweise; die gewollten hält `finding accept` fest.
- Vier Berichte über die Bahnen: `report courses` (Bahnübersicht), `report cross-reference` (Posten-Kreuzliste), `report leg-lengths` (Streckenlängen mit kürzester, längster und mittlerer Strecke) und `report load` (Belastung von Posten und Strecken), jeweils auch mit `--json`. Die MCP-Werkzeuge heißen `report_courses`, `report_cross_reference`, `report_leg_lengths` und `report_load` (67 Werkzeuge). Bahnen mit ausgeblendeter Auswertung fehlen darin.
- Der Editor hat die Schaltfläche „Berichte“. Sie öffnet ein Fenster mit je einem Reiter für die vier Berichte.

## [0.21.0] - 2026-12-11

### Hinzugefügt

- Bahndaten: Zweittitel, Längenangabe (ersetzt die gemessene Länge), Teilnehmerzahl, „Auswertung ausblenden“ und erste Postennummer. Du setzt sie im Editor im Abschnitt „Bahndaten“, mit `course set` (`--secondary-title`, `--length`, `--load`, `--hide-from-reports`, `--first-number` und die Gegenschalter; neu mit `--json`) oder mit dem MCP-Werkzeug `set_course_details`. `check` und `score` rechnen weiter mit der gemessenen Länge. Eine Score-Bahn nimmt keine Längenangabe und keine erste Postennummer (ADR 0111).
- Teilabflaggung einer Strecke: Anfang, Ende oder Mitte an einem ihrer Knickpunkte, im Editor mit der Auswahl „Abflaggung“ (sie ersetzt das Kästchen „Abgeflaggt“), mit `course leg --flag beginning|end|middle --flag-bend N` und `--no-flag` oder mit `flag` und `flag_bend` in `set_leg`. Der Editor zeichnet sie als breites, durchscheinendes Band mit den Buchstaben B, E oder M. Beim Drucken und im IOF-XML erscheint sie nicht.
- Der Purple-Pen-Import übernimmt die Bahndaten und die Teilabflaggung, der Export schreibt sie, und `sync` gleicht sie ab. Der Importhinweis zum Untertitel einer Bahn entfällt.

### Geändert

- freemapper-core wechselt auf v0.41.1 und serde auf 1.0.230, weil serde 1.0.229 zurückgezogen wurde. Mit der neuen Fassung wachsen die Bahnsymbole in einem freien Maßstab innerhalb des Bereichs der Kartenart mit, etwa im Sprint 1:2000 auf das Doppelte.
- `info`, `list courses`, `event_info`, der Editor und `Length` im IOF-XML zeigen die Längenangabe, wenn eine gesetzt ist; `info` nennt die gemessene Länge daneben. `list_courses` und `event_info` geben außerdem `measured_length_m` und je Strecke `taped`, `flag` und `flag_bend` zurück.
- Gibt `course leg` oder `set_leg` weder die ganze noch eine Teilabflaggung an, bleibt eine Teilabflaggung erhalten, solange ihr Knickpunkt unter den neuen Knickpunkten ist.

### Behoben

- Seit 0.20.0 konnten Export und `sync` bei einem Projekt, das mit 0.19.0 oder älter mit einer `.ppen` verknüpft wurde, die Kreis- und Streckenlücken aus der Datei löschen. Ein Projekt ohne eine einzige Lücke übernimmt jetzt beim ersten Export oder `sync` die Lücken der Datei und nennt sie in einem Hinweis; dasselbe gilt für Bahndaten und Teilabflaggungen. Der neue Schlüssel `sources.ppen_course_data` in der Projektdatei merkt sich, dass das geschehen ist, auch für die Lücken, und danach zählt eine fehlende Angabe als gelöscht. Hast du in 0.20.0 alle Lücken eines Projekts entfernt und die `.ppen` noch nicht geschrieben, kommen sie einmal mit Hinweis zurück; entferne sie dann noch einmal. Ein Projekt, das noch eine eigene Lücke hat, behält nur seine, und ein Hinweis nennt die Lücken, die das Schreiben aus der Datei entfernt. Hat 0.20.0 die Datei schon ohne Lücken geschrieben, hilft nur eine ältere Kopie der `.ppen`: lege sie zurück und starte `export` oder `sync` (ADR 0111).
- Seit 0.19.0 konnten Export und `sync` bei einem Projekt, das mit 0.18.1 oder älter mit einer `.ppen` verknüpft wurde, die Texte der Spalte F und die Beschreibungen von Start und Ziel aus der Datei löschen. Der Export meldete das nicht. Ein Projekt, das nichts davon enthält, übernimmt sie jetzt beim ersten Export oder `sync` aus der Datei und nennt jeden in einem Hinweis. Hast du in 0.19.0 oder 0.20.0 alle entfernt und die `.ppen` seitdem nicht geschrieben, kommen sie einmal mit Hinweis zurück; entferne sie dann noch einmal. Dasselbe gilt für alles, was du nach dem Update, aber vor dem ersten Export oder `sync` entfernst. Ein Projekt mit irgendeinem Text in Spalte F oder irgendeiner Beschreibung von Start oder Ziel behält nur seine eigenen, und Hinweise nennen, was das Schreiben aus der Datei entfernt. Hat 0.19.0 oder 0.20.0 die Datei schon ohne sie geschrieben, hilft nur eine ältere Kopie der `.ppen` (ADR 0111).

### Grenzen

- Eine erste Postennummer ungleich 1 erscheint auf der Karte erst mit freemapper-print ab 0.19.0. Die Postenbeschreibung zählt in jeder bisherigen Version von freemapper-print ab 1, auch in 0.19.0. Eine Teilabflaggung zeichnet freemapper-print nicht.

## [0.20.0] - 2026-12-07

### Hinzugefügt

- Lücken in Kreisen und Strecken gehören jetzt zum Projekt. Der Purple-Pen-Import übernimmt sie, der Export schreibt sie, und `sync` gleicht sie ab, die Lücken eines Kreises je Posten und Bahn, die einer Strecke je Postenpaar. `freemapper-courseplan course gap` setzt sie (`--control N`, `--finish`, `--leg-after N` oder `--leg-from-start`, dazu `--range A,B` oder `--clear`; Kreislücken gehen an alle anderen Bahnen im selben Druckmaßstab und an jeden Besuch des Postens, wie Purple Pen sie teilt; `--no-same-scale` oder `same_scale: false` ändert nur die genannte Bahn). Dafür gibt es die MCP-Werkzeuge `set_circle_gaps` und `set_leg_gaps` (59 Werkzeuge). Im Editor zeigt der gewählte Posten Griffe an den Enden seiner Kreislücken und die gewählte Strecke Griffe entlang der Linie; „Lücke hinzufügen“ legt eine neue an, ziehen ändert sie, Entf löscht sie. Der Editor und die Druckvorschau zeichnen die Lücken. Lücken, die Purple Pen selbst berechnet, speichert das Programm nicht. Lücken einer Strecke über einen Kartenwechsel hinweg entfallen beim Import mit einem Hinweis; sie bleiben in der `.ppen`, solange das Projekt die Strecke nicht anfasst (ADR 0108).
- Vier weitere Arten von Sonderobjekten: Begrenzung, Linie, Weißfläche und Text. Der Purple-Pen-Import übernimmt sie (eine Weißfläche mit mehreren Ringen wird zu einem Objekt je Ring), der Export schreibt Begrenzungen, Linien und Weißflächen, und `sync` gleicht ihre Form ab, bei einem Text auch Inhalt und Größe (`special/<id>/text`). Du legst sie mit `special add --kind boundary|line|white-out|text` an (`--point X,Y` je Punkt; ein Text nimmt `--at`, `--text` und `--size-mm`), änderst einen Text mit `special text` und dem MCP-Werkzeug `set_special_text` und zeichnest sie im Editor (Zeichen B, L, WO, T; der Text kommt aus Feldern im Eigenschaftenfeld). `check` ändert sich nicht. Der Importhinweis „Sonderobjekt übersprungen“ entfällt (ADR 0109).
- Verschieben, Drehen und Strecken für jedes Sonderobjekt, auch Start und Ziel: `special move --by DX,DY`, `special rotate --degrees D` und `special stretch --factor F` (oder `--factor-x` und `--factor-y`), jeweils mit `--pivot X,Y` und `--json`, und die MCP-Werkzeuge `move_special`, `rotate_special` und `stretch_special` (63 Werkzeuge). Ohne Drehpunkt gilt die Mitte des umgebenden Rechtecks; ein Objekt aus einem Punkt braucht einen Drehpunkt. Ein Ergebnis außerhalb der Karte wird abgelehnt und ändert nichts. Im Editor ziehst du ein gewähltes Objekt zum Verschieben (Esc bricht ab), und die Eigenschaften haben Felder und Schaltflächen zum Drehen und Strecken um die Mitte. Die Regel „kein Verschieben“ aus ADR 0049 entfällt (ADR 0109).
- Änderungen lehnen eine Position ab, die mehr als 100000 mm vom Ursprung liegt, auch ohne Kartenausdehnung, und ein Sonderobjekt mit mehr als 200000 Punkten ist ungültig. Das Verschieben eines Textes bewegt nur seine Ecke und kommt nicht in die `.ppen` (ADR 0109).

### Geändert

- freemapper-core wechselt auf v0.39.0. Ändert der Export einen Kurs einer vorhandenen `.ppen`, behält der Kurs die erwartete Starterzahl, die Einstellung „in Berichten ausblenden“ und die Nummer des ersten Postens aus der Datei (ADR 0110).

### Sicherheit

- `serde_json` 1.0.157 behebt RUSTSEC-2026-0649. Das Programm nutzt den betroffenen `RawValue` nicht. Die Version ist jünger als zwei Wochen; Sicherheitskorrekturen sind von dieser Regel ausgenommen (ADR 0110).
- `pin-project-lite` wechselt von 0.2.17 auf 0.2.19, weil alle Versionen von 0.2.14 bis 0.2.18 zurückgezogen sind und `cargo deny` zurückgezogene Versionen ablehnt (ADR 0110).

### Grenzen

- Ein Text, der im Projekt neu oder geändert ist, wird nicht in die `.ppen` geschrieben, weil core noch keinen Text schreiben kann. Die Datei behält den Text, den sie hat, und der Export nennt das Objekt in einem Hinweis. Der Renderer von core ignoriert Weißflächen, deshalb machen Druckvorschau und freemapper-print die Karte nicht weiß. Eine Linie, die du anlegst, bekommt das Standardaussehen von Purple Pen; eine eingelesene Linie behält Farbe und Breite, wenn du ihre Punkte verschiebst. Registrierungsmarke, optionale Querungsstelle, vorläufige Konstruktion, Bild und das Beschreibungs-Sonderobjekt erscheinen beim Import weiterhin nur als Hinweise und bleiben in der Datei unberührt.

## [0.19.0] - 2026-11-30

### Hinzugefügt

- Der Text in Spalte F einer Postenbeschreibung und die Beschreibungen an Start und Ziel gehören jetzt zum Projekt. Der Import aus Purple Pen übernimmt sie, der Export schreibt sie, `sync` gleicht sie ab (Schlüssel `control/<code>/column-text`, `special/<id>/column/<c>` und `special/<id>/column-text`). Setzen lassen sie sich mit `control describe --f-text TEXT` (`--clear-f-text` löscht), mit `special describe`, mit den MCP-Werkzeugen `describe_control` (`f_text`, leerer Text löscht) und `describe_special` (neu, 57 Werkzeuge) und im Editor. Der Text hat höchstens 200 Zeichen; eine Querungsstelle und ein Ziel haben keinen. Ein Start nimmt alle sechs Spalten, ein Ziel nur Spalte C mit den IOF-2024-Ids 16.3, 16.1 und 16.2. Die Hinweise zu beidem beim Import entfallen (Entscheidung 0107).
- Das Programm ohne Befehl auf einer Konsole zu starten öffnet im Browser eine Startseite, wie bei freemapper: die zuletzt geöffneten Projekte und ein Ordner-Browser für Karten und Projekte; eine Karte bekommt ihre Projektdatei daneben, und der Editor öffnet sich. `freemapper-courseplan start` tut dasselbe von überall (`--no-browser`, `--port`). Skripte ohne Konsole bekommen weiter die Hilfe (ADR 0106).
- Browser-Tests des Editors gegen ein echtes freemapper-print in `tests/e2e/`, gestartet mit `scripts/e2e.sh` (Playwright, nicht Teil von `cargo test` und CI, ADR 0105). Ein erster Lauf fand die leeren Tooltips der Druck-Schaltflächen; sie sind behoben.
- Das Drucken läuft über freemapper-print (ab 0.15.0, bleibt optional): `freemapper-courseplan print PROJEKT` schreibt die Bahnen als Purple-Pen-Datei nach `<Name>.print/event.ppen`, lässt freemapper-print einmal seine Layout-Datei anlegen und danach je Bahn ein PDF nach `<Name>.print/out/` schreiben. Das Layout in `freemapper-print.toml` wird nie überschrieben; `--reset-layout --yes` legt es beiseite und beginnt neu, und ein Druckmaßstab ohne Layout gibt eine Warnung. Das Programm wird über `--print-bin`, `FREEMAPPER_PRINT`, `settings.toml`, den eigenen Ordner und `PATH` gefunden, nie im Karten- oder Projektordner. Das MCP-Werkzeug `print_courses` und die Editor-Schaltflächen „Drucken“ und „Layout bearbeiten“ (Taste Umschalt+P) tun dasselbe; der Layout-Editor ist ein Kindprozess, der mit dem Editor endet, auch bei Strg+C und SIGTERM (ADR 0104).
- Das Handbuch hat einen Abschnitt „Drucken mit freemapper-print“ (ab 0.15.0): Bahnen als Purple-Pen-Datei oder IOF-XML exportieren, mit `init --courses`, `check` und `export` je Bahn ein PDF schreiben, und wie sich beide Dateiarten unterscheiden (Beschreibungskasten, Druckmaßstab, abgeflaggte Strecken). README und AGENTS.md sagen nicht mehr, dass das Drucken fehlt. Der Weg ist mit dem Beispiel `rummelsburg-sprint` durchgespielt.
- Die README zeigt wie freemapper Version, Downloads, Commits und CI als Badges in drei Gruppen. Ein täglicher Workflow zählt die Downloads der Programm-Archive (ohne Prüfsummen und Update-Dateien) und legt das Ergebnis auf dem Branch `badges` ab (wie freemapper, ADR 0177).
- Issues von Nutzern fallen auf: Ein Workflow setzt auf jedes Issue, das nicht vom Eigentümer oder einem Mitarbeiter stammt, das Label `von-nutzer`; zwei Vorlagen (Fehler, Wunsch) fragen Version, Karte und Ablauf ab (ADR 0103).
- Entscheidung 0102 hält fest, was das Ausführen der Tests und der Mutationstests gezeigt hat: wie das Gate `mutants` endet, warum eine Rechnung einen Test braucht, der ihren Wert festlegt, und warum ein Teil des Coverage-Anstiegs ein Messartefakt ist (zwei Testserver werden noch mit einem Kill beendet).
- Zwei Badges in den READMEs: die Zahl der Tests und das Testbudget (15 min). `docs/tests.json` hält beides; `scripts/check.sh tests` zählt die `#[test]` im Quelltext und scheitert bei Abweichung (`tests --fix` schreibt neu), und der Linux-Testlauf in der CI scheitert, wenn er das Budget überschreitet (Entscheidung 0101).
- `scripts/check.sh architecture` scheitert, wenn das Modell-, das Bibliotheks- oder das CLI-Crate gegen die Schichtenfolge von einander abhängt oder ein Crate nutzt, das nur die CLI nutzen darf (Befehlszeile, Server, Netzwerk-Client); das Modell kennt weder die Suite noch XML (Entscheidung 0100).
- CI mutiert die Rust-Zeilen, die ein Branch ändert (`cargo-mutants --in-diff`, Job `mutants`), und scheitert, wenn kein Test einen Mutanten fängt; ein Job `hack` prüft den Workspace mit jedem Feature allein; `scripts/check.sh complexity` scheitert oberhalb der kognitiven Komplexität 54 (`clippy.toml`); `scripts/check.sh sbom` vergleicht `docs/sbom.cdx.json`, die CycloneDX-Liste der CLI-Abhängigkeiten, mit einer frischen (Entscheidung 0099).
- Ein Property-Test mit `proptest` für `ControlCode`: jeder Code übersteht den TOML-Roundtrip (Entscheidung 0099).
- rmcp 3.9.0 statt 3.6.0; die zwei Ausnahmen für die rmcp-Meldungen in `deny.toml` entfallen (ADR 0095, Nachtrag).
- Die READMEs tragen Badges für Zeilenabdeckung, MSRV, ADRs, Zahl der Prüfungen und Lizenz. `scripts/badges.sh` schreibt sie aus den Daten im Repository, und die Prüfung scheitert, wenn sie veralten (Nachtrag zu ADR 0098).
- `scripts/check.sh` bündelt die Gates für die Lizenzzeile, die Rechtschreibung der englischen Doku, interne Links, Geheimnisse in der Historie, ungenutzte Abhängigkeiten, Action-Pins, den ADR-Index, das Changelog-Paar, rustdoc ohne Warnungen, die Zeilenabdeckung und die MSRV (ADR 0098). `lefthook.yml` ruft die schnellen Gates vor dem Commit und `secrets` vor dem Push; jede Rust-Datei trägt die Zeile `// SPDX-License-Identifier: AGPL-3.0-or-later`.
- Die Website <https://freemapper.de> zeigt die Programme der Suite, die Handbücher und die Änderungen; README und Handbuch verweisen auf sie. Nach einem Release stößt der Release-Workflow ihren Neubau an, wenn das Secret `SITE_DISPATCH_TOKEN` gesetzt ist; sonst folgt sie mit ihrem täglichen Bau (ADR 0097).
- freemapper-core auf v0.29.0 angehoben: Schriften liest jetzt `skrifa` statt des nicht mehr gepflegten `ttf-parser`; die Ausnahme in `deny.toml` entfällt (ADR 0096).
- `cargo deny check` prüft Lizenzen, Sicherheitsmeldungen, Quellen und Duplikate der Abhängigkeiten (`deny.toml`, eigener CI-Job, ADR 0095).

### Geändert

- Der Job `check` führt die Tests mit `cargo-nextest` aus, etwa doppelt so schnell, und die Doctests mit `cargo test --doc` (Entscheidung 0099).
- Der Coverage-Job nennt den Messwert in jeder Ausgabe und erkennt auch eine `docs/coverage.json`, die noch nicht versioniert ist; vorher blieb beides unsichtbar.
- `deny.toml` nimmt `RUSTSEC-2026-0543` aus: `chrono` ist nicht mehr gepflegt, kommt aber über rmcp und schemars und ist ohne die beiden nicht zu ersetzen; die Meldung nennt fehlende Pflege, keine Schwachstelle (Nachtrag zu ADR 0095).
- freemapper-core auf v0.29.1 angehoben: Sein Manifest setzt `default-features = false` jetzt am Workspace-Eintrag, damit liest es wieder Cargo vor 1.99. Die MSRV bleibt deshalb 1.88 und wird ab jetzt mit 1.88.0 geprüft (ADR 0098, Nachtrag).
- Die Zeilenabdeckung wird gemessen: 91,0 %. `docs/coverage.json` hält den Messwert, die Schwelle steht bei 89,0 %; ein Lauf darunter scheitert.
- Zwei ADR-Verweise nannten die umbenannte Datei `0062-score-candidates.md`, und das Changelog verlinkte das entfernte Beispiel `luebeck-sprint.ppen`; beide nennen jetzt das Richtige, das Beispiel bleibt als Name ohne Verweis.

## [0.18.1] - 2026-11-15

### Geändert

- freemapper-core auf v0.28.0 angehoben (AGPL-Kern, ADR 0094). Das Verhalten ändert sich nicht.
- Lizenz: AGPL-3.0-or-later statt GPL-3.0-or-later (ADR 0093), wie freemapper, freemapper-core und das andere Programm. Wer eine geänderte Version als Netzwerkdienst betreibt, muss ihren Quelltext anbieten. Bisherige Veröffentlichungen bleiben GPL-3.0-or-later.

## [0.18.0] - 2026-11-14

### Hinzugefügt

- Waldkarten nach ISOM 2017-2 (ADR 0092). `init` nimmt eine Waldkarte im Maßstab 1:5000 bis 1:15000 an, deren Symbolsatz `ISOM 2017-2` heißt, und du legst Bahnen darauf von Hand mit denselben Befehlen wie auf einer Sprintkarte, im Editor, auf der Kommandozeile und über MCP. `check` benutzt die Waldfassungen seiner Regeln, und die Symbolnummern, die sie lesen, sind gegen ISOM 2017-2 bestätigt (`docs/research/2026-11-14-isom-2017-2-symbols.md`). Auf einer Waldkarte ist die Grenze für die kartierte Fläche (`map.inside`, `map.margin`) 10 mm auf dem Blatt, bei 1:10000 also 100 m. Regeln nur für Sprints stehen als „nicht für Waldkarten“ in der Liste, die Lkm-Regeln von `nor-bb-2021` ohne Höhenmeter als nicht geprüft.
- `score suggest`, `score draft` und `score length`, ihre MCP-Werkzeuge und der Score-Bereich des Editors lehnen eine Waldkarte ab: Die Routensuche kennt weder Höhe noch Geschwindigkeit durch Bewuchs. Eine von Hand angelegte Score-Bahn funktioniert; `check` führt ihre Längenbänder als nicht geprüft auf.

### Geändert

- Eine Waldkarte in einem anderen Symbolsatz (ISOM 2000, die erste Ausgabe ISOM2017) lehnt `init` mit einer Meldung ab, die den gefundenen Satz nennt, statt wie bisher jede Waldkarte pauschal abzulehnen.
- freemapper-core wird von v0.19.0 auf v0.24.0 gehoben (ADR 0091). Druckvorschau und Editor-Karte sehen gleich aus. Was der Core als PDF oder SVG schreibt, lässt Objekte weg, die ganz außerhalb des sichtbaren Rahmens liegen, und schreibt Pfade kompakter; die PDFs und SVGs aus dem Core werden dadurch kleiner, courseplan selbst schreibt noch keine.

## [0.17.0] - 2026-11-13

### Hinzugefügt

- Die Veranstaltung hat ein Datum und einen Veranstalter (ADR 0090), angefragt von freemapper-print für den Titelblock. `event set PROJEKT --date JJJJ-MM-TT --organizer TEXT` setzt sie, `--no-date` und `--no-organizer` entfernen sie. Das Werkzeug heißt `set_event_details`, die Veranstaltungseinstellungen des Editors haben die Felder "Datum" und "Veranstalter", und `info` und `event_info` zeigen beide. Die Projektdatei bekommt den optionalen Schlüssel `organizer` in `[event]` (das Format bleibt 1; ein Programm von vor dieser Version weist eine Datei damit ab). Der IOF-XML-Export schreibt ein gesetztes Datum als `Event/StartTime/Date` und einen gesetzten Veranstalter als `Event/Organiser/Name`, und nichts für ein Feld, das fehlt. Purple Pen kennt keines von beiden, darum lassen `.ppen`-Export, -Import und `sync` sie in Ruhe.
- Kandidatenstandorte lassen sich ablehnen (ADR 0089). `score reject --at X,Y` legt die Position in der Projektdatei ab (neuer optionaler Schlüssel `rejected_sites`, das Format bleibt 1), und `score suggest`, `score draft` und die Kandidatenliste des Editors lassen jeden Standort innerhalb von 3 m davon aus. `score unreject --at X,Y` nimmt die Ablehnung zurück. Die Werkzeuge heißen `reject_site` und `unreject_site`, der Editor hat in der Kandidatentabelle neben "Übernehmen" den Knopf "Ablehnen". Ein Programm von vor dieser Version weist eine Projektdatei mit dem neuen Schlüssel ab.

### Geändert

- Die kartierte Fläche reicht 50 m statt 40 m über die Kartenobjekte hinaus (Regel `wkb2026.map.inside`, `metres`, ADR 0088), dieselbe Zahl wie der Standard-Randabstand. Mit den Standardwerten darf ein Posten am Umriss der Objekte stehen; vorher musste er 10 m innerhalb liegen. Profile, die `metres` selbst setzen, behalten ihren Wert.

## [0.16.0] - 2026-11-13

### Hinzugefügt

- Drei Empfehlungen des Nutzers, jede mit einer Einstellung im Abschnitt `[score]` (ADR 0085 bis 0087). Eine Bahn von Hand darf abweichen; `check` warnt, gibt einen Hinweis oder meldet nur, und `score suggest` und `score draft` halten sie ein.
  - Sackgassen: `check` warnt, wenn ein Posten tiefer als `dead_end_max_m` (Standard 60 m, 20 bis 300) in einer Sackgasse steht (Regel `wkb2026.control.dead_end`, Sprint- und Schulhofkarten). Die Tiefe ist die Gehstrecke vom Posten bis dorthin, wo das Wegenetz wieder eine Wahl bietet; offene Flächen und Innenhöfe sind keine Gänge. Ein Posten neben einer Wand, einem Zaun oder einem dünnen Gebäude wird auch von den freien Zellen wenige Meter um ihn beurteilt, und die tiefste Antwort zählt. Der Entwurf und der Vorschlag lassen solche Stellen aus. Auf der Karte Gleisdreieck ist ein Streifen am Kai von 208 m der Fall; ein Posten, der dort 68 m tief stand, hat den Standardwert bestimmt (ADR 0085).
  - Start und Ziel: `check` gibt einen Hinweis, wenn sie in der Luftlinie weiter als `start_finish_max_m` (Standard 400 m, 50 bis 2000) auseinander liegen (Regel `wkb2026.course.start_finish_distance`). `score draft` und `score suggest --course` lehnen einen solchen Start und ein solches Ziel ab, mit einer Meldung, die beide Positionen, den Abstand, die Grenze und die Einstellung nennt (ADR 0086).
  - Abstand vom Rand der kartierten Fläche: `check` meldet Start, Ziel, Posten oder Querungsstelle näher als `map_margin_m` (Standard 50 m, 0 bis 200) am Rand als Fehler (Regel `wkb2026.map.margin`). Der Rand ist dort, wo kein Kartenobjekt mehr innerhalb von 40 m liegt; gemessen wird auf einem Raster, auf etwa 2 m genau. Der Entwurf lässt solche Stellen aus und lehnt einen zu nahen Start oder ein zu nahes Ziel ab (ADR 0087).
  - Die Einstellungen gibt es als `score settings --dead-end-max M --start-finish-max M --map-margin M`, im Werkzeug `set_score_settings` und mit drei Feldern im Score-Einstellungsfenster des Editors.
- `check` meldet Start, Ziel, Posten und Querungsstellen im weißen Teil des Blatts als Fehler. Die neue Regel `wkb2026.map.inside` (Quelle BL02, wie die Forschungsdatei sie nennt) misst gegen die Kartenobjekte selbst: Eine Stelle gilt als kartiert, wenn ein Kartenobjekt höchstens 40 m entfernt liegt. Der Blattrahmen (eine achsenparallele Rechtecklinie, die 80 Prozent des Geländes überspannt) und Layoutsymbole wie das Nordlinienmuster (601, 602) zählen nicht als Objekte. Die Meldung nennt die Stelle, das nächste Objekt und die Grenze. `map_edge` bleibt, wie es war; es misst gegen das Rechteck um die Kartenobjekte und sah eine Stelle in der leeren Ecke einer schrägen Karte nicht. Score-Bahnen werden mit Start, Posten und Ziel geprüft. Siehe ADR 0084.
- Bilder bei den Beispielen: Die Beispielseite und beide Beispiel-READMEs zeigen die Bahn im Editor, Start und Ziel auf der Karte. Das Gleisdreieck-Bild ist neu (`docs/manual/images/gleisdreieck-course.jpg`).

### Geändert

- Das Beispiel „Gleisdreieck“ ist unter den neuen Grenzen neu entworfen: 32 Minuten, 26 Posten, 63 Punkte, der sehr gute Läufer im Band und der gute nahe am Ziel (vorher: 34 Minuten, 33 Posten, 95 Punkte). Posten 54 der alten Fassung stand an der Spitze des Streifens am Kai, 208 m tief, und sechs weitere Posten waren 39 bis 47 m vom Rand der kartierten Fläche entfernt. Projektdatei, IOF-XML, Postenliste, Bogen, Protokolle, `check`-Ausgabe, READMEs, das Handbuch und seine vier Gleisdreieck-Bilder folgen; die Dateien `score-34.*` heißen jetzt `score-32.*`. `check` ist ruhig bis auf vier akzeptierte Warnungen (drei ähnliche Codepaare und der Anteil schwerer Posten).
- Die Score-Entwürfe auf der Rummelsburger Bucht reichen bis 11 Minuten mit beiden Läufern im Band und 12 nahe am Ziel (vorher: 16 und 17), weil Stellen 50 m Abstand vom Rand dieses schmalen Streifens halten. Start, Ziel und die vier Posten der Beispielbahn hielten den Abstand schon und bleiben.
- Der Score-Entwurf hält seine Stellen mit demselben Test wie die neue Regel vom Blattrahmen fern, mit der Ausdehnung der Geländeobjekte statt der aller Objekte. Auf der Rummelsburger Bucht wurde der Rahmen vorher nicht erkannt, ein Entwurf konnte also Stellen in seinen Ecken nehmen. Der größte Entwurf mit beiden Läufern im Band ist auf dieser Karte jetzt 16 Minuten (17 nahe am Ziel). Siehe ADR 0084.
- Das README des Beispiels Rummelsburger Bucht und das Handbuch (Bildunterschriften, Abschnitt „Prüfen“) folgen der neuen Bahn, und die Handbuchbilder des Beispiels sind neu.

### Behoben

- Das Beispiel „Rummelsburger Bucht“ hatte sein Ziel im weißen Teil des Blatts neben der Karte und den Start weit davon entfernt. Start und Ziel stehen jetzt im Park in der Mitte, 34 m auseinander, und die Bahn ist eine Runde mit vier Posten und 905 m (vorher fünf Posten, 1226 m). Projektdatei, IOF-XML, Purple-Pen-Datei, Ausgaben, READMEs und alle Editorbilder des Beispiels folgen. `check` ist sauber. Das Beispiel „Gleisdreieck“ wurde geprüft: Start und Ziel (60 m auseinander) und alle Posten liegen auf der Karte.

## [0.15.0] - 2026-11-12

### Hinzugefügt

- `check` meldet einen Posten, der in einem Sperrgebiet steht, als Fehler. Die neuen Regeln `wkb2026.control.in_forbidden` (Waldkarten) und `wkb2026.control.in_forbidden_sprint` (Sprint- und Schulhofkarten) nennen als Quelle WKB26 A 2.2. Als Sperrgebiet gilt ein Sonderobjekt der Art Sperrgebiet, das zur Bahn des Postens gehört oder keine Bahn nennt, und jede Kartenfläche mit dem Symbol 520 oder 709, auf Sprint- und Schulhofkarten auch 714. Ein Posten auf dem Rand steht im Gebiet. Start, Ziel, Querungsstellen und Posten ohne Bahn prüft die Regel nicht. Siehe ADR 0081.
- Die Längenbänder des Score-Entwurfs sind Zielwerte mit Toleranz. Ein Läufer liegt im Band, nahe am Ziel (bis zu 3 Prozentpunkte außerhalb, genau 3 zählt noch) oder verfehlt das Band. Nahe am Ziel ist ein Erfolg: `score draft` und `score length` enden mit 0 und nennen die Abweichung, die JSON-Antworten und die MCP-Werkzeuge haben `length.state`. Nur ein Fehlschlag über die Toleranz hinaus endet mit 1 und ist ein Befund von `check`. Der Entwurf zielt weiter auf das Band; die Toleranz bestimmt nur, was er zurückgeben darf. Siehe ADR 0083.
- Bänder und Toleranz sind einstellbar: neue Einstellung `band_tolerance_percent` (0 bis 10, Standard 3), `score settings --good-band MIN-MAX --very-good-band MIN-MAX --band-tolerance N`, die Parameter `good_band_percent`, `very_good_band_percent` und `band_tolerance_percent` von `set_score_settings` und Eingabefelder im Score-Fenster des Editors, dessen Längenbericht „im Band“, „nahe am Ziel“ oder „verfehlt“ sagt. Das Band „sehr gut“ darf nicht unter dem Band „gut“ beginnen.

### Geändert

- `check` prüft die gerade Linie zwischen zwei Posten nicht mehr gegen Sperrgebiete. Die Warnung „Die gerade Strecke quert das Sperrgebiet …“ entfällt, denn WKB26 B 7.2.6 betrifft die Laufroute, und eine Luftlinie über ein Sperrgebiet ist normal. Die Regeln `wkb2026.leg.through_forbidden` und `wkb2026.leg.through_forbidden_sprint` bleiben im Regelprofil und stehen jetzt in `check --all` unter den nicht geprüften Regeln, bis es die Routenanalyse gibt. Hast du einen Befund dieser Regeln akzeptiert, bleibt die Ausnahme gültig und erscheint höchstens unter den Ausnahmen ohne Befund. Siehe ADR 0080.
- Das Beispiel „Gleisdreieck“ ist neu entworfen: 34 Minuten, 33 Posten, 95 Punkte (vorher 33 Minuten, 27 Posten, 83 Punkte). Sechs Posten der alten Fassung standen in Kartenflächen mit dem Symbol 520 (ADR 0082). Der gute Läufer liegt bei 94,7 Prozent, nahe am Ziel (ADR 0083); `check` zeigt vier akzeptierte Warnungen zu ähnlichen Codes. Dateien, Ausgaben, Bilder und Zahlen in den READMEs und im Handbuch folgen.
- Das Beispiel „Rummelsburger Bucht“ hat jetzt fünf Posten und nur gerade Strecken, ohne Knickpunkte und ohne markierte Strecke. Eine Strecke ist die Luftlinie von Posten zu Posten, Knickpunkte sind die Ausnahme. IOF-XML, Purple-Pen-Datei, Ausgaben und beide READMEs folgen der neuen Bahn.
- Die Bildschirmfotos im Handbuch zeigen die neue Bahn. Das Bild zu den Knicken hat Knicke nur zur Anschauung, die Bildunterschrift sagt das. Die Befundbilder zeigen drei Winkelhinweise, die durch verschobene Posten in einer Arbeitskopie entstanden. Der Abschnitt „Strecken und Knicke“ sagt jetzt, dass eine Strecke gerade ist, bis du sie knickst.

### Behoben

- `score suggest` und `score draft` schlagen keine Postenstellen mehr vor, die in oder auf dem Rand einer Kartenfläche mit dem Symbol 520, 709 oder 714 liegen, und auch keine auf dem Rand eines Sperrgebiet-Sonderobjekts. Vorher stand ein Entwurf auf dem Gleisdreieck mit sechs Posten in Flächen „nicht betreten“, die `check` seit ADR 0081 als Fehler meldet. Entwurf und Prüfung benutzen dieselbe Geometrie und dieselbe Symbolliste (ADR 0082).

## [0.14.1] - 2026-11-12

### Hinzugefügt

- Bildschirmfotos im Handbuch, Kapitel 4. Je Sprache vierzehn Bilder zeigen den Editor auf den Beispielkarten von Remo Madella (Rummelsburger Bucht für die Sprintbahn, Gleisdreieck für die Score-Bahn): die ganze Seite, einen Posten, eine Bahn mit ihren Kategorien, eine abgeflaggte Strecke mit Knicken, Postennummern, Postenbeschreibungen, ein Sonderobjekt, Befunde, das Menü „Veranstaltung“, den Dialog zum Export nach Purple Pen und das Score-Fenster mit Kandidaten, einem Entwurf und der übernommenen Bahn. Das deutsche Handbuch zeigt die deutsche Oberfläche, das englische die englische. Jede Bildunterschrift nennt die Karte und verweist auf die `ATTRIBUTION.txt` des Beispiels.

### Behoben

- Editor: Wählst du eine Strecke, zeigt „Länge“ jetzt die Länge dieser Strecke. Bisher stand dort die Länge der ganzen Bahn.
- Editor, Score-Fenster: Die Kandidatentabelle passt in das Fenster, die Spalte „Übernehmen“ ist nicht mehr abgeschnitten. Der Hinweis „Kein freier Code“ erscheint nur noch, wenn gar kein Kandidat einen Code hat. Hat nur der Rest der Liste keinen, steht das an den Zeilen selbst.
- Editor: Der Dialog für eine neue Score-Bahn heißt „Neue Score-Bahn“, nicht mehr „Neue Bahn“.
- Editor: Die Statusleiste bleibt einzeilig. Lange Meldungen enden mit „…“ und stehen ganz im Tooltip, die Fläche darüber springt nicht mehr.
- Editor: Die Befundeliste deckt die Fläche von Eigenschaften und Karte ganz ab. Oben blieb ein Streifen des Eigenschaftenfensters sichtbar.
- `edit`: Der Server liest bei Rückgängig, Wiederholen und Beenden auch den Anfrage-Rumpf, bevor er antwortet. Sonst konnte der Client unter macOS ab und zu „Connection reset by peer“ statt der Antwort sehen (ADR 0079).

## [0.14.0] - 2026-11-12

### Hinzugefügt

- Selbstaktualisierung (ADR 0076). `freemapper-courseplan update` ersetzt das Programm nach Rückfrage an Ort und Stelle durch die neueste signierte Version (`--check` endet mit 10, wenn es eine neuere Version gibt, `--yes`, `--version X.Y.Z`, `--rollback`, `--mode notify|install|off`). Die Version wird mit minisign gegen einen im Programm eingebauten Schlüssel geprüft, dann per SHA-256 des Downloads und der entpackten Datei, und die neue Datei muss auf `--version` antworten, bevor etwas ausgetauscht wird. Die alte Datei bleibt als `freemapper-courseplan.previous`. Ein Release-Build sucht höchstens einmal am Tag nach einer neueren Version, nach `info` und beim Start des Editors, und gibt eine Zeile auf stderr aus; der Editor zeigt sie in der Statusleiste. Die MCP-Werkzeuge `check_update` und `install_update` (nur mit `confirm: true`) sagen es dem Assistenten, der dich vorher fragt; das erste Werkzeugergebnis trägt einmal einen Hinweis. Aus dem Quellcode gebaute Programme aktualisieren sich nie. Das Programm sendet nur einen festen User-Agent an die GitHub-Server der Releases. Der Release-Workflow signiert jetzt ein Manifest mit den Secrets `MINISIGN_SECRET_KEY` und `MINISIGN_PASSWORD` der Umgebung `release`; die Umgebung hat einen Pflicht-Reviewer, ein Release fragt also einmal nach Freigabe, bevor er signiert und veröffentlicht wird. Von Hand entpacken bleibt der Weg zur ersten Version mit der Aktualisierung. Handbuch, Kapitel 2.
- Beispiele auf zwei Karten von Remo Madella (MOO Challenge Berlin 2025). Er hat sie am 12.11.2026 für die freemapper-Suite freigegeben; das ist keine offene Lizenz (ADR 0077). `examples/gleisdreieck` enthält eine Score-Bahn von 33 Minuten (27 Posten, 83 Punkte; der gute Läufer holt 92,8 Prozent, der sehr gute ist nach 96,1 Prozent des Limits im Ziel), `examples/rummelsburger-bucht` eine Sprintbahn mit vier Posten, Knickpunkten, einer markierten Strecke, einem Erste-Hilfe-Posten und drei akzeptierten Hinweisen, mit IOF-XML und Purple-Pen-Export. Beide haben Abläufe und Prüfausgabe auf Deutsch und Englisch, und jeder Ordner hat eine `ATTRIBUTION.txt`. 45 Minuten gelingen auf keiner der beiden Karten; die READMEs nennen die Versuche und die tatsächlichen Grenzen. Die Purple-Pen-Datei des neuen Beispiels ist in Purple Pen nicht geöffnet worden.
- Breiterer Vorrat an Postenstellen für Score-Bahnen (ADR 0073). `score suggest` nutzt jetzt auch die freien Enden von Mauern, Zäunen, Hecken, Stufenlinien, Treppen und Brücken, Wegenden und Wegegabelungen, Knicke und Ränder befestigter Flächen, kleine Gebäude, Überdachungen, Ufer und weitere Punktsymbole, jeweils mit einer Klarheit, die die Schwierigkeit erhöht und nie eine Stelle entfernt. Eine geschlossene Linie liefert alle ihre Ecken. Eine Stelle, die sich nicht anlaufen lässt, entfernt nicht mehr alle Stellen im Umkreis von 100 m, sondern nur noch die innerhalb von 30 m. Auf der Lübecker Karte findet `suggest` 31 statt 19 Stellen, auf einer Karte von Berlin-Kreuzberg (1,8 x 2,0 km) 183 statt 137. Beide Karten bestehen überwiegend aus Gebäuden, der Gewinn ist also mäßig; auf der Kreuzberger Karte endet der Entwurf bei 13 Posten für 30 und 26 bis 28 für 45 Minuten, begrenzt nicht mehr vom Vorrat, sondern von der Zeit des sehr guten Läufers.
- Vier Abstandseinstellungen für Score-Bahnen, in Metern im Gelände: `value1_min_m` (150) hält jeden Posten von Start und Ziel fern, Wert 1 beginnt also dort; `min_gap_m` (100, nicht kleiner) ist der kleinste Abstand zweier Posten und ersetzt den vom Maßstab abgeleiteten Standard von `score suggest`; `max_reach_m` begrenzt den Abstand vom Start (automatisch ein Viertel der Strecke, die der gute Läufer im Zeitlimit schafft); `high_value_gap_m` (200) ist der kleinste Abstand zweier hochwertiger Posten, also der Werte über 0,6 des höchsten. `score settings` (`--value1-min`, `--min-gap`, `--max-reach`, `--auto-reach`, `--high-value-gap`), das Werkzeug `set_score_settings` und das Score-Fenster des Editors setzen sie; ältere Projektdateien laden mit den Standardwerten. Der Entwurf hält den Abstand hochwertiger Posten ein, und `check` warnt, wenn eine Score-Bahn einen der Abstände unterschreitet (`score_min_gap`, `score_high_gap`; ADR 0072).

### Behoben

- `score suggest` und `score draft` nehmen die Ecken eines Kartenrahmens nicht mehr als Postenstellen (ADR 0078). Die Karte Gleisdreieck hat ein geschlossenes Rechteck aus Symbol 501.1 um den Karteninhalt, und ein Entwurf hatte dessen vier Ecken als Posten.
- `score draft` und `score length` (und `check`) stimmen jetzt über eine Postenmenge überein. Dieselbe Streckenzeit kam je nach Suche, die sie berechnet hat, in den letzten Stellen leicht verschieden heraus, und die Tourensuche machte daraus eine andere Tour: Beim Start 40,-40 des Berliner Beispiels versprach der Entwurf 97 Punkte und 99,8 Prozent, die übernommene Bahn ergab 96 Punkte und 100,7 Prozent des Limits. Streckenzeiten werden jetzt dort, wo sie entstehen, auf eine Millisekunde gerundet (ADR 0075).
- `score draft` findet eine Menge, die beide Bänder trifft, wo es sie gibt, und läuft schneller (ADR 0074). Nach der Präfix-Suche sucht der Entwurf jetzt lokal: Er tauscht, ergänzt oder streicht einen Posten oder verschiebt einen Wert um bis zu zwei Stufen gegen seinen Quantilwert, mit höchstens 150 Tourbewertungen und dem Seed der Einstellungen. Auf einer Karte von Berlin-Kreuzberg (1,8 x 2,0 km) trifft jetzt jeder Start und jedes Limit, die wir versucht haben (30 und 45 Minuten, drei Starts), beide Bänder; vorher lag der gute Läufer jedes Mal 0,3 bis 3 Punkte über seinem Band. Die Werte eines Entwurfs sind deshalb nicht immer genaue Quantile. Ein zu kleiner Vorrat scheitert weiterhin: Auf der Lübecker Karte erreicht der gute Läufer bei 30 und 45 Minuten alle Punkte.
- Schnellere Routensuche. Die Kürzeste-Wege-Suche nutzt A*, eine Suche je Posten liest seine Wege zu allen anderen, die Routenwahl-Suchen von `score suggest` und `score draft` laufen auf mehreren Threads, und der Or-opt-Schritt der Tour-Heuristik kopiert die Tour nicht mehr. Auf der Kreuzberger Karte sank die CPU-Zeit von `score draft` von 44 bis 63 s auf 24 bis 35 s; der Rest ist überwiegend die Routensuche von `score suggest` (ADR 0074).
- Score-Vorschläge liegen seltener am Kartenrand und näher am Start: Die Auswahl setzt Stellen nahe dem Start dichter und wertet Stellen am Rand ab. Im Lübecker Beispiel sanken die Kandidaten bis 48 m vom Rand von 21 auf 3 von 60, und die Posten mit Wert 1 rückten von 360 m auf 230 m an den Start (ADR 0071).

### Geändert

- Die Dokumentationsbeispiele `examples/luebeck-sprint` und `examples/berlin-kreuzberg` entfallen, ersetzt durch die beiden Beispiele oben. Das Lübecker Projekt, seine Exporte nach Purple Pen und IOF-XML und sein Score-Projekt bleiben als Testdaten in `tests/fixtures/luebeck-sprint/`. Der Test `berlin_score_example_meets_its_bands_and_check_is_quiet` heißt jetzt `gleisdreieck_score_example_meets_its_bands_and_check_is_quiet`.

## [0.13.0] - 2026-11-11

### Hinzugefügt

- Das Lübecker Beispiel hat in einer zweiten Projektdatei, `luebeck-score.courseplan.toml`, eine Score-Bahn: 9 Posten, 25 Punkte, 15 Minuten, aus `score draft`, mit Transkript, Ausgabe von `check`, IOF-XML, CSV-Liste und Auswertungsbogen auf Deutsch und Englisch. Ein Entwurf mit 45 Minuten scheitert, weil die freien Codes ausgehen (30 Posten beim höchsten Wert 5, 54 bei 9), nicht weil die Karte klein ist; die README sagt das.
- `score suggest` nimmt `--course NAME` (Werkzeugparameter `course`): Start und Ziel dieser Score-Bahn. Der Vorschlag im Editor schickt die gewählte Bahn; vorher benutzte er den ersten Start des Events, und der kann in einem Gebäude liegen.
- Ein gescheiterter Entwurf, dessen Postenzahl durch die freien Codes begrenzt ist, sagt das (Hinweis „höchsten Wert erhöhen oder Codes freigeben“), statt die Karte verantwortlich zu machen.
- `info` nennt Posten, Punkte und Zeitlimit einer Score-Bahn. Bisher stand dort, die Länge werde nicht unterstützt.
- Score-Bahnen in den Exporten. Das IOF-XML enthält jetzt Score-Bahnen mit dem Wert jedes Postens in `CourseControl/Score`; Zeitlimit, Abzug und Pflichtverbindungen stehen in einem `Extensions`-Element, weil das Schema dafür keinen Platz hat. Neu: `export --csv DATEI --course NAME` schreibt Code, Wert und Position der Posten, `export --sheet DATEI --course NAME` einen Auswertungsbogen mit Zeitlimit, Abzug, der Regel, dass bei gleicher Punktzahl gewinnt, wer schneller ist, und der Regel, dass disqualifiziert wird, wer eine Verbindung auslässt (Werkzeuge `export_score_csv`, `export_score_sheet`). Der Purple-Pen-Export lässt Score-Bahnen weiter aus und sagt es. Das IOF-XML ist in OE nicht erprobt (ADR 0070).
- Der Editor zeichnet Score-Bahnen und hat ein Score-Fenster: ein Vorschlag mit Kandidatenmarken und ihren Werten, „Übernehmen“ für einen einzelnen Kandidaten, ein Entwurf mit Längenbericht, „Entwurf übernehmen“ und eine Fortschrittszeile, solange das Programm rechnet. Pflichtverbindungen erscheinen als gestrichelte Linien zwischen ihren Posten. Kandidaten und Entwürfe sind nicht gespeichert, bis du sie übernimmst. Ein langer Lauf hindert den Editor nicht mehr daran, Änderungen an der Datei zu bemerken (ADR 0069).
- `score suggest`, `score draft` und `score length` (Werkzeuge `score_suggest`, `score_draft`, `score_length`): nach Routenwahl geordnete Postenplätze aus der Karte, ein Entwurf einer Score-Bahn, dessen Länge die Bänder beider Läuferprofile trifft, und die Längenanalyse einer vorhandenen Bahn. Nur `draft --apply` schreibt; es legt die Bahn an oder ersetzt die Posten einer Score-Bahn, und der Editor kann es rückgängig machen. Ein Entwurf, der ein Band verfehlt, endet mit 1 und nennt jede Abweichung und einen Hinweis. Postenplätze halten 4 m Abstand zu gesperrten Wegen (ADR 0068).
- Score-Bahnen bearbeiten, in der Kommandozeile, über MCP und in den Operationen des Editors: `course add --kind score --time-limit N`, `score controls`, `score value`, `score link add|remove`, `score settings` und `score course set`, dazu die Werkzeuge `add_score_course`, `set_score_controls`, `set_control_value`, `add_score_link`, `remove_score_link`, `set_score_settings` und `set_score_course_details`. Der Code bestimmt den Wert eines Postens, ein abweichender Wert wird abgelehnt. Ohne Abzug speichert eine Score-Bahn keinen und nimmt den Standard (höchster Postenwert, mindestens `value_max`); `--no-penalty` kehrt dorthin zurück. Wer den Code eines Postens ändert, gibt ihm den Wert des neuen Codes. `rename`, `remove`, Kategorien und Druckmaßstab gelten auch für Score-Bahnen; Strecken, Knicke und Nummern bleiben bei Einzelbahnen (ADR 0067).
- Score-Bahnen: Das Projekt kennt jetzt den Abschnitt `[score]` mit Wertebereich, Läuferprofilen und Seed, und eine Score-Bahn kann Pflichtverbindungen zwischen zwei Posten nennen. Die Prüfung der Projektdatei lehnt unbekannte Posten, doppelte Verbindungen und verzweigte Ketten ab (ADR 0060).
- `check` prüft jetzt Score-Bahnen: Wert im Code, Codes, Ring und Reihenfolge der Posten, Länge, Zeitlimit, Abzug, Pflichtverbindungen und Mischung. Mannschafts- und Staffelbahnen bleiben übersprungen (ADR 0066).

### Geändert

- Korrekturen an den Score-Bahnen vor der ersten Veröffentlichung: Ein vorgeschlagener Posten hat in den Touren immer eine Route, ein Längenbericht sagt nie „inf Prozent“, die Geschwindigkeitstabelle behandelt Wald 405 als gut laufbar (1,1) und den Bahnhelfer 515.1 nicht als Mauer, und `score suggest` zeigt Routenwahl und Schwierigkeit mit zwei Nachkommastellen und Sekunden mit einer. `score settings --value-max` lehnt einen Wert unter dem eines vorhandenen Postens ab.
- Die Werkzeugbeschreibungen von `check` und `export_iof_xml` sagen nicht mehr, Score-Bahnen würden nicht geprüft oder geschrieben. README, Handbuch, Glossar, Entwurf und AGENTS.md beschreiben Score-Bahnen als gebaut.
- Intern: Kartenart, Sidecar-Leser und Objektklasse kommen aus `freemapper-core` v0.19.0 (`freemapper-contract`) statt aus eigenen Kopien. Namen und Ausgaben bleiben gleich.

## [0.12.0] - 2026-11-11

### Hinzugefügt

- `list controls|courses|specials|classes` führen die Einzelheiten eines Projekts als Tabelle auf, `map extent` und `map near --at X,Y --radius MM` nennen den Umfang der Karte und die Kartenobjekte nahe einem Punkt. Mit `--json` geben sie die Antwort des gleichnamigen MCP-Werkzeugs unverändert aus (ADR 0059). `event start-window --none` entfernt das Startfenster, wie es `set_start_window` mit `no_start_window` tut.

### Geändert

- `AGENTS.md` nennt die Befehlszeile zuerst und MCP danach. Ein Assistent, der Befehle ausführen kann, kommt mit weniger Zügen aus; MCP bleibt für Assistenten ohne Shell wie Claude Desktop. Der Abschnitt zur Befehlszeile verweist auf `--help`, nennt Ausgabe und Exit-Codes, sagt, dass `edit` blockiert, und führt auf, was die Befehlszeile gegenüber den MCP-Werkzeugen nicht kann.

## [0.11.1] - 2026-11-11

### Geändert

- freemapper-core 0.16.1. Die gemeinsamen Platzierungsfälle nutzen das Nummernfeld des Renderers (0,8083747 × Höhe × Ziffern) und laufen ohne Ausnahmen durch.
- Bei Maßstäben, die die Norm nicht vorsieht (etwa Sprint 1:5000), behalten die Bahnsymbole ihre Grundgröße, wie in freemapper-print (ADR 0058). Overlay, Druckvorschau, Platzierung und Prüfungen messen mit demselben Faktor; vorher schrumpften die Kreise dort auf 4,8 mm. Die Prüfung meldet für solche Karten, dass die Bahn nur fürs Training taugt.

## [0.11.0] - 2026-11-11

### Hinzugefügt

- Der Editor hat eine Druckvorschau (ADR 0057). Die Schaltfläche „Druckvorschau“ oder die Taste P zeigt die gewählte Bahn so, wie freemapper-print sie zeichnet: Der Server gibt die Bahn an den Renderer (freemapper-core 0.16.0), der Start, Posten, Ziel, Strecken, Sonderobjekte und Nummern als Purpurebenen ins Kartenbild malt. Das Overlay ist dabei ausgeblendet, und es lässt sich nichts bearbeiten: Baum, Eigenschaften, Rückgängig und Wiederholen und die Tasten sind abgeschaltet. Ein Test vergleicht Kreise, Strecken, Bandstrecken, Querungsstellen und Nummernfelder des Overlays mit denen des Renderers, für Sprint-, Schulhof- und Waldgrößen.

### Behoben

- Das Nummernfeld ist so breit, wie freemapper-print es zeichnet (3,23 mm statt 2,4 mm für eine Ziffer, ADR 0030). Gespeicherte Nummernpositionen (Richtung und Abstand) werden um etwa 0,4 mm anders gezeichnet, und die automatische Platzierung, die Prüfungen und die Positionen in den Exporten für Purple Pen und IOF XML nutzen die neue Breite. Die Purple-Pen-Datei und das IOF XML des Beispiels sind neu erzeugt.
- Die Querungsstelle im Overlay ist das 3 mm große Zeichen, entlang der Bahn gedreht, und eine Bandstrecke hat die Striche des Drucks. Eine Karte ohne Maßstab ergibt keine unendlichen Zeichengrößen mehr.
- Das Overlay zeichnet Start und Ziel in den IOF-Größen und lässt Strecken dort enden, wo der Renderer sie enden lässt: am Eck des Starts, am äußeren Zielkreis, am Postenkreis, an der Querungsstelle selbst. Vorher schnitt es jede Strecke an beiden Enden mit dem Radius des Postenkreises ab.

## [0.10.0] - 2026-11-11

### Hinzugefügt

- `AGENTS.md`, eine Anleitung für KI-Agenten: was das Programm kann und was nicht, Installation aus den Release-Archiven, Eintragen über MCP (jedes Werkzeug mit seinen Parametern), Kommandozeile, Fehlerbehebung. Die Datei liegt in jedem Release-Archiv. Die READMEs und Kapitel 3 des Handbuchs erklären, wie ein Assistent, der Befehle ausführen kann, das Programm installiert und einträgt.
- Der Editor: `freemapper-courseplan edit <Projekt>` zeigt die Veranstaltung im Browser (ADR 0042, 0045, 0046). Links steht der Baum aus Bahnen, Kategorien, Posten und Sonderobjekten. In der Mitte zeigt die Ansicht die gewählte Bahn mit Kreisen, Strecken und Nummern über der Karte, rechts stehen die Eigenschaften. Die Statusleiste steht unten.

- Der Editor kann Posten setzen, verschieben und löschen und jeden Schritt rückgängig machen und wiederholen (ADR 0043, 0047). Mit dem Werkzeug „Posten setzen“ klickst du einen Posten auf die Karte, ziehst einen Kreis oder änderst X und Y in den Eigenschaften (Komma oder Punkt geht), um ihn zu verschieben, und löschst ihn mit Entf oder Rücktaste. Die Pfeiltasten verschieben den gewählten Posten um 0,1 mm, mit Umschalt um 1 mm. Jede Änderung wird sofort gespeichert, über dieselben Operationen wie in der Kommandozeile und bei den MCP-Werkzeugen; Prüfungen und Meldungen sind also dieselben. Hat sich die Projektdatei außerhalb des Editors geändert, lehnt der Editor die Änderung ab, zeigt eine Meldung und lädt den aktuellen Stand. Besucht eine Bahn den Posten, fragt das Löschen vorher nach. Strg/Cmd+Z macht rückgängig, Strg/Cmd+Umschalt+Z oder Strg+Y wiederholt, und `?` listet alle Tastenkürzel. Der Verlauf hält bis zu 100 Schritte und höchstens 64 MiB an Dateikopien. Hat ein anderes Programm die Datei geschrieben, lehnt das nächste Rückgängig oder Wiederholen ab und leert den Verlauf. Beide lehnen auch ab, wenn die Seite einen älteren Stand zeigt als die Datei, etwa in einem zweiten Tab.
- Der Editor setzt Postenbeschreibungen (ADR 0051). Die Eigenschaften eines Postens führen die Spalten C bis H auf, jede zugeklappt und mit dem aktuellen Symbol. Klappe eine Spalte auf und wähle ein Symbol aus einem Raster aus Zeichen mit Nummer und Text, mit der Maus, den Pfeiltasten oder durch Tippen einer Nummer wie `1.3`. Richtungssymbole gibt es mit ihrer Richtung (`12.1N`), Spalte E bietet auch die Symbole der Spalte D an, und „Kein Symbol“ leert eine Spalte. Jede Wahl ist ein Schritt für Rückgängig. Die Zahlensymbole 9.1 bis 9.4 bietet er nicht an, weil die Projektdatei keinen Wert dafür hält. Eine Beschreibung setzt der Befehl jetzt nur noch mit Symbolen, die in die Spalte passen, auf der Kommandozeile, in den MCP-Werkzeugen und im Editor gleich; Symbole, die schon in einer Datei stehen, bleiben unverändert.
- Der Editor legt Bahnen, Kategorien und Veranstaltungseinstellungen an (ADR 0048, 0049). „Neue Bahn...“ erzeugt eine Bahn mit Start und Ziel der Veranstaltung. Im Bahnmodus hängt ein Klick auf einen Posten ihn an, ein Klick auf eine Strecke und dann auf einen Posten fügt ihn dort ein. Die Postenliste ordnest du mit Alt+Pfeil hoch und Alt+Pfeil runter um. Anstieg, geplanter Druckmaßstab, Kategorien, Regelkategorie, erwartete Starter, Regelprofil mit Overlays und Startfenster sind Felder in den Eigenschaften.
- Strecken bekommen im Editor Knicke und Absperrband: Ziehe an der Linie einer Strecke, um einen Knick einzufügen, ziehe einen Knick, um ihn zu verschieben, drücke Entf, um ihn zu löschen, und hake „Abgeflaggt“ für eine abgeflaggte Strecke an. Die Bahnlänge zieht bei jeder Änderung mit.
- Postennummern lassen sich an eine neue Stelle ziehen. Der Editor speichert Richtung und Abstand für die Bahn, mit „für alle Bahnen“ am Posten. „Nummern platzieren“ setzt die automatischen Nummern und lässt gesetzte stehen, außer „auch gesetzte Nummern ersetzen“ ist angekreuzt. Die neue Route `api/number-at` rechnet einen Ablegepunkt in Richtung und Abstand um.
- Sonderobjekte lassen sich im Editor zeichnen (Start, Ziel, Erste Hilfe, Wasser, markierte Strecke, verbotene Route, Sperrgebiet, Gefahrenfläche), Bahnen zuordnen und löschen. Linien und Flächen enden mit Enter oder Doppelklick. Verschieben gibt es für Sonderobjekte nicht; lösche und zeichne neu.
- Ein Posten bekommt einen neuen Code und eine Bahn einen neuen Namen: `control code <Projekt> <von> <nach>`, `course rename <Projekt> <von> <nach>`, die MCP-Werkzeuge `set_control_code` und `rename_course` und die Felder „Kennzahl“ und „Name“ in den Eigenschaften des Editors (ADR 0024). Bahnen, Sonderobjekte und akzeptierte Befunde, die den Posten oder die Bahn nennen, ziehen mit. Ein Code oder Name, den es schon gibt, der leer ist, Leerzeichen am Rand hat oder zu lang ist, wird abgelehnt, und die Datei bleibt, wie sie war.
- Posten-Codes dürfen höchstens 64 Zeichen haben, Bahn- und Kategorienamen und die Begründungen akzeptierter Befunde höchstens 200. Längere Texte lehnt das Programm mit einer Meldung ab, im Editor, auf der Kommandozeile und bei den MCP-Werkzeugen gleich; bestehende Projektdateien bleiben gültig.
- Der Editor zeigt die Befunde der Prüfung (ADR 0052). Eine halbe Sekunde nach jeder Änderung führt er dieselbe Prüfung aus wie `check`. Die Statusleiste zählt Fehler, Warnungen und Hinweise; eine Schublade listet offene und akzeptierte Befunde und die Regeln, die nicht liefen. Die Eigenschaften nennen die Befunde der Auswahl, und die Karte markiert sie mit einem Ring oder einer gestrichelten Linie und einem Zeichen je Schwere. Ein Abstand außerhalb des Regelbereichs bekommt ein Warnzeichen am Nummernfeld. „Akzeptieren…“ speichert eine Ausnahme mit einer Begründung von höchstens 200 Zeichen; „Akzeptanz zurücknehmen“ holt den Befund zurück. Beides ist ein Schritt für Rückgängig.
- Das Menü „Veranstaltung“ exportiert und importiert (ADR 0053). „IOF-XML exportieren“ lädt die Datei herunter, „Nach Purple Pen exportieren“ schreibt die verknüpfte `.ppen` oder lädt eine neue herunter, und „Purple-Pen-Datei importieren“ liest eine hochgeladene Datei. Der Browser nennt keine Datei; geschrieben wird nur die Datei, die `sources.ppen` nennt. Ein Import in ein Projekt, das schon Inhalt hat, braucht „Ersetzen“. Das Schreiben in die verknüpfte Datei und der Import leeren den Rückgängig-Verlauf. Eine leere Veranstaltung erscheint jetzt richtig in der Seite.
- Das Menü „Veranstaltung“ gleicht mit Purple Pen ab (ADR 0054). Ein Hinweis bittet dich, die Veranstaltung vorher in Purple Pen zu schließen; er lässt sich für die Sitzung abschalten. Das Fenster listet die Änderungen und die Konflikte mit den Werten aus Basiskopie, Courseplan und Purple Pen. Du wählst für jeden Konflikt eine Seite oder mit „Alle Courseplan“ und „Alle Purple Pen“ sofort für alle. Ein Abgleich, der Dateien geschrieben hat, leert den Rückgängig-Verlauf; speichert Purple Pen oder ein anderes Programm während des Abgleichs eine Datei, wird nichts geschrieben, und der Editor lädt den aktuellen Stand.
- Der Editor zeigt die echte Karte (ADR 0056, 0046). Der gemeinsame Kartenzeichner freemapper-render zeichnet sie als SVG, die Bahnüberlagerung liegt darüber. Die Seite fragt den sichtbaren Ausschnitt an, 150 ms nachdem sich die Ansicht nicht mehr bewegt; der Server hält die Seite je Dateistand und den letzten Ausschnitt je Ansicht. Eine Karte, die im Kartenmaßstab größer ist als ein A3-Blatt, wird auf den mittleren Teil beschnitten gezeichnet, und die Statusleiste sagt das. Lässt der Kartenzeichner Objekte weg oder kürzt sie, sagt die Statusleiste, dass die Kartenfläche unvollständig ist. Ein zu großer Ausschnitt wird mit einer Meldung abgelehnt, das Overlay bleibt. Noch nicht gebaut: die Druckvorschau und der Test, der das Overlay mit dem Bahndruck von freemapper-print vergleicht; beides wartet auf dessen Bahnebene.

### Geändert

- Das Speichern einer Projektdatei lehnt jetzt ab, wenn sich die Datei geändert hat, seit der Befehl sie gelesen hat (Kommandozeile, MCP-Werkzeuge und Editor gleichermaßen). Es wird nichts geschrieben; die Kommandozeile endet mit Exit-Code 1 und meldet `<Datei> hat sich geändert, seit es gelesen wurde. Es wurde nichts geschrieben`. Führe den Befehl noch einmal aus. Das schließt die Lücke des verlorenen Updates beim Abgleich (ADR 0044, 0040).
- Die gemeinsamen Bausteine kommen aus freemapper-core v0.14.1. Der Editor zeichnet die Karte mit `freemapper-render` und nutzt die Liste der Beschreibungssymbole (`description_symbols::ids`) und deren Zeichnungen und Texte (`render`); am übrigen Programm ändert sich nichts. Die Lock-Datei hält `crc32fast` 1.5.3 und `flate2` 1.1.10 fest, weil neuere Versionen jünger als zwei Wochen waren (ADR 0006, 0056).
- Tests: Jeder Testlauf liest jetzt vier Karten von freemapper (Schulhof 1:1000, Sprint 1:4000, eine Karte von freemapper 0.9.0 und eine mit unbekannter Kartenart) und vergleicht Kartenart, Titel, Randobjekte, Grundfläche und Kartenausdehnung mit den Erwartungswerten aus `freemapper-contract` (ADR 0041). Ändert freemapper ein Tag oder einen Schlüssel der `freemapper.toml`, schlagen diese Tests fehl.

### Behoben

- Die Prüfung des Quelltexts (clippy) lief unter Windows nicht durch, weil ein Fehlertyp von `sync` dort zu groß war. Das Programm verhält sich wie zuvor.

## [0.9.0] - 2026-11-10

### Hinzugefügt

- `sync` gleicht das Projekt und die verknüpfte `.ppen` in beide Richtungen ab (ADR 0040). Es vergleicht Feld für Feld die Basiskopie `X.courseplan.ppen-base` (gehört in Git; `sync` entfernt daraus den Kartenpfad `absolute-path`), die Datei jetzt und das Projekt jetzt. Haben beide Seiten dasselbe Feld verschieden geändert, oder löscht die eine Seite, was die andere bearbeitet hat, nennt `sync` beide Werte und schreibt nichts. Mit `--take ours`, `--take theirs` oder `--take SCHLÜSSEL=SEITE` wählst du eine Seite, `--dry-run` schreibt nichts, `--json` gibt das Ergebnis maschinenlesbar aus. Ein unterbrochener Abgleich wird beim nächsten Lauf beendet. Der Abgleich lehnt Dateien aus einer unbekannten Purple-Pen-Version ab. Kategorien, akzeptierte Befunde und Mannschafts-, Staffel- und Score-Bahnen bleiben im Projekt.
- Neue MCP-Werkzeuge `sync_ppen` und `resolve_sync_conflict`.
- Die Projektdatei kennt eine optionale Tabelle `[sync]` mit Verknüpfung, Hashwert der Basiskopie und gespeicherten Entscheidungen. Das Format bleibt 1.

## [0.8.0] - 2026-11-10

### Hinzugefügt

- Der Export nach IOF-XML schreibt für Start, Posten und Ziel Breite und Länge (`Position`, sechs Nachkommastellen), wenn die Karte georeferenziert ist (ADR 0039). Ohne nutzbare Georeferenzierung bleiben es Kartenpositionen, und `export` meldet das. Das MCP-Werkzeug `export_iof_xml` gibt zusätzlich `geo_positions` zurück.

## [0.7.5] - 2026-11-10

### Geändert

- freemapper-core 0.6.1: Automatisch gesetzte Nummern speichern ihre Richtung wieder in sauberen Zehntelgrad
  (ADR 0036). Die Rundung als Zwischenlösung in courseplan entfällt.

## [0.7.4] - 2026-11-10

### Behoben

- Der Export nach Purple Pen schreibt die Variante `single` in das richtige Feld. Dasselbe Merkmal in den
  Spalten D und E über einer Kreuzung oder Einmündung in Spalte F steht jetzt als `single` in Spalte F.
- Der Export lässt Beschreibungssymbole aus, die der Standard der Datei nicht kennt, etwa 2.10 in einer Datei von
  2004, und nennt jedes ausgelassene Symbol (ADR 0037).
- Der Export vereinheitlicht die Richtungen `0.1` und `0.2`. Das einfache 9.1 und 9.3 schreibt er als `9.1high`
  und `9.3high` und weist in einem Hinweis darauf hin.

### Geändert

- Die Lage der Postennummern und die Tabellen der Beschreibungssymbole kommen jetzt aus freemapper-core 0.6.0,
  demselben Code, den freemapper-print nutzt. Die Lagen ändern sich nur in zwei Randfällen: bei einem Knick, der
  näher als eine Linienbreite am Kreis liegt, und bei einem Regelminimum mit drei Nachkommastellen. Im Beispiel
  `luebeck-sprint` verschiebt sich keine Nummer (ADR 0036, ADR 0037).

## [0.7.3] - 2026-11-10

### Behoben

- Der Maßstabsbalken und die Grundfläche, die freemapper 0.9.0 in die Karte schreibt (`freemapper:source=scale-bar`
  und `base`), zählen nicht mehr als Kartenobjekte und verschieben den Kartenrand nicht mehr. Die Prüfung
  `map_edge` findet Posten am südlichen Rand wieder.

### Geändert

- Die Kartenart kommt zuerst aus `map_kind` in der `freemapper.toml` neben der Karte, danach aus dem Namen des
  Symbolsatzes (Groß- und Kleinschreibung egal) und dem Maßstab, wie freemapper-print sie bestimmt. Ein
  unbekannter Wert oder eine fehlerhafte Datei wird übergangen, nicht gemeldet (ADR 0038).

## [0.7.2] - 2026-11-10

### Behoben

- Purple Pen 4.0 stürzte beim Öffnen einer mit `export --ppen` geschriebenen `.ppen`-Datei ab: Ein Ziel ohne
  Beschreibungssymbol brach die Beschreibungsansicht. Der Export gibt jedem Ziel, jeder Querungsstelle und jedem
  Kartenausgabepunkt jetzt Purple Pens eigenes Symbol (14.3, 13.3, 13.6), und ein Export auf eine ältere Datei
  ergänzt fehlende. freemapper-core 0.4.2 prüft die Ausgabe tiefer gegen die Anforderungen des Laders. Das
  Beispiel `luebeck-sprint.ppen` ist neu erzeugt.

## [0.7.1] - 2026-11-10

### Behoben

- `export --ppen` schrieb Bahnen, die Purple Pen 4.0 nicht öffnete: In `<options>` fehlte das Pflichtattribut
  `description-kind`. Dateien aus 0.7.0 lassen sich nach dem nächsten Export darauf wieder laden. freemapper-core
  0.4.1 prüft alles, was der Writer schreibt, gegen die Attribute, die Purple Pens Lader verlangt. Das Beispiel
  `luebeck-sprint.ppen` ist neu erzeugt.

## [0.7.0] - 2026-11-10

### Hinzugefügt

- `freemapper-courseplan export <Projekt> --ppen <Datei> [--new]` schreibt die Einzelbahnen als Purple-Pen-Event.
  Eine vorhandene Datei ändert der Export an Ort und Stelle und lässt alles stehen, was das Projekt nicht kennt
  (Lücken in Kreisen und Strecken, Kartenwechsel, Text in Spalte F, Bahnlänge); `--new` schreibt die Datei neu.
  Der Export löscht nie: Was in der Datei steht und im Projekt fehlt, bleibt und wird als behalten gemeldet. Was
  er nicht oder anders schreibt (Mannschafts-, Staffel- und Score-Bahnen, Symbole ohne Purple-Pen-Gegenstück,
  abgeflaggte Teilstrecken nach geänderten Knickpunkten), nennt er als Hinweis. Eine neu angelegte Datei trägt er
  im Projekt als `sources.ppen` ein, wenn dort noch keine steht; für diese Datei speichert er die
  Purple-Pen-Kennungen im Projekt. Der KI-Assistent hat das Werkzeug `export_ppen`. Den Schreiber liefert
  freemapper-core v0.4.0 (`freemapper-course`). **In Purple Pen 4.0 noch nicht geöffnet** (ADR 0035).
- Das Beispiel `luebeck-sprint.ppen`; ein Test vergleicht es mit
  einem frischen Export, ein zweiter liest es wieder ein und exportiert es auf sich selbst.
- Ein Test liest den IOF-XML-Export (Lübeck-Beispiel und ein Ereignis mit Wechselpunkt) mit dem IOF-Leser von
  freemapper-course wieder ein und vergleicht Posten, Positionen, Bahnen, Reihenfolge und Nummernlagen.

### Geändert

- Die Dokumentation sagt jetzt, was geprüft ist: Der Export besteht das IOF-Schema und lässt sich wieder einlesen.
  Ein Import in OE, Purple Pen oder Condes ist nicht getestet, weil im Projekt niemand OE hat (ADR 0033, Nachtrag).

## [0.6.0] - 2026-11-09

### Hinzugefügt

- `freemapper-courseplan init <Karte> --ppen <Datei>` und `import <Projekt> --ppen <Datei> [--replace]` übernehmen
  ein Purple-Pen-Event: Posten, Beschreibungen (auf den Standard 2024 umnummeriert), Einzelbahnen, Knickpunkte,
  abgeflaggte Strecken, Nummernlagen und Sonderobjekte. Der KI-Assistent hat das Werkzeug `import_ppen`. Was das
  Modell nicht fassen kann, nennt das Programm als Hinweis. Ohne `--replace` weigert sich `import`, ein Projekt mit
  Inhalt zu überschreiben (ADR 0034).
- Posten und Bahnen merken sich ihre Purple-Pen-Kennung (`ppen_id`) für den späteren Abgleich.

### Geändert

- Die Karte liest jetzt `freemapper-omap` und die `.ppen` `freemapper-course` aus freemapper-core 0.3.0, statt
  einer eigenen Kopie. `freemapper-text` und `freemapper-rules` stehen auf demselben Stand.
- Eine verbotene Route darf aus einem Punkt bestehen, wie Purple Pen sie speichert.

## [0.5.0] - 2026-11-09

### Hinzugefügt

- `freemapper-courseplan export <Projekt> --iof-xml <Datei>` schreibt die Einzelbahnen als IOF-XML 3.0
  (`CourseData`) für die Auswertung. Der KI-Assistent hat dafür das Werkzeug `export_iof_xml`. Mannschafts-,
  Staffel- und Score-Bahnen werden übersprungen und genannt. Geopositionen und abgeflaggte Strecken fehlen noch (ADR 0033). Die
  Ausgabe ist gegen das IOF-Schema geprüft, ein Import in OE steht noch aus. Ein Beispiel liegt unter
  `examples/luebeck-sprint/course-data.xml`.

### Geändert

- Die Programmtexte kommen jetzt aus `freemapper-text` (freemapper-core 0.1.0) statt aus einer eigenen Kopie des
  Codes. Für Nutzer ändert sich nichts.
- `freemapper-rules` (freemapper-core 0.2.0) liest jetzt die Regelprofile. Der Lader prüft zusätzlich die
  Wertebereiche nach Einheit; die eingebetteten Profile bleiben unverändert.

## [0.4.0] - 2026-11-09

### Hinzugefügt

- `check` warnt, wenn der Abstand einer Postennummer zum Kreis außerhalb von 0,5 bis 5 mm liegt
  (`wkb2026.number.gap`, Werte `min_gap_mm` und `max_gap_mm`). Keine Norm nennt einen Wert, die Grenzen hat der
  Nutzer festgelegt (ADR 0032). Gespeicherte Nummern bleiben, wo sie sind; alte Abstände über 5 mm werden jetzt
  gemeldet.

### Geändert

- Die automatische Platzierung probiert Abstände vom Mindestwert des Regelprofils an in Schritten von 0,5 mm bis
  zum Höchstwert. Ein größerer Abstand in der bevorzugten Richtung geht vor einer anderen Richtung mit kleinerem
  Abstand. Ohne passende Regel bleibt es bei 0,5 mm. Neu gesetzte Nummern können daher weiter außen stehen.

## [0.3.0] - 2026-11-09

### Hinzugefügt

- `check` weist auf fast gestreckte Winkel an Posten hin: Bilden die Strecken an einem Posten einen Winkel über 170°,
  gibt es einen Hinweis (`wkb2026.leg.straight_angle_hint`). Querungsstellen bleiben außen vor.

### Geändert

- Die automatische Platzierung setzt eine Postennummer hinter den Kreis, in Verlängerung der Strecke, die zum
  Posten führt. Läuft die weiterführende Strecke dort entlang (fast gestreckter Winkel), steht die Nummer außen, an
  der Spitze des Winkels. Die Nummer deckt keine Punkt- und Liniensymbole der Karte ab, solange ein freier Platz
  bleibt; Flächen und Nordlinien (Symbol 601) darf sie überdecken. Strecken, Kreise und andere Nummern zählen
  stärker als Kartensymbole. Ist der bevorzugte Platz belegt, nimmt die Platzierung den freien Platz mit der
  geringsten Abweichung, in Schritten von 15°; die Richtung ist auf 0,1° gerundet. Neu gesetzte Nummern stehen
  daher oft anders als bisher (ADR 0031). freemapper-print baut dieselben Regeln in sein gemeinsames
  Platzierungsmodul ein.
- Der Abstand einer Postennummer (`--gap`, `gap_mm`) zählt jetzt ab der Außenkante der Kreislinie und meint
  den kürzesten Abstand zum Nummernfeld, in jeder Richtung. Bisher zählte er ab der Mitte der Kreislinie, und
  schräg zum Kreis stand die Nummer weiter weg als angegeben. freemapper-print rechnet ab seinem M3 genauso.
  Gespeicherte Nummernlagen bleiben gültig. Gerade über, unter oder neben dem Kreis rückt eine Nummer um
  0,175 mm nach außen, schräg zum Kreis bis zu 0,6 mm näher heran.

## [0.2.0] - 2026-11-09

### Hinzugefügt

- `check <PROJEKT>` prüft die Einzelbahnen gegen das Regelprofil der Veranstaltung und seine Aufsätze. Die
  Befunde stehen nach Bahnen geordnet, jeder mit Schwere, Ort, Erklärung, Kennung der Prüfregel und Quelle,
  danach eine Zusammenfassung. `--all` zeigt auch die akzeptierten Befunde mit Begründung und die übersprungenen
  Prüfregeln mit dem Grund. Eine Prüfregel, deren Filter (Disziplin, Kartenart, Druckmaßstab) nicht passt, gilt
  als übersprungen und wird so gemeldet. Mannschafts-, Staffel- und Score-Bahnen werden noch nicht geprüft. Der
  Exit-Code ist 0 ohne Befund der Schwere Fehler, 1 mit einem solchen Befund oder bei abgelehnter Prüfung und 2
  bei falschem Aufruf.
- `finding accept <PROJEKT> <REGEL> --note TEXT` akzeptiert einen Befund als gewollte Ausnahme. Den Ort gibst du
  mit `--controls 31,32`, `--leg A:3` oder `--course A` an, für einen Befund der ganzen Veranstaltung mit nichts
  davon. Wer denselben Befund noch einmal akzeptiert, ersetzt die Begründung. `finding remove` nimmt das zurück;
  einen nicht vorhandenen akzeptierten Befund lehnt es ab.
- `event profile <PROJEKT> <BASIS> [--overlay ID …]` setzt Regelprofil und Aufsätze, nachdem es sie geladen hat.
  `info` zeigt beides an.
- MCP: die Werkzeuge `check`, `accept_finding`, `remove_accepted_finding` und `set_rule_profile`. `check` gibt
  Befunde, akzeptierte Befunde und übersprungene Prüfregeln als JSON zurück, mit Maschinenfeldern und dem Text in
  der Sprache des Servers. `event_info` nennt Regelprofil und Aufsätze.
- `check` prüft jetzt Abstände auf der Karte: Posten näher beieinander als der Mindestabstand (Start und
  Querungsstellen zählen mit), Posten an ähnlichen Objekten zu nah beieinander, Posten, Start und Ziel nah am
  Kartenrand, Strecken, die durch einen anderen Posten derselben Bahn führen, und gerade Strecken durch ein
  Sperrgebiet als Warnung, dass die Optimalroute hindurchführen könnte. Abgeflaggte Strecken dürfen durch
  Sperrgebiete führen. Gebäude, Mauern, Zäune und Wasser prüft erst die spätere Routenanalyse. Jeder Befund nennt
  den gemessenen Wert und die Grenze, etwa „Posten 31 und Posten 32 liegen 12 m auseinander, gefordert sind
  mindestens 15 m“.
  Ein Paar oder ein Posten wird einmal gemeldet, auch wenn mehrere Bahnen ihn nutzen. Start und Ziel können Ort
  eines Befunds sein: `finding accept … --controls 31,S1`.
- `finding accept` lehnt einen Ort ab, an dem die Prüfregel nie einen Befund meldet, etwa `--course A` für den
  Mindestabstand, der immer zwei Posten betrifft.
- `check` prüft jetzt die Form der Strecken. Treffen sich ankommende und abgehende Strecke an einem Posten oder
  einer Querungsstelle in einem spitzen Winkel, meldet es eine Warnung unter 45° und einen Hinweis unter 90°,
  aber nur die strengere der beiden. Zwei Strecken einer Bahn, die auf mindestens 30 m höchstens 10 m
  voneinander entfernt gegenläufig verlaufen, ergeben eine Warnung, die beide Strecken nennt. Um einen Posten,
  an dem sich beide treffen, zählen die ersten 10 m nicht mit, auch in der Mitte einer Schmetterlingsschleife.
  Einen solchen Befund akzeptierst du mit beiden Strecken: `finding accept … --leg A:2 --leg A:5`.
- `check` prüft jetzt die Codes der Posten: Ein numerischer Code außerhalb von 31 bis 599 ist ein Fehler, ein
  Code, der keine Zahl ist, eine Warnung. Beide Codes eines verbotenen Paars (66 und 99, 68 und 89, 86 und 98)
  in der Veranstaltung sind ein Fehler, auch wenn sie in verschiedenen Bahnen stehen. Zwei aufeinanderfolgende
  Posten, deren Codes auf dem Kopf gleich aussehen oder sich nur durch 6 und 9 unterscheiden, ergeben eine
  Warnung. Querungsstellen, Start und Ziel haben keinen Code und zählen nicht; eine Querungsstelle zwischen zwei
  Posten trennt deren Paar nicht. Ein Posten an einem Punktsymbol, das im Postenkreis noch einmal vorkommt, ergibt
  eine Warnung, wenn Spalte C der Postenbeschreibung leer ist; Linien und Flächen werden nicht verglichen. Jeder
  Code und jedes Paar wird einmal gemeldet, auch wenn mehrere Bahnen sie nutzen.
- `check` prüft jetzt den Start. Bahnen teilen sich eine Startminute nur am selben Start. Für jeden Start ergeben
  die erwarteten Starter der Kategorien auf seinen Bahnen, geteilt durch das Startfenster, die Zahl der
  verschiedenen ersten Posten, die pro Minute nötig sind. Haben die Bahnen weniger, meldet eine Warnung am Start
  die ersten Posten, die mehrere Bahnen teilen. Ohne Startfenster wird die Prüfregel übersprungen, ein Start mit
  einer Kategorie ohne erwartete Starter mit den Namen der Kategorien. Als Hinweis wird gemeldet, wenn zwei
  Bahnen am selben Start mit verschiedenen ersten Posten in der Richtung der ersten Strecke um weniger als 30°
  abweichen, einmal je Paar erster Posten. Die Richtung führt zum ersten Knickpunkt am Start, sonst zum ersten
  Bahnpunkt.
- `check` prüft jetzt die Bahntabellen. Bei Lang-, Mittel- und Ultralang-Distanz ergibt eine Bahn, deren Länge in
  Prozent der HE-Bahn außerhalb des Bereichs ihrer Kategoriezeile liegt, eine Warnung (WKB Anlage 5); ohne
  HE-Bahn oder bei einer HE-Bahn der Länge 0 wird die Prüfregel übersprungen, bei zwei HE-Bahnen dient die erste
  als Bezug, und ein Hinweis sagt das. Eine Bahn mit leichten und schweren Kategorien (Stufen 1 und 2 gegen 3
  bis 5) ist ein Fehler, der beide Seiten nennt. Mit dem NOR-Aufsatz ergeben Leistungskilometer (Länge plus
  Anstieg × 10 / 1000) außerhalb des Ziel-Lkm der Kategoriezeile ±6 % eine Warnung, mit bis zu zwei
  Nachkommastellen; eine Bahn ohne Anstieg wird übersprungen. Eine Kategorie, die in keiner Zeile der Tabelle
  steht, überspringt die Bahn für diese Kategorie, bei der Längentabelle wie bei der NOR-Tabelle. Trifft eine
  Bahn mit ihren Kategorien mehrere Zeilen, gibt es einen Befund, der jede verletzte Zeile nennt. Eine Kategorie
  ohne Regelkategorie überspringt die Bahn und wird genannt.
- Handbuch, Kapitel 8 „Prüfen: Hinweise lesen, Ausnahmen begründen“: wie man eine Zeile von `check` liest, was
  Schwere, Exit-Code und übersprungene Prüfregeln bedeuten, wie man Ausnahmen akzeptiert und zurücknimmt und wie
  man Profil und Aufsätze wählt. Das Lübecker Beispiel zeigt in `check.de.txt` und `check.en.txt` die Ausgabe von
  `check` und einen akzeptierten Hinweis; die Projektdatei enthält ihn.
- `event start-window <PROJEKT> <MINUTEN>` setzt das Startfenster, das die Prüfung der Startkapazität braucht;
  0 lehnt es ab. `class set <PROJEKT> <KATEGORIE> [--rule-category C] [--starters N]` ändert Regelkategorie und
  erwartete Starterzahl einer Kategorie, `--no-rule-category` und `--no-starters` entfernen sie. Über MCP heißen
  die Werkzeuge `set_start_window` und `set_class`. Fehlt eine dieser Angaben, nennt `check --all` bei der
  übersprungenen Prüfregel den Befehl, der sie setzt.
- `check --all` listet unter „nicht zugeordnet“ akzeptierte Befunde, zu denen kein Befund mehr passt, etwa weil
  ein Posten oder eine Bahn entfernt wurde, mit Begründung und dem Hinweis auf `finding remove`. Die
  Zusammenfassung zählt sie, der Exit-Code bleibt davon unberührt. MCP `check` gibt sie in `unmatched` zurück.
- Eine Prüfregel, die ein Aufsatz abschaltet, steht bei `check --all` unter den übersprungenen, mit einem Grund,
  der den Aufsatz nennt: „Das Regelprofil nor-bb-2021 schaltet die Prüfregel ab“.
- `check --all` zeigt unter jedem Befund die Anmerkung seiner Prüfregel in der gewählten Sprache. Ein Wert, den
  das Programm vorschlägt, weil keine Quelle eine Zahl nennt, trägt als Quelle „Vorschlag von
  freemapper-courseplan“.

### Geändert

- Eine Strecke heißt in der Ausgabe nach ihren Enden: „Strecke 36–37“, „Strecke Start–31“, „Strecke 37–Ziel“,
  zwei Strecken „Strecken 31–32 und 35–36“. Start und Ziel heißen als Ort „Start S1“ und „Ziel F1“. Innerhalb einer
  Bahn steht die Bahn vorn, dann die Strecken in Laufrichtung. Eingegeben wird eine Strecke weiter als
  `--leg A:6`, die Strecke ab Position 6 der Bahn, wobei Querungsstellen mitzählen; die Hilfe sagt das.
- Ein akzeptierter Befund an einer Strecke speichert deren Enden (`from`, `to`). Läuft die Strecke später zwischen
  anderen Posten, meldet `check` den Befund wieder. `finding remove --leg A:6` entfernt die Ausnahme für die
  Strecke, wie sie jetzt verläuft; gibt es keine, entfernt es die älteren an dieser Position.
- Texte: Grenzen lauten „gefordert sind mindestens 15 m“, eine Strecke über einen Posten „Die Strecke führt über
  den Posten 31“ statt „0 m am Posten 31 vorbei“. Start- und Tabellenbefunde wiederholen ihren Ort nicht mehr im
  Text. Eine leere Begründung wird mit einer eigenen Meldung abgelehnt.

## [0.1.0] - 2026-11-09

### Hinzugefügt

- Erstes Beispiel: eine Sprintbahn in der Lübecker Altstadt unter `examples/luebeck-sprint`, mit Projektdatei,
  Befehlen und einer Skizze, die auch die README zeigt.
- MCP-Server: `freemapper-courseplan mcp` bietet KI-Assistenten das Bahnlegen über MCP an (stdin und stdout).
  25 Werkzeuge lesen und ändern ein Projekt: `event_info`, `list_controls|courses|specials|classes`,
  `add_control`, `move_control`, `remove_control`, `describe_control`, `set_control_number`, `add_special`,
  `remove_special`, `set_special_courses`, `add_class`, `remove_class`, `add_course`, `remove_course`,
  `set_course_controls`, `set_leg`, `set_course_details`, `place_numbers`, `set_course_number`,
  `map_features_near`, `map_extent` und `init_event`. Positionen sind Objekte mit `x` und `y` in
  Kartenmillimetern. Ein Postencode darf Text oder eine ganze Zahl sein. `set_course_controls` und
  `remove_control` nennen in `cleared_legs` die Strecken, die ihre Knickpunkte verloren haben. Jeder Aufruf lädt die Projektdatei, wendet eine Änderung an und
  speichert nur bei Erfolg. Relative Pfade lehnt der Server ab. Beschreibungen, Hinweise für den Assistenten und
  Fehlertexte kommen aus dem Katalog in der Sprache von `--lang`, `FREEMAPPER_LANG` oder dem System; Werkzeug- und
  Feldnamen bleiben Englisch. Das Handbuch hat dazu das Kapitel 3.
- Befehle für Bahnen: `course add`, `course controls`, `course leg`, `course set`, `course number`,
  `course numbers` und `course remove`. Anlegen und ändern geht nur für Einzelbahnen. `course leg --after N` zählt
  ab 1 wie auf der Karte, Querungsstellen eingeschlossen. Knickpunkte gibst du mit wiederholtem `--bend X,Y` an;
  ohne `--bend` verliert die Strecke ihre Knickpunkte, ohne `--taped` gilt sie als nicht abgeflaggt. Führt eine
  Strecke nach `course controls` oder `control remove` zu einem anderen Bahnpunkt, verliert sie Knickpunkte und
  Abflaggung, und der Befehl meldet sie in einer eigenen Zeile. So ändern alte Knickpunkte die Länge nicht mehr
  unbemerkt. `course number --after N` setzt oder löscht die Nummernlage eines Postens in einer Bahn. `course
  numbers` setzt die übrigen Postennummern so, dass sie Strecken und Kreise frei lassen; es läuft nur auf Aufruf
  und behält zentrale Nummernlagen und die der Bahn. Richtungen rechnet das Programm auf 0 bis 360 Grad um, ein
  Abstand muss größer als 0 und höchstens 10 Druckmillimeter sein. Die Ausgabe nutzt im Deutschen das
  Dezimalkomma, Eingaben behalten den Punkt.
- `info` zeigt je Bahn eine Zeile mit Postenzahl, Länge in Kilometern und Anstieg. Querungsstellen zählen nicht als
  Posten, auch nicht in der Zeile mit den Summen, die sie getrennt zählt. Die Länge folgt WKB B 7.2.5: gerade
  Linien, Umwege als Knickpunkte, abgeflaggte Strecken entlang ihrer Knickpunkte. Für Mannschafts-, Staffel- und
  Score-Bahnen steht noch keine Länge da.
- Befehle für Posten, Sonderobjekte und Kategorien: `control add|move|remove|describe|number`,
  `special add|courses|remove` und `class add|remove`. Jede Änderung wird erst geprüft und dann gespeichert;
  schlägt die Prüfung fehl, bleibt die Datei unverändert. Punkte stehen in Kartenmillimetern, mit Punkt als
  Dezimaltrenner. Das Programm lehnt Punkte außerhalb der Karte ab. `special courses <PROJEKT> <ID> (A,B | --all)`
  ordnet ein Sonderobjekt Bahnen zu. Die einzige Bahn eines Sonderobjekts lässt sich nicht entfernen; die Meldung
  sagt, was zu tun ist. Codes, IDs, Namen und die Einträge von Listen mit Kommas verlieren Leerzeichen am Rand, so
  geht `--controls "31, 32"`. `help control add` zeigt die Hilfe eines Unterbefehls. Die deutsche Hilfe nennt die
  möglichen Werte auf Deutsch, und ein ungültiger Wert führt die gültigen auf.
- Bibliothek: Bahnlegen, Bahnlänge und Postennummern. Das Programm berechnet Strecken mit Knickpunkten, die
  Länge einer Bahn bei einem Kartenmaßstab und die Nummern der Posten (Querungsstellen bekommen keine). Eine Nummer
  platziert es neben dem Kreis, ohne Strecken, Kreise oder andere Nummern zu berühren. Überdruckgrößen folgen der
  Kartenart und bleiben bei vergrößertem Druck auf der Karte gleich groß.
- Kartenindex: Das Programm sucht jedes Kartensymbol nur einmal je Symbol nach, nicht einmal je Objekt. Das
  beschleunigt das Prüfen von Punkten gegen die Karte, die Ergebnisse bleiben gleich.
- Datenmodell: Querungsstellen, IDs für Sonderobjekte, Knickpunkte und Abflaggung der Strecke vom Start sowie ein
  Druckbereich je Bahn.
- Die Projektdatei lehnt leere oder von Leerzeichen umgebene Postencodes, Sonderobjekt-IDs, Bahn- und
  Kategorienamen ab, ebenso einen Postencode, der zugleich ID eines Sonderobjekts ist, eine doppelt genannte Bahn
  in einem Sonderobjekt, Linien mit weniger als zwei Punkten und Flächen mit weniger als drei.
- Die deutschen Programmtexte nutzen die Begriffe des Glossars: Pflichtstrecke, abgeflaggte Strecke,
  Querungsstelle, Gefahrenbereich, Erste-Hilfe-Stelle, Verpflegungsstelle, verbotene Route, Nummernlage, Strecke
  und Knickpunkt.
- Programmtexte kommen aus Fluent-Dateien, eine je Sprache (`crates/freemapper-courseplan/i18n/`). Deutsch und
  Englisch sind dabei. `--lang`, sonst `FREEMAPPER_LANG`, sonst die Systemsprache bestimmt die Sprache; Hilfe und
  Meldungen richten sich danach. Eine weitere Sprache braucht nur einen neuen Ordner. Platzhalter in der
  Aufrufzeile und seltene Fehlermeldungen beim Einlesen der Kommandozeile bleiben Englisch.
- Projektdatei `*.courseplan.toml` mit Individual-, Team-, Staffel- und Score-Bahnen. Das Programm prüft sie beim
  Laden und lehnt unbekannte Schlüssel ab, damit ein Tippfehler auffällt. Wenn es die Datei speichert, bleiben
  deine Kommentare und das Layout erhalten.
- `freemapper-courseplan init <Karte>` legt aus einer Sprint- oder Schulhofkarte ein Projekt an. Titel und
  Projektdatei lassen sich mit `--title` und `--project` setzen. Waldkarten lehnt der Befehl vorerst ab.
- `freemapper-courseplan info <Projekt>` zeigt Titel, Karte, Kartenart, Posten, Bahnen je Art und Klassen.
- OOM-Karten (`.omap`) lesen. Eine Karte im alten Binärformat lehnt das Programm ab und sagt, dass man sie in
  OOM neu speichern soll.
- Projektgerüst nach dem Vorbild von freemapper-print: Rust-Workspace mit Datenmodell, Bibliothek und Programm
  `freemapper-courseplan`, CI für Linux, macOS und Windows, Release-Workflow.
- Entwurf des Designs, Glossar, die ersten Architekturentscheidungen und eine Sammlung der Regeln zur
  Bahnlegung aus deutschen und internationalen Regelwerken.
