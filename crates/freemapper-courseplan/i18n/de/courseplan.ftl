# Programmtexte von freemapper-courseplan, Deutsch (ADR 0022).
# Die Variablennamen sind in jeder Sprache gleich. Texte aus fremden Programmen
# (Parser-Meldungen der toml-Bibliothek, Fehler des Betriebssystems) kommen in $source
# und $message an und bleiben Englisch.

## Wörter, die in anderen Meldungen vorkommen

word-kind-individual = Einzelbahn
word-kind-team = Mannschaftsbahn
word-kind-relay = Staffelbahn
word-kind-forked = Gabelbahn
word-kind-score = Score-Bahn
word-what-control = Posten
word-what-course = Bahn
word-what-special-object = Sonderobjekt
word-what-class = Kategorie
word-what-control-or-special-object = Posten oder Sonderobjekt
word-what-length-override = Längenangabe
word-what-first-control-number = erste Postennummer
word-name-control-code = Postencode
word-name-special-object-id = Sonderobjekt-ID
word-name-course-name = Bahnname
word-name-class-name = Kategoriename
word-name-organizer = Veranstalter
word-name-accepted-finding-note = Begründung eines akzeptierten Befunds
word-name-sheet-text = Text des Beschreibungsblatts
word-name-custom-symbol-texts = Anzahl der Symboltexte
word-name-texts-of-a-symbol = Anzahl der Texte eines Symbols
word-name-symbol-text = Symboltext
word-name-symbol-text-language = Sprache eines Symboltexts
word-name-symbol-text-gender = Geschlecht eines Symboltexts
word-name-symbol-text-case = Fall eines Symboltexts
word-name-symbol-text-modified-case = Abgewandelter Fall eines Symboltexts
word-name-description-standard = Beschreibungsstandard
word-name-description-language = Beschreibungssprache
word-name-symbol-number = Symbolnummer
word-map-sprint = Sprintkarte
word-map-schoolyard = Schulhofkarte
word-map-forest = Waldkarte
word-symbol-set-unnamed = (ohne Namen)

## Widersprüche innerhalb einer Veranstaltung (ModelError)

error-model-duplicate-control = Posten { $code } ist mehrfach definiert
error-model-duplicate-course = Bahn { $name } ist mehrfach definiert
error-model-duplicate-class = Kategorie { $name } ist mehrfach definiert
error-model-duplicate-special-id = Die Sonderobjekt-Kennung { $id } wird mehrfach verwendet
error-model-unknown-course-in-special = Sonderobjekt { $id } gehört zur Bahn { $course }, die nicht definiert ist
error-model-unknown-control = Bahn { $course } benutzt Posten { $code }, der nicht definiert ist
error-model-fork-graph-index = Bahn { $course } hat einen Graphen aus Gabelungen und Schleifen, der auf einen fehlenden Kursposten zeigt ({ $index })
error-model-unknown-start = Bahn { $course } hat den Start { $id }, der nicht definiert ist
error-model-unknown-finish = Bahn { $course } hat das Ziel { $id }, das nicht definiert ist
error-model-team-too-small = Bahn { $course } hat die Mannschaftsgröße { $team_size }, nötig sind mindestens 2
error-model-free-control-is-mandatory = Bahn { $course } führt Posten { $code } als Wahlposten und als Pflichtposten
error-model-blank-name = { $what } "{ $value }" ist leer oder beginnt oder endet mit einem Leerzeichen
error-model-invalid-character = { $what } enthält das Steuer- oder unsichtbare Zeichen { $point }
error-model-too-long = { $what } hat { $len } Zeichen; erlaubt sind höchstens { $limit }
error-model-blank-note = Die Begründung des akzeptierten Befunds { $name } ist leer
error-model-bad-description-setting = { $what } "{ $value }" ist nicht gültig
error-model-duplicate-symbol-text = Die Symboltexte nennen das Symbol { $symbol } zweimal
error-model-code-clashes-with-special = Postencode { $code } ist auch die ID eines Sonderobjekts
error-model-duplicate-course-in-special = Sonderobjekt { $id } nennt Bahn { $course } mehrfach
error-model-too-few-points = { $kind } { $id } braucht mindestens { $needed ->
    [one] { $needed } Punkt
   *[other] { $needed } Punkte
}
error-model-too-many-points = { $kind } { $id } hat mehr als { $limit } Punkte
error-model-bad-special = Das Sonderobjekt { $id } ist ungültig: { $reason }
error-special-text-blank = der Text ist leer oder besteht nur aus Leerzeichen
error-special-text-too-long = der Text ist länger als { $max } Zeichen
error-special-text-control-character = der Text enthält ein Steuerzeichen; erlaubt sind nur Zeilenumbrüche
error-special-text-size-out-of-range = die Textgröße liegt nicht zwischen 1 und 50 mm
error-model-date-not-a-date = Das Veranstaltungsdatum { $date } ist kein Datum. Schreibe es als JJJJ-MM-TT, ohne Uhrzeit und Zeitzone
error-model-bad-course-data = Bahn { $course } hat ungültige Bahndaten: { $reason }
error-course-data-title-too-long = der Zweittitel ist länger als { $max } Zeichen
error-course-data-title-control-character = der Zweittitel enthält ein Steuerzeichen
error-course-data-title-too-many-lines = der Zweittitel hat mehr als { $max } Zeilen
error-course-data-length-out-of-range = die Längenangabe liegt nicht zwischen 1 und 200000 m
error-course-data-load-too-large = die Teilnehmerzahl ist größer als { $max }
error-course-data-first-number-out-of-range = die erste Postennummer liegt nicht zwischen 1 und 9999
error-model-bad-flag-part = Bahn { $course } hat eine ungültige Abflaggung auf der Strecke nach Position { $after }: { $reason }
error-model-bad-issue-lead = Bahn { $course }: { $code } vor dem Start ist keine Kartenausgabe
error-model-bad-issue-at = Kontrolle { $code } hat einen Ort in der Strecke, ist aber keine Kartenausgabe
error-model-bad-exchange = Bahn { $course } hat einen ungültigen Kartenwechsel bei { $code }: { $flip ->
    [flip] eine Kartenwende braucht einen Kartenwechsel
   *[mark] nur ein normaler Posten kann die Kartenwechsel-Marke tragen
}
error-flag-part-no-such-bend = ihr Knickpunkt ist kein Knickpunkt der Strecke
error-flag-part-with-taped = die Strecke ist schon als Ganzes abgeflaggt
error-model-bad-gap = Bahn { $course } hat eine ungültige Lücke bei { $site }: { $reason }
error-gap-empty = eine Lücke hat keine Ausdehnung
error-gap-not-finite = eine Lücke enthält eine Zahl, die nicht endlich ist
error-gap-out-of-range = eine Lücke liegt außerhalb des erlaubten Bereichs
error-gap-too-many = mehr als { $limit } Lücken an einer Stelle
error-gap-beyond-leg = eine Lücke endet bei { $to } mm, hinter dem Ende der Strecke von { $length } mm
error-model-unsupported-format = Das Format { $format } der Projektdatei ist neuer, als dieses Programm versteht
error-model-unknown-key-top = Unbekannter Schlüssel { $key } auf oberster Ebene
error-model-unknown-key-in = Unbekannter Schlüssel { $key } in { $table }

## Projektdateien (ProjectError)

error-project-read = { $path } lässt sich nicht lesen: { $source }
error-project-write = { $path } lässt sich nicht schreiben: { $source }
error-project-changed = { $path } hat sich geändert, seit es gelesen wurde. Es wurde nichts geschrieben
error-project-already-exists = { $path } gibt es schon. Wähle eine andere Projektdatei oder lösche die vorhandene
error-project-parse = { $path } lässt sich nicht einlesen: { $message }
error-project-serialise = { $path } lässt sich nicht erzeugen: { $message }
error-project-invalid = { $path } ist keine stimmige Veranstaltung:{ $list }

## Veranstaltung anlegen (InitError)

error-init-map = Die Karte { $path } lässt sich nicht lesen: { $source }
error-init-forest = Diese Waldkarte verwendet den Symbolsatz { $found }, für Waldkarten wird aber nur ISOM 2017-2 unterstützt (ADR 0092).
error-score-forest = Vorschlag, Entwurf und Längenprüfung für Score-Bahnen funktionieren auf Waldkarten nicht: Die Routensuche kennt weder Höhe noch Vegetationsgeschwindigkeit, ihre Zeiten würden in die Irre führen (ADR 0092). Eine von Hand gelegte Score-Bahn funktioniert; check prüft ihre Längenbänder dann nicht.
error-init-io = Der Ordner { $path } lässt sich nicht anlegen: { $source }

## Bahnen messen (CourseError)

error-course-not-supported = Bahn { $course } ist eine { $kind }. Bisher werden nur Einzelbahnen unterstützt
error-course-unknown-course = Bahn { $course } gibt es nicht
error-course-unknown-reference = Bahn { $course } nennt { $id }, das die Veranstaltung nicht definiert

## Regelprofile (RulesError)

error-rules-unknown-profile = Regelprofil { $id } gibt es nicht; verfügbar: { $list }
error-rules-not-a-base = Regelprofil { $id } ist ein Aufsatz, kein Basisprofil
error-rules-not-an-overlay = Regelprofil { $id } ist ein Basisprofil, kein Aufsatz
error-rules-overlay-for-another-base = Aufsatz { $id } ergänzt { $other }, nicht { $name }
error-rules-malformed = Regelprofil { $id } ist fehlerhaft: { $message }
error-rules-unknown-key = Prüfregel { $name } in Regelprofil { $id } hat den unbekannten Schlüssel { $key }
error-rules-unknown-rule = Aufsatz { $id } schaltet Prüfregel { $name } ab, die das Basisprofil nicht hat
error-rules-ambiguous = Mehr als eine aktive Prüfregel liefert { $key } { $value }: { $list }

## Bearbeiten (EditError)

error-edit-invalid = Mit der Änderung wäre die Veranstaltung widersprüchlich: { $errors }
error-edit-not-found = { $what } { $id } gibt es nicht
error-edit-code-taken = Posten { $code } gibt es schon
error-edit-code-taken-swap = Posten { $code } gibt es schon; mit swap tauschen die beiden Posten ihre Codes
error-edit-bad-code = Der Postencode „{ $code }“ darf keine Leerzeichen und keine Steuerzeichen enthalten
error-edit-not-visited = Bahn { $course } besucht Posten { $code } nicht
error-edit-id-taken = Sonderobjekt { $id } gibt es schon
error-edit-name-taken = Bahn { $name } gibt es schon
error-edit-outside-map = Der Punkt ({ $x }, { $y }) liegt außerhalb der Karte, die von ({ $min_x }, { $min_y }) bis ({ $max_x }, { $max_y }) reicht
error-edit-in-use = { $id } wird noch von { $courses } verwendet. Ändere zuerst diese Bahnen
error-edit-not-supported = Bahn { $course } ist keine Einzelbahn. Bisher lassen sich nur Einzel- und Score-Bahnen bearbeiten
error-edit-bad-index = Bahn { $course } hat keinen Posten an Position { $index }
error-edit-special-would-cover-all-courses = { $count ->
    [one] Bahn { $course } ist die einzige Bahn von { $specials }; ohne sie gälte { $specials } für alle Bahnen. Ordne { $specials } zuerst einer anderen Bahn zu oder lösche es
   *[other] Bahn { $course } ist die einzige Bahn von { $specials }; ohne sie gälten diese Sonderobjekte für alle Bahnen. Ordne sie zuerst einer anderen Bahn zu oder lösche sie
}
error-edit-start-or-finish-has-no-courses = Sonderobjekt { $id } ist ein Start oder Ziel; jede Bahn nennt ihren Start und ihr Ziel selbst
error-edit-no-layer = Sonderobjekt { $id } ist ein Start oder Ziel und hat keine Ebene
error-edit-order-out-of-range = Die Ebene { $to } liegt außerhalb von 1 bis { $count }
error-edit-bad-selection = Die Auswahl ist leer oder nennt ein Sonderobjekt zweimal
error-edit-unknown-rule = Prüfregel { $name } ist im Regelprofil { $id } nicht aktiv
error-edit-finding-needs-place = Befunde der Prüfregel { $name } sitzen an { $places }; nenne diesen Ort
error-edit-finding-has-one-place = Ein Befund der Prüfregel { $name } hat einen Ort: gib eine Bahn, Posten oder Strecken einer Bahn an
error-edit-finding-wrong-place = Befunde der Prüfregel { $name } betreffen { $places }, nie { $place }
error-edit-accepted-not-found = An diesem Ort gibt es keinen akzeptierten Befund der Prüfregel { $name }
error-edit-start-window-zero = Das Startfenster muss mindestens 1 Minute lang sein
error-edit-too-many-bends = Eine Strecke der Bahn { $course } darf höchstens { $limit } Knickpunkte haben
error-edit-blank-rule-category = Die Regelkategorie der Kategorie { $name } ist leer; gib eine an oder entferne sie
error-gap = Die Bahn { $course } kann diese Lücken nicht übernehmen: { $reason }
error-edit-fork = die Gabelungen und Schleifen der Bahn { $course } sind nicht gültig: { $source }
error-edit-fork-too-few-branches = eine Gabelung braucht mindestens zwei Zweige
error-edit-fork-empty-branch = ein Zweig oder Schleifenkörper braucht mindestens einen Posten
error-edit-not-forked = Bahn { $course } hat keine Gabelungen oder Schleifen
error-edit-no-such-split = Bahn { $course } hat keine Gabelung oder Schleife Nummer { $split }
error-edit-no-such-branch = Gabelung oder Schleife { $split } der Bahn { $course } hat keinen Zweig Nummer { $branch }
error-edit-fork-nested = ein Zweig der Bahn { $course } enthält eine weitere Gabelung oder Schleife; ändere oder entferne zuerst diese
error-edit-fork-issue-point = Bahn { $course } hat eine Kartenausgabe; entferne sie, bevor du Gabelungen anlegst
error-edit-map-issue-twice = Bahn { $course } hat schon eine Kartenausgabe
error-edit-map-issue-not-at-start = die Kartenausgabe gehört zum Start der Bahn { $course }: davor oder direkt danach
error-edit-no-map-issue-before-start = Bahn { $course } hat keine Kartenausgabe vor dem Start
error-edit-bad-stop-kind = { $which ->
    [add] es lässt sich nur ein Kartenwechsel oder eine Kartenausgabe hinzufügen
   *[stop] der Punkt { $code } hat nicht die Art, auf die sich diese Änderung bezieht
}
error-no-circle-gaps = Kontrolle { $code } ist eine Querungsstelle und hat keine Kreislücken
error-edit-blank-organizer = Der Veranstalter ist leer; gib einen Namen an oder entferne ihn
error-edit-bad-symbol = Das Symbol { $id } passt nicht in Spalte { $column } einer Kontrollbeschreibung; wähle ein Symbol, das diese Spalte anbietet
error-edit-no-description = { $id } ist weder Start noch Ziel und hat deshalb keine Beschreibung
error-edit-bad-sheet-text = Beschreibungsblatt: { $what } ist ungültig ({ $reason })
error-sheet-empty = der Text ist leer
error-sheet-too-long = der Text ist länger als { $max } Zeichen
error-sheet-control-character = der Text enthält ein Steuer- oder unsichtbares Zeichen; erlaubt sind nur Zeilenumbrüche
word-sheet-text = Text
word-sheet-line-before = Textzeile davor
word-sheet-line-after = Textzeile danach
word-sheet-symbol-text = Symboltext
error-edit-visit-has-no-own-text = Ein Besuch einer Bahn hat keinen eigenen Text; der Text gehört zum Posten
error-edit-map-issue-has-no-text = { $code } ist eine Kartenausgabe und nimmt keinen Text im Beschreibungsblatt auf
error-edit-bad-description-setting = Die Beschreibungseinstellung { $what } "{ $value }" ist nicht gültig
error-edit-no-symbol-text = Zu Symbol { $symbol } gibt es keinen eigenen Text, der zu entfernen wäre
error-edit-bad-column-text = Der Text der Spalte F von { $code } darf höchstens 200 Zeichen lang sein und keine Zeilenumbrüche oder Tabulatoren enthalten; ein Übergangspunkt und ein Ziel nehmen keinen Text
error-edit-not-a-text = Das Sonderobjekt { $id } ist kein Text
error-edit-image-format = Die Datei ist kein PNG-, JPEG-, GIF- oder BMP-Bild
error-edit-image-too-large = Die Bilddatei hat { $bytes } Bytes; erlaubt sind höchstens 6291456 Bytes
error-edit-not-rotatable = Das Sonderobjekt { $id } ({ $kind }) ist ein achsenparalleler Rahmen und lässt sich nicht drehen; verschiebe oder strecke es stattdessen
error-edit-not-stretchable = Das Sonderobjekt { $id } ({ $kind }) hat keine Ausdehnung und lässt sich nicht strecken; verschiebe es stattdessen
error-edit-wrong-kind = Das Sonderobjekt { $id } ist ein { $kind }; diese Änderung gilt nur für { $expected }
error-edit-flat-box = Der Beschreibungsrahmen { $id } liegt auf einer Zeile und hat keine Höhe; strecke ihn mit dem senkrechten Faktor 1
error-edit-nothing-to-change = Es gibt nichts zu ändern. Gib mindestens einen Wert an
error-course-data = Bahn { $course }: ungültige Bahndaten: { $reason }
error-flag-bend-out-of-range = Bahn { $course }: Die Abflaggung nennt Knickpunkt { $bend }, aber die Anzahl der Knickpunkte der Strecke ist { $bends }
error-not-for-score-course = Bahn { $course } ist eine Score-Bahn. Sie hat keine { $what }
error-edit-map-scale-differs = Die neue Karte ist für 1:{ $new } gezeichnet, die Veranstaltung für 1:{ $old }; eine Karte in anderem Maßstab kann die Veranstaltung nicht übernehmen
error-edit-outside-new-map = { $id } bei ({ $x }, { $y }) liegt außerhalb der neuen Karte, die von ({ $min_x }, { $min_y }) bis ({ $max_x }, { $max_y }) reicht
error-edit-nothing-to-transform = Das Ereignis hat weder Posten noch Sonderobjekt, also gibt es nichts zu verschieben
error-edit-no-extent = Das Sonderobjekt { $id } hat keine Ausdehnung; gib einen Drehpunkt an, um es zu drehen oder zu strecken
error-transform-out-of-range = eine Position läge mehr als 100000 mm vom Ursprung entfernt
error-transform-not-finite = eine Zahl ist nicht endlich
error-transform-factor-out-of-range = ein Streckfaktor muss zwischen 0,01 und 100 liegen
error-transform-no-change = beide Streckfaktoren sind 1, es würde sich nichts ändern
error-transform-angle-out-of-range = der Winkel muss zwischen -360 und 360 Grad liegen
error-transform-text-size-out-of-range = die Textgröße läge außerhalb von 1 bis 50 mm

## OOM-Karten lesen (OmapError)

error-omap-xml = Ungültiges OOM-XML: { $message }
error-omap-missing-element = Das Element <{ $name }> fehlt
error-omap-io = Lesefehler: { $message }
error-omap-binary-format = Diese Datei hat das alte Binärformat von OpenOrienteering Mapper, das dieses Programm nicht lesen kann. Öffne sie in Mapper und speichere sie als aktuelle .omap- oder .xmap-Datei neu.
error-omap-unsupported = { $message }

## Prüfen (check)

check-severity-error = Fehler
check-severity-warning = Warnung
check-severity-hint = Hinweis
check-location-event = Veranstaltung
check-location-course = Bahn { $course }
check-location-control = Posten { $code }
check-location-controls = Posten { $codes }
check-location-start = Start { $id }
check-location-finish = Ziel { $id }
check-location-leg = Bahn { $course }, Strecke { $leg }
check-location-legs = Bahn { $course }, Strecken { $legs }
check-leg-end-start = Start
check-leg-end-finish = Ziel
check-skip-training = Beim Training wird die Prüfregel nicht angewendet
check-skip-discipline = Die Prüfregel gilt nicht für { $discipline ->
        [sprint] den Sprint
        [middle] die Mitteldistanz
        [long] die Langdistanz
        [ultralong] die Ultralangdistanz
       *[other] { $discipline }
    }
check-skip-map-kind = Die Prüfregel gilt nicht für { $kind ->
        [sprint] Sprintkarten
        [schoolyard] Schulhofkarten
        [forest] Waldkarten
       *[other] Karten der Art { $kind }
    }
check-note-non-standard-scale = 1:{ $scale } ist kein normgerechter Maßstab für { $kind ->
        [sprint] Sprintkarten
        [schoolyard] Schulhofkarten
        [forest] Waldkarten
       *[other] Karten der Art { $kind }
    }. Die Bahnsymbole behalten ihre Größe im Maßstab 1:{ $base_scale }. Diese Bahn taugt nur fürs Training.
check-skip-print-scale = Keine Prüfregel dieser Art für den Druckmaßstab 1:{ $scale }
check-skip-course-kind = { $kind ->
        [team] Mannschaftsbahnen
        [relay] Staffelbahnen
       *[other] Bahnen der Art { $kind }
    } werden noch nicht geprüft
check-skip-course-unresolved = Die Bahn nennt { $id }, das die Veranstaltung nicht definiert; sie wird nicht geprüft
check-skip-class-not-mapped = Kategorie { $name } ist keiner Regelkategorie zugeordnet; class set --rule-category ordnet ihr eine zu
check-skip-climb-missing = Für die Bahn ist kein Anstieg angegeben
check-skip-needs-route-analysis = Die Regel betrifft die Laufroute, und die Routenanalyse fehlt; die gerade Linie zwischen Posten wird nicht geprüft
check-skip-value-missing = Der Prüfregel fehlt der Wert { $name }
check-skip-no-map-extent = Die Karte enthält keine Objekte und hat daher keinen Rand
check-skip-score-no-map = Die Karte hat keine Objekte, daher lassen sich keine Laufzeiten berechnen
check-skip-score-forest = Auf einer Waldkarte werden keine Laufzeiten berechnet: Die Routensuche kennt weder Höhe noch Vegetationsgeschwindigkeit
check-skip-score-travel = Laufzeiten lassen sich nicht berechnen. Der Fehlertext ist englisch: { $error }
check-skip-start-window-missing = Die Veranstaltung hat kein Startfenster; event start-window setzt es
check-skip-starters-missing = Kategorien ohne erwartete Starterzahl: { $classes }; class set --starters setzt sie
check-skip-length-no-reference = Keine Bahn gehört zur Kategorie { $category }, daher fehlt der Längentabelle die Bezugsbahn
check-skip-length-reference-empty = Die Bezugsbahn { $course } hat die Länge 0
check-skip-category-not-in-table = Kategorien, die in keiner Zeile der Tabelle stehen: { $categories }
check-skip-switched-off = Das Regelprofil { $overlay } schaltet die Prüfregel ab
check-distance-min = { $first_kind ->
        [start] Start
        [finish] Ziel
        [crossing] Querungsstelle
        [exchange] Kartenwechsel
        [issue] Kartenausgabe
       *[control] Posten
    } { $first } und { $second_kind ->
        [start] Start
        [finish] Ziel
        [crossing] Querungsstelle
        [exchange] Kartenwechsel
        [issue] Kartenausgabe
       *[control] Posten
    } { $second } liegen { $metres } m auseinander, gefordert sind mindestens { $limit } m
check-distance-similar = Posten { $first } und { $second } stehen an ähnlichen Objekten ({ $first_symbol }, { $second_symbol }) und liegen { $metres } m auseinander, gefordert sind mindestens { $limit } m
check-map-edge = { $kind ->
        [start] Start
        [finish] Ziel
        [crossing] Querungsstelle
        [exchange] Kartenwechsel
        [issue] Kartenausgabe
       *[control] Posten
    } { $id } liegt { $metres } m vom Kartenrand entfernt, gefordert sind mindestens { $limit } m
check-inside-map = { $kind ->
        [start] Start
        [finish] Ziel
        [crossing] Querungsstelle
        [exchange] Kartenwechsel
        [issue] Kartenausgabe
       *[control] Posten
    } { $id } liegt bei { $x }, { $y } mm auf der Karte außerhalb der kartierten Fläche: das nächste Kartenobjekt, Symbol { $symbol }, ist { $metres } m entfernt, erlaubt sind höchstens { $limit } m
check-map-margin = { $kind ->
        [start] Start
        [finish] Ziel
        [crossing] Querungsstelle
        [exchange] Kartenwechsel
        [issue] Kartenausgabe
       *[control] Posten
    } { $id } bei { $x }, { $y } mm ist { $metres } m vom Rand der kartierten Fläche entfernt, verlangt sind mindestens { $limit } m
check-control-dead-end = Posten { $id } liegt { $bound ->
        [atleast] mindestens { $metres } m
       *[exact] { $metres } m
    } tief in einer Sackgasse, erlaubt sind höchstens { $limit } m. Dort gibt es keine Routenwahl, der Läufer läuft eine lange Strecke hinein und wieder heraus.
check-start-finish-distance = Start { $start } und Ziel { $finish } der Bahn { $course } liegen { $metres } m auseinander. Bei Sprints liegen sie meist höchstens { $limit } m auseinander (Einstellung start_finish_max_m).
check-leg-through-control = { $metres ->
        [0] Die Strecke führt über { $stop_kind ->
            [start] den Start
            [finish] das Ziel
            [crossing] die Querungsstelle
            [exchange] den Kartenwechsel
            [issue] die Kartenausgabe
           *[control] den Posten
        } { $stop }
       *[other] Die Strecke führt { $metres } m { $stop_kind ->
            [start] am Start
            [finish] am Ziel
            [crossing] an der Querungsstelle
            [exchange] am Kartenwechsel
            [issue] an der Kartenausgabe
           *[control] am Posten
        } { $stop } vorbei, innerhalb des Kreisradius von { $limit } m
    }
check-control-in-forbidden-special = Posten { $code } steht im Sperrgebiet { $id }, bei { $x }, { $y } mm auf der Karte
check-control-in-forbidden-map = Posten { $code } steht in einer Kartenfläche mit dem Sperrgebiet-Symbol { $symbol }, bei { $x }, { $y } mm auf der Karte
check-acute-angle = Die Strecken { $stop_kind ->
        [crossing] an der Querungsstelle
        [exchange] am Kartenwechsel
        [issue] an der Kartenausgabe
       *[control] am Posten
    } { $stop } bilden einen Winkel von { $degrees }°, gefordert sind mindestens { $limit }°
check-straight-angle = Die Strecken am Posten { $stop } bilden einen Winkel von { $degrees }°, erwünscht sind höchstens { $limit }°
check-number-gap-small = Die Nummer von Posten { $stop } steht { $gap } mm vom Kreis entfernt, erwünscht sind mindestens { $limit } mm
check-number-gap-large = Die Nummer von Posten { $stop } steht { $gap } mm vom Kreis entfernt, erwünscht sind höchstens { $limit } mm
check-opposing-legs = Die beiden Strecken verlaufen auf { $metres } m gegenläufig in höchstens { $limit } m Abstand, erlaubt sind weniger als { $min_length } m
check-code-range = Der Code { $code } liegt außerhalb des erlaubten Bereichs { $min } bis { $max }
check-code-not-numeric = Der Code { $code } ist keine Zahl
check-code-pair = Die Codes { $first } und { $second } dürfen nicht beide in einer Veranstaltung vorkommen
check-code-confusable-rotated = Die Codes { $first } und { $second } sehen auf dem Kopf gleich aus und folgen aufeinander
check-code-confusable-six-nine = Die Codes { $first } und { $second } unterscheiden sich nur durch 6 und 9 und folgen aufeinander
check-same-objects-in-circle = Der Posten { $code } steht an Symbol { $symbol }, das im Postenkreis noch einmal vorkommt, und Spalte C der Postenbeschreibung ist leer
check-start-capacity = Für die Starter pro Minute braucht es { $needed } verschiedene erste Posten, belegt sind aber nur { $available }
check-start-capacity-shared = Für die Starter pro Minute braucht es { $needed } verschiedene erste Posten, belegt sind aber nur { $available }; erste Posten mehrerer Bahnen: { $shared }
check-first-leg-angle = Die ersten Strecken vom Start { $start } zu den Posten { $first } und { $second } unterscheiden sich in der Richtung nur um { $degrees }°, gefordert sind mindestens { $limit }°
check-length-table = Die Bahnlänge liegt außerhalb der Tabelle: { $rows }
check-length-table-row = { $categories }: { $percent } % der { $reference }-Bahn, erlaubt sind { $min } bis { $max } %
check-length-table-reference-twice = Die Bahnen { $courses } gehören alle zur Kategorie { $category }; Bahn { $first } dient als Bezug für die Längentabelle
check-difficulty-mix = Die Bahn mischt leichte Kategorien ({ $easy }) mit schweren ({ $hard })
check-nor-lkm = Die Bahn hat { $actual } Lkm ({ $length } km Länge, { $climb } m Anstieg) und liegt außerhalb der Empfehlung: { $rows }
check-nor-lkm-row = { $categories }: Ziel-Lkm { $target }, erlaubt sind { $min } bis { $max } Lkm
check-score-value-mismatch = Posten { $code } trägt im Code den Wert { $expected }, aber die Score-Bahn { $course } gibt ihm { $value } Punkte
check-score-value-no-code = Der Code { $code } trägt keinen Wert, denn ein Score-Code hat mindestens zwei Ziffern und endet nicht auf 0. Die Score-Bahn { $course } gibt dem Posten aber { $value } Punkte
check-score-code-alike = Die Codes { $first } und { $second } der Score-Bahn { $course } sehen auf dem Kopf gleich aus oder unterscheiden sich nur durch 6 und 9
check-score-ring = Die { $count } Posten der Score-Bahn { $course } stehen im Ring um Start und Ziel. Die größte Lücke beträgt { $gap } Grad, die Abstände streuen um { $variation } Prozent, die Reihenfolge ist also offensichtlich
check-score-obvious-order = Die Posten der Score-Bahn { $course } haben eine offensichtliche Reihenfolge. { $hull } Prozent liegen auf der äußeren Hülle, und jedes Mal zum nächsten Posten zu laufen ist nur { $excess } Prozent länger als die kürzeste gefundene Reihenfolge
check-score-length-good-below = Auf der Score-Bahn { $course } holt der gute Läufer { $percent } Prozent aller Punkte, unter dem Band von { $low } bis { $high } Prozent. Die Bahn ist zu lang
check-score-length-good-above = Auf der Score-Bahn { $course } holt der gute Läufer { $percent } Prozent aller Punkte, über dem Band von { $low } bis { $high } Prozent. Die Bahn ist zu kurz
check-score-length-very-good-misses = Auf der Score-Bahn { $course } schafft der sehr gute Läufer nicht alle Posten im Limit. { $missing } Punkte bleiben außer Reichweite
check-score-length-very-good-over = Auf der Score-Bahn { $course } braucht der sehr gute Läufer { $percent } Prozent des Limits für alle Posten
check-score-length-very-good-early = Auf der Score-Bahn { $course } holt der sehr gute Läufer alle Posten und ist nach { $percent } Prozent des Limits im Ziel, vor dem Band von { $low } bis { $high } Prozent
check-score-limit-range = Die Score-Bahn { $course } hat ein Zeitlimit von { $limit } Minuten. Üblich sind { $min } bis { $max } Minuten
check-score-penalty-pays = Die Score-Bahn { $course } zieht { $penalty } Punkte je Minute über dem Limit ab, weniger als ihr höchster Postenwert von { $highest }. Überziehen kann sich lohnen
check-score-link-self = Die Score-Bahn { $course } verbindet Posten { $code } mit sich selbst
check-score-link-not-in-course = Die Verbindung { $first }–{ $second } der Score-Bahn { $course } nennt Posten { $missing }, den die Bahn nicht hat
check-score-link-duplicate = Die Verbindung { $first }–{ $second } kommt in der Score-Bahn { $course } mehrfach vor
check-score-link-out-of-bounds = Die Gerade der Verbindung { $first }–{ $second } in der Score-Bahn { $course } quert das Sperrgebiet { $id }
check-score-link-forbidden-route = Die Gerade der Verbindung { $first }–{ $second } in der Score-Bahn { $course } quert den verbotenen Weg { $id }
check-score-link-no-choice = Die Verbindung { $first }–{ $second } in der Score-Bahn { $course } hat keine zweite Route ähnlicher Länge. Bei Absicht den Befund mit Notiz akzeptieren
check-score-mix = In der Score-Bahn { $course } sind { $hard } von { $count } Posten schwer, also { $actual } Prozent. Die Einstellung verlangt { $wanted } Prozent bei { $tolerance } Punkten Toleranz
check-score-min-gap = Die Posten { $first } und { $second } der Score-Bahn { $course } stehen { $distance } m auseinander; die Score-Einstellungen verlangen mindestens { $gap } m
check-score-high-gap = Die hochwertigen Posten { $first } und { $second } der Score-Bahn { $course } stehen { $distance } m auseinander; die Score-Einstellungen verlangen mindestens { $gap } m
check-audit-repeated-control = Bahn { $course } läuft Posten { $code } zweimal hintereinander an
check-audit-score-repeated-control = Score-Bahn { $course } führt diese Codes mehrfach auf: { $codes }
check-audit-reversed-leg = Bahn { $there } läuft von Posten { $first } zu Posten { $second }, Bahn { $back } läuft die Strecke andersherum
check-audit-unused-control = { $kind ->
    [crossing] Querungsstelle
    [exchange] Kartenwechsel
    [issue] Kartenausgabe
   *[control] Posten
} { $code } liegt auf keiner Bahn
check-audit-empty-column-d = Spalte D der Beschreibung von Posten { $code } ist leer
check-audit-empty-column-e = Spalte E der Beschreibung von Posten { $code } ist leer, obwohl Spalte F oder G ein zweites Objekt verlangt
check-audit-missing-climb = Bei Bahn { $course } fehlt die Angabe zur Steigung
check-audit-missing-punch-pattern = Posten { $code } hat keine Lochzange
check-audit-closeness = Die Posten { $first } und { $second } haben dasselbe Objekt in Spalte D ({ $symbol }) und stehen { $metres } m auseinander, also höchstens { $limit } m
check-source-claude = Vorschlag von freemapper-courseplan
check-source-user = Entscheidung des Projektinhabers

## Kommandozeile

cli-error-prefix = Fehler
cli-error-unknown-lang = Unbekannte Sprache { $value }. Verfügbar: { $available }

cli-info-title = Titel: { $value }
cli-info-date = Datum: { $value }
cli-info-organizer = Veranstalter: { $value }
cli-info-map = Karte: { $value }
cli-info-map-kind = Kartenart: { $value }
cli-info-controls = Posten: { $count }, Querungsstellen: { $crossings }
cli-info-courses = Bahnen: { $total } (einzeln { $individual }, Mannschaft { $team }, Staffel { $relay }, Score { $score })
cli-info-classes = Kategorien: { $count }

cli-about = Orientierungslauf-Bahnen auf einer OOM-Karte legen
cli-help-init = Eine Veranstaltung aus einer Karte anlegen und ihre Projektdatei schreiben
cli-help-info = Titel, Karte, Posten, Bahnen und Kategorien einer Projektdatei ausgeben
cli-arg-init-map = Die OOM-Karte (Sprint- oder Schulhofkarte)
cli-arg-init-project = Wohin die Projektdatei kommt [Standard: <Kartenordner>/<Kartenname>.courseplan.toml]
cli-arg-init-title = Titel der Veranstaltung [Standard: `title` in freemapper.toml neben der Karte, sonst der Kartenname]
cli-arg-info-project = Die Projektdatei
cli-arg-info-json = Die Antwort als JSON ausgeben, dieselbe wie beim MCP-Werkzeug event_info
cli-arg-check-json = Die Antwort als JSON ausgeben, dieselbe wie beim MCP-Werkzeug check; der Exit-Code bleibt 1, wenn ein Befund ein Fehler ist
cli-arg-init-json = Die Antwort als JSON ausgeben, dieselbe wie beim MCP-Werkzeug init_event; mit --ppen stehen auch Posten, Bahnen und Hinweise des Imports darin
cli-arg-import-json = Die Antwort als JSON ausgeben, dieselbe wie beim MCP-Werkzeug import_ppen
cli-arg-export-json = Die Antwort als JSON ausgeben, dieselbe wie beim MCP-Werkzeug des Formats; nimmt ein Format auf einmal
cli-arg-print-json = Die Antwort als JSON ausgeben, dieselbe wie beim MCP-Werkzeug print_courses
cli-arg-update-json = Mit --check das Ergebnis als JSON ausgeben: message mit dem Text des MCP-Werkzeugs check_update und update_available
cli-arg-lang = Sprache der Meldungen und der Hilfe, zum Beispiel de oder en [Standard: FREEMAPPER_LANG, sonst die Systemsprache, sonst en]
cli-arg-help = Hilfe anzeigen
cli-arg-version = Version anzeigen

cli-heading-usage = Aufruf:
cli-heading-commands = Befehle:
cli-heading-options = Optionen:
cli-heading-arguments = Argumente:
cli-help-help = Die Hilfe eines Befehls anzeigen
cli-arg-help-command = Der Befehl, dessen Hilfe angezeigt wird, mit seinen Unterbefehlen, zum Beispiel control add
cli-parse-hint = Mehr dazu mit '--help'.
cli-parse-unknown-argument = Unbekanntes Argument { $arg }
cli-parse-missing-required = Pflichtargument fehlt: { $args }
cli-parse-invalid-value = Ungültiger Wert { $value } für { $arg }
cli-parse-invalid-value-choices = Ungültiger Wert { $value } für { $arg }. Mögliche Werte: { $values }
cli-help-possible-values = mögliche Werte
cli-parse-invalid-subcommand = Unbekannter Befehl { $value }
cli-parse-missing-subcommand = Ein Befehl ist nötig
cli-parse-too-many-values = Unerwarteter Wert { $value } für { $arg }
cli-parse-argument-conflict = { $arg } lässt sich nicht zusammen mit { $other } verwenden

## Bearbeiten

cli-edit-control-added = Posten { $code } bei { $x },{ $y } angelegt
cli-edit-crossing-point-added = Querungsstelle { $code } bei { $x },{ $y } angelegt
cli-edit-control-moved = Posten { $code } nach { $x },{ $y } verschoben
cli-edit-control-moved-split = Bahn { $name }: Posten { $from } bleibt für die anderen Bahnen, wo er war; diese Bahn besucht jetzt den neuen Posten { $code } bei { $x },{ $y }
cli-edit-control-code-changed = Code von Posten { $from } auf { $to } geändert
cli-edit-control-code-swapped = Die Codes von Posten { $from } und Posten { $to } getauscht
cli-edit-code-warning-too-long = Warnung: Der Code { $code } hat mehr als 3 Zeichen
cli-edit-code-warning-leading-zero = Warnung: Der Code { $code } beginnt mit 0
cli-edit-code-warning-invertible = Warnung: Der Code { $code } wird auf dem Kopf stehend als andere Zahl gelesen
cli-arg-control-code-swap = Die Codes tauschen, wenn ein anderer Posten den neuen Code hat
cli-arg-control-code-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-control-add-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-edit-control-code-unchanged = Der Code von Posten { $from } bleibt { $to }; nichts geändert
cli-edit-control-removed = Posten { $code } entfernt
cli-edit-prune-none = Kein Posten ist unbenutzt; nichts entfernt
cli-edit-pruned = die unbenutzten Posten { $codes } entfernt
cli-edit-prune-would = würde die unbenutzten Posten { $codes } entfernen
cli-edit-renumber-none = Die Posten haben diese Codes schon; nichts geändert
cli-edit-renumbered = Posten nummeriert:
cli-edit-renumber-would = würde die Posten so nummerieren:
cli-edit-renumber-change = { $from } wird { $to }
cli-edit-control-removed-from = Posten { $code } und seine Besuche in { $courses } entfernt
cli-edit-control-described = Beschreibung von Posten { $code }: { $columns }
cli-edit-number-set = Nummer von Posten { $code }: Richtung { $direction } Grad, Abstand { $gap } mm
cli-edit-number-cleared = Nummernlage von Posten { $code } zurückgesetzt
cli-edit-special-added-at = { $kind } { $id } bei { $x },{ $y } angelegt
cli-edit-special-added-points = { $count ->
    [one] { $kind } { $id } mit 1 Punkt angelegt
   *[other] { $kind } { $id } mit { $count } Punkten angelegt
}
cli-edit-special-removed = Sonderobjekt { $id } entfernt
cli-edit-special-courses = Sonderobjekt { $id } gehört jetzt zu { $courses }
cli-edit-special-all-courses = Sonderobjekt { $id } gilt jetzt für alle Bahnen
cli-edit-no-course-names = Gib mindestens einen Bahnnamen an, oder --all für alle Bahnen
cli-edit-class-added = Kategorie { $name } angelegt
cli-edit-class-removed = Kategorie { $name } entfernt
cli-edit-class-set = Kategorie { $name } geändert
cli-edit-bad-point = { $value } ist kein Punkt. Schreibe X,Y in Kartenmillimetern, mit Punkt als Dezimaltrenner, zum Beispiel 12.5,-30
cli-edit-bad-number = { $value } ist keine Zahl. Nimm einen Punkt als Dezimaltrenner, zum Beispiel 0.5
cli-edit-bad-count = { $value } ist keine ganze Zahl
cli-edit-bad-gap = { $value } ist kein brauchbarer Abstand. Gib mehr als 0 und höchstens { $max } Druckmillimeter an
cli-edit-kind-needs-at = { $kind } ist ein einzelner Punkt. Gib --at X,Y an und kein --point
cli-edit-kind-needs-points = { $kind } wird durch Punkte gezeichnet. Gib --point X,Y (einmal je Punkt) an und kein --at
cli-edit-no-courses-for-kind = { $kind } gilt für alle Bahnen. Lass --courses weg
cli-edit-text-needs-text = { $kind } braucht seinen Text. Gib --text TEXT an
cli-edit-text-only-for-text = --text und --size-mm gehören nur zur Art Text, nicht zu { $kind }
cli-edit-special-text-set = Sonderobjekt { $id }: Text "{ $text }", Größe { $size } mm

word-empty = leer
word-f-text = F-Text
word-special-start = Start
word-special-finish = Ziel
word-special-marked-route = Pflichtstrecke
word-special-out-of-bounds = Sperrgebiet
word-special-forbidden-route = Verbotene Route
word-special-dangerous-area = Gefahrenbereich
word-special-first-aid = Erste-Hilfe-Stelle
word-special-water = Verpflegungsstelle
word-special-boundary = Grenzlinie
word-special-line = Linie
word-special-white-out = Weißfläche
word-special-text = Text
word-special-registration-mark = Passermarke
word-special-optional-crossing = optionale Querung
word-special-temporary-construction = vorübergehende Baustelle
word-special-image = Bild
word-special-rectangle = Rechteck
word-special-ellipse = Ellipse
word-special-descriptions = Beschreibungsfläche
cli-edit-special-text-style-set = Sonderobjekt { $id }: Aussehen des Textes geändert
cli-edit-special-line-style-set = Sonderobjekt { $id }: Aussehen der Linie geändert
cli-edit-kind-needs-corners = { $kind } liegt in einem Rechteck. Gib --from X,Y und --to X,Y an, aber kein --at und kein --point
cli-edit-corners-only-for-boxes = --from und --to gehören zu den Arten image, descriptions, rectangle und ellipse, nicht zu { $kind }
cli-edit-image-needs-file = { $kind } braucht seine Datei. Gib --file DATEI an
cli-edit-file-only-for-image = --file gehört zur Art image, nicht zu { $kind }
cli-edit-turn-only-for-optional-crossing = --orientation und --stretch gehören zur Art optional-crossing, nicht zu { $kind }
cli-edit-columns-only-for-descriptions = --columns gehört zur Art descriptions, nicht zu { $kind }
cli-edit-corner-radius-only-for-rectangle = --corner-radius gehört zur Art rectangle, nicht zu { $kind }

cli-help-control = Posten anlegen, verschieben, beschreiben, nummerieren und entfernen
cli-help-special = Sonderobjekte anlegen, zuordnen, gestalten und entfernen (Start, Ziel, Pflichtstrecken, Flächen, Erste Hilfe, Verpflegung, Texte, Linien, Bilder)
cli-help-class = Kategorien anlegen, ändern und entfernen
cli-help-control-add = Einen Posten anlegen
cli-help-control-move = Einen Posten verschieben
cli-help-control-code = Den Code eines Postens ändern
cli-help-control-remove = Einen Posten und seine Besuche in Einzelbahnen entfernen
cli-help-control-prune = Die Posten entfernen, die keine Bahn nutzt
cli-help-control-renumber = Die Posten automatisch nummerieren, in der Reihenfolge, in der die Einzelbahnen sie anlaufen
cli-help-control-describe = Die Beschreibungssymbole eines Postens setzen
cli-help-control-number = Den Platz der Postennummer setzen oder zurücksetzen
cli-help-special-add = Ein Sonderobjekt anlegen
cli-help-special-remove = Ein Sonderobjekt entfernen
cli-help-special-courses = Festlegen, zu welchen Bahnen ein Sonderobjekt gehört
cli-help-class-add = Eine Kategorie anlegen
cli-help-class-remove = Eine Kategorie samt ihrem Namen in allen Bahnen entfernen
cli-help-class-set = Regelkategorie oder erwartete Starterzahl einer Kategorie ändern. Gib mindestens eine Option an

cli-arg-edit-code = Code des Postens
cli-arg-control-add-at = Wohin der Posten kommt: X,Y in Kartenmillimetern
cli-arg-control-add-code = Code des neuen Postens [Standard: die niedrigste freie Zahl ab 31]
cli-arg-control-add-crossing-point = Eine Querungsstelle anlegen, die keine Nummer bekommt
cli-arg-control-move-at = Der neue Ort: X,Y in Kartenmillimetern
cli-arg-control-move-course = Den Posten nur für diese Einzelbahn verschieben; andere Bahnen, die ihn besuchen, behalten ihn an seinem Ort
cli-arg-control-move-new-code = Code des neuen Postens, wenn die Verschiebung einen abspaltet [Standard: die niedrigste freie Zahl ab 31]
cli-arg-control-move-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-control-prune-dry-run = Die Posten auflisten, die entfernt würden, und nichts ändern
cli-arg-control-prune-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-control-renumber-first = Der erste Code [Standard: 31]
cli-arg-control-renumber-keep-invertible = Auch Codes verwenden, die gedreht als andere Zahl gelesen werden (6, 9, 68 und so weiter); ohne diese Angabe werden sie übersprungen
cli-arg-control-renumber-dry-run = Die Änderungen auflisten und nichts ändern
cli-arg-control-renumber-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-control-code-from = Der bisherige Code
cli-arg-control-code-to = Der neue Code; hat ihn ein Posten schon, wird abgelehnt, außer mit --swap
cli-arg-course-rename-from = Der bisherige Name
cli-arg-course-rename-to = Der neue Name, den keine andere Bahn hat
cli-arg-course-duplicate-from = Die Bahn, die kopiert wird
cli-arg-course-duplicate-to = Der Name der Kopie, den keine andere Bahn hat
cli-arg-course-duplicate-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-course-controls-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-course-rename-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-course-remove-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-course-leg-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-course-gap-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-course-number-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-course-numbers-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-finding-accept-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-finding-remove-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-event-profile-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-event-start-window-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-event-set-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-control-describe-c = Symbol für Spalte C (IOF-Symbol-ID)
cli-arg-control-describe-d = Symbol für Spalte D (IOF-Symbol-ID)
cli-arg-control-describe-e = Symbol für Spalte E (IOF-Symbol-ID)
cli-arg-control-describe-f = Symbol für Spalte F (IOF-Symbol-ID)
cli-arg-control-describe-g = Symbol für Spalte G (IOF-Symbol-ID)
cli-arg-control-describe-h = Symbol für Spalte H (IOF-Symbol-ID)
cli-arg-control-describe-f-text = Text für Spalte F, nach dem Symbol dieser Spalte (höchstens 200 Zeichen, keine Zeilenumbrüche)
cli-arg-control-describe-clear-f-text = Den Text der Spalte F entfernen
cli-arg-control-describe-clear = Zuerst alle Spalten leeren; Spalten im selben Aufruf werden danach gesetzt
cli-arg-control-number-direction = Grad, 0 = Osten, gegen den Uhrzeigersinn; jeder Wert wird auf 0 bis 360 umgerechnet
cli-arg-control-number-gap = Abstand zwischen Kreislinie und Nummer in Druckmillimetern, mehr als 0 und höchstens 10
cli-arg-control-number-clear = Zum Standardplatz zurückkehren
cli-arg-special-add-kind = Was das Objekt ist
cli-arg-special-add-id = ID des Objekts, eindeutig unter den Sonderobjekten [Standard: die nächste freie seiner Art]
cli-arg-special-add-at = Ort einer Einzelpunkt-Art (Start, Ziel, Erste-Hilfe-Stelle, Verpflegungsstelle, Text, Passermarke, optionale Querung): X,Y in Kartenmillimetern
cli-arg-special-add-point = Ein Punkt einer Linien- oder Flächenart: X,Y in Kartenmillimetern; die Option je Punkt wiederholen, in der Reihenfolge
cli-arg-special-add-courses = Das Objekt auf diese Bahnen beschränken, durch Kommas getrennt [Standard: alle Bahnen]
cli-arg-special-add-text = Der Text eines Textobjekts; für die Art Text nötig, für die anderen nicht erlaubt
cli-arg-special-add-size-mm = Schrifthöhe eines Textobjekts auf dem Druck, 1 bis 50 Millimeter [Standard: 3]
cli-arg-special-add-from = Eine Ecke eines Bildes, einer Beschreibungsfläche, eines Rechtecks oder einer Ellipse: X,Y in Kartenmillimetern
cli-arg-special-add-to = Die gegenüberliegende Ecke eines Bildes, einer Beschreibungsfläche, eines Rechtecks oder einer Ellipse: X,Y in Kartenmillimetern
cli-arg-special-add-file = Die Bilddatei eines Bildes: PNG, JPEG, GIF oder BMP, höchstens 6 MiB; ihre Daten kommen in die Projektdatei
cli-arg-special-add-orientation = Winkel einer optionalen Querung in Grad, zur Zeichenrichtung addiert [Standard: 0]
cli-arg-special-add-stretch = Streckung einer optionalen Querung [Standard: 1]
cli-arg-special-add-columns = Spaltenzahl einer Beschreibungsfläche [Standard: die von Purple Pen]
cli-arg-special-add-corner-radius = Radius der abgerundeten Ecken eines Rechtecks, 0 bis 50 Millimeter [Standard: 0, eckig]
cli-help-special-text-style = Das Aussehen eines Textobjekts ändern: Schrift, Stärke, Rechteck und Farbe. Gib mindestens eine Option an
cli-arg-special-text-style-id = ID des Textobjekts
cli-arg-special-text-style-font = Schriftname, zum Beispiel Arial
cli-arg-special-text-style-bold = Fett, true oder false
cli-arg-special-text-style-italic = Kursiv, true oder false
cli-arg-special-text-style-auto-size = Die Größe ist die Höhe des Rechtecks, nicht der Schrift, true oder false
cli-arg-special-text-style-box-width-mm = Breite des Rechtecks in Kartenmillimetern im Druckmaßstab; braucht auch eine Höhe
cli-arg-special-text-style-box-height-mm = Höhe des Rechtecks in Kartenmillimetern im Druckmaßstab; braucht auch eine Breite
cli-arg-special-text-style-no-box = Das Rechteck entfernen
cli-arg-special-text-style-color = Farbe: black, purple, lower_purple oder cmyk:C,M,Y,K mit vier Zahlen von 0 bis 1
cli-arg-special-text-style-no-color = Zurück zur Farbe, die Purple Pen wählt
cli-help-special-line-style = Das Aussehen einer Linie, eines Rechtecks oder einer Ellipse ändern: Art, Farbe und Breite. Gib mindestens eine Option an
cli-arg-special-line-style-id = ID der Linie, des Rechtecks oder der Ellipse
cli-arg-special-line-style-kind = Wie die Linie gezeichnet wird
cli-arg-special-line-style-color = Farbe: black, purple, lower_purple oder cmyk:C,M,Y,K mit vier Zahlen von 0 bis 1
cli-arg-special-line-style-width-mm = Linienbreite in Millimetern im Druckmaßstab
cli-arg-special-line-style-gap-mm = Abstand zwischen den zwei Linien einer Doppellinie oder zwischen den Strichen, in Millimetern
cli-arg-special-line-style-dash-mm = Länge eines Strichs in Millimetern
cli-arg-special-line-style-corner-radius = Radius der abgerundeten Ecken eines Rechtecks in Millimetern, 0 bis 50
cli-arg-special-line-style-no-appearance = Das eigene Aussehen entfernen; Purple Pen zeichnet seinen Standard
cli-help-special-text = Den Text oder die Größe eines Textobjekts ändern
cli-arg-special-text-id = ID des Textobjekts
cli-arg-special-text-text = Der neue Text, höchstens 200 Zeichen; ein Zeilenumbruch ist erlaubt
cli-arg-special-text-size-mm = Die neue Schrifthöhe auf dem Druck, 1 bis 50 Millimeter
cli-arg-special-remove-id = ID des Sonderobjekts
cli-arg-special-courses-id = ID des Sonderobjekts; kein Start und kein Ziel
cli-arg-special-courses-courses = Die Bahnen, durch Kommas getrennt
cli-arg-special-courses-all = Das Objekt für alle Bahnen gelten lassen
cli-arg-class-add-name = Name der Kategorie
cli-arg-class-add-rule-category = Regelkategorie der Kategorie
cli-arg-class-add-starters = Erwartete Zahl der Starter
cli-arg-class-remove-name = Name der Kategorie
cli-arg-class-set-name = Name der Kategorie
cli-arg-class-set-rule-category = Die Regelkategorie, etwa H21 oder D-14; die Tabellenprüfungen lesen sie
cli-arg-class-set-no-rule-category = Die Regelkategorie entfernen
cli-arg-class-set-starters = Erwartete Zahl der Starter; die Prüfung der Startkapazität liest sie
cli-arg-class-set-no-starters = Die erwartete Starterzahl entfernen

## Bahnbefehle

cli-info-course = Bahn { $name }: { $controls } Posten, { $km } km, Anstieg { $climb } m
cli-info-course-override = Bahn { $name }: { $controls } Posten, { $km } km (gemessen { $measured } km), Anstieg { $climb } m
cli-info-course-title = Zweittitel: { $title }
cli-info-course-first-number = erste Postennummer: { $first }
cli-info-course-load = Teilnehmerzahl: { $load }
cli-info-course-hidden = von der Auswertung ausgeblendet
cli-info-course-score = Score-Bahn { $name }: { $controls ->
    [one] 1 Posten
   *[other] { $controls } Posten
}, { $points } Punkte, Zeitlimit { $limit } Minuten
cli-info-course-unmeasured = Bahn { $name }: { $kind }, Länge noch nicht unterstützt
word-decimal-point = ,
word-taped = abgeflaggt
word-not-taped = nicht abgeflaggt
word-yes = ja
word-place-event = die ganze Veranstaltung
word-place-course = eine Bahn
word-place-control = einen Posten
word-place-controls = zwei oder mehr Posten
word-place-leg = eine Strecke
word-place-legs = zwei oder mehr Strecken einer Bahn
word-or = oder
word-and = und
cli-edit-course-added = Bahn { $name } angelegt
cli-edit-course-removed = Bahn { $name } entfernt
cli-edit-course-renamed = Bahn { $from } in { $to } umbenannt
cli-edit-course-duplicated = Bahn { $from } nach { $to } kopiert
cli-edit-course-unchanged = Bahn { $from } behält ihren Namen; nichts geändert
cli-edit-course-controls = Bahn { $name } führt jetzt über { $codes }
cli-edit-course-set = Bahn { $name } geändert
cli-edit-course-numbers = { $count ->
    [one] 1 Postennummer auf Bahn { $name } gesetzt
   *[other] { $count } Postennummern auf Bahn { $name } gesetzt
}
cli-edit-course-numbers-none = Keine Postennummer auf Bahn { $name } gesetzt, weil jeder Posten schon seine Nummer hat; --overwrite setzt die Nummernlagen der Bahn neu
cli-edit-course-leg-start = Strecke vom Start der Bahn { $name } gesetzt: Knickpunkte { $bends }, { $taped }
cli-edit-course-leg-after = Strecke nach Position { $index } der Bahn { $name } gesetzt: Knickpunkte { $bends }, { $taped }
cli-edit-leg-flagged = { $kind ->
    [beginning] vom Anfang der Strecke bis Knickpunkt { $bend } abgeflaggt
    [end] von Knickpunkt { $bend } bis zum Ende der Strecke abgeflaggt
   *[middle] in der Mitte abgeflaggt, am Knickpunkt { $bend }
}
cli-edit-leg-flag-removed = Bahn { $name }: Teilabflaggung entfernt, weil ihr Knickpunkt nicht unter den neuen Knickpunkten ist
cli-edit-course-number-set = Bahn { $name }, Position { $index }: Nummer in Richtung { $direction } Grad, Abstand { $gap } mm
cli-edit-course-number-cleared = Bahn { $name }, Position { $index }: Nummernlage zurückgesetzt
cli-edit-leg-cleared = Bahn { $name }: Knickpunkte, Abflaggung und Lücken der Strecke nach Position { $index } entfernt, weil sie jetzt zu einem anderen Bahnpunkt führt
cli-edit-acceptance-dropped = Bahn { $name }: Akzeptierten Befund auf der Strecke { $from } nach { $to } entfernt, weil es sie nicht mehr gibt
cli-edit-start-leg-cleared = Bahn { $name }: Knickpunkte, Abflaggung und Lücken der Strecke vom Start entfernt, weil sie jetzt zu einem anderen Bahnpunkt führt

cli-help-course = Einzel- und Score-Bahnen anlegen, ändern, nummerieren und entfernen
cli-help-course-add = Eine Einzel- oder Score-Bahn anlegen
cli-help-course-controls = Die Posten einer Bahn ersetzen
cli-help-course-remove = Eine Bahn samt ihrem Namen in den Sonderobjekten entfernen
cli-help-course-rename = Eine Bahn umbenennen
cli-help-course-duplicate = Eine Bahn unter neuem Namen kopieren
cli-help-course-leg = Knickpunkte und Abflaggung einer Strecke setzen
cli-help-course-set = Kategorien, Anstieg, Druckmaßstab und Bahndaten einer Bahn ändern
cli-help-course-number = Die Nummernlage eines Postens in einer Bahn setzen oder zurücksetzen; sie geht der zentralen und der automatischen Lage vor
cli-help-course-numbers = Die Postennummern einer Bahn hinter dem Kreis platzieren, von der ankommenden Strecke aus gesehen, frei von Strecken, Kreisen sowie Punkt- und Liniensymbolen der Karte. Läuft nur auf Aufruf, also nach Änderungen an Strecken erneut aufrufen; zentrale Nummernlagen und die der Bahn bleiben. Die Nummer rückt bis zum größten Abstand des Regelprofils nach außen, bevor sie von der bevorzugten Richtung abweicht

cli-arg-edit-course = Name der Bahn
cli-arg-course-add-start = ID des Start-Sonderobjekts
cli-arg-course-add-finish = ID des Ziel-Sonderobjekts
cli-arg-course-add-controls = Codes der Posten in Laufreihenfolge, durch Kommas getrennt; eine Querungsstelle zählt als Position [Standard: keine]
cli-arg-course-add-classes = Kategorien, die die Bahn laufen, durch Kommas getrennt
cli-arg-course-add-climb = Anstieg in Metern
cli-arg-course-add-print-scale = Geplanter Druckmaßstab, zum Beispiel 3000 für 1:3000
cli-arg-course-controls-codes = Codes in Laufreihenfolge, durch Kommas getrennt. Der n-te Besuch eines Codes behält die Nummernlage des bisherigen n-ten Besuchs; seine Strecke behält Knickpunkte, Abflaggung und Lücken nur, wenn sie weiter zum selben Bahnpunkt führt
cli-arg-course-leg-from-start = Die Strecke vom Start zum ersten Posten bearbeiten
cli-arg-course-leg-after = Die Strecke nach dieser Position bearbeiten, ab 1 gezählt wie auf der Karte; Querungsstellen zählen als Positionen
cli-arg-course-leg-bend = Ein Knickpunkt der Strecke: X,Y in Kartenmillimetern; die Option je Knickpunkt wiederholen, in der Reihenfolge. Ohne --bend verliert die Strecke ihre Knickpunkte
cli-arg-course-leg-taped = Die ganze Strecke als Pflichtstrecke abflaggen. Ohne --taped entfällt die Abflaggung der ganzen Strecke; eine Teilabflaggung bleibt, solange ihr Knickpunkt wieder angegeben wird (--no-flag entfernt auch sie)
cli-arg-course-leg-flag = Nur einen Teil der Strecke abflaggen: beginning (vom Anfang bis zum Knickpunkt), end (vom Knickpunkt bis zum Ende) oder middle (am Knickpunkt). Braucht --flag-bend
cli-arg-course-leg-flag-bend = Der Knickpunkt, auf den sich --flag bezieht, ab 1 unter den --bend-Angaben gezählt
cli-arg-course-leg-no-flag = Jede Abflaggung der Strecke entfernen, auch eine Teilabflaggung
cli-arg-course-set-classes = Kategorien, die die Bahn laufen, durch Kommas getrennt
cli-arg-course-set-climb = Anstieg in Metern
cli-arg-course-set-no-climb = Den Anstieg entfernen
cli-arg-course-set-print-scale = Geplanter Druckmaßstab, zum Beispiel 3000 für 1:3000
cli-arg-course-set-no-print-scale = Den geplanten Druckmaßstab entfernen
cli-arg-course-set-secondary-title = Zweite Titelzeile der Postenbeschreibung, höchstens 200 Zeichen; | beginnt eine neue Zeile (höchstens 4 Zeilen)
cli-arg-course-set-no-secondary-title = Den Zweittitel entfernen
cli-arg-course-set-length = Anzugebende Länge in Metern, 1 bis 200000, statt der gemessenen; check rechnet weiter mit der gemessenen Länge. Nicht für Score-Bahnen
cli-arg-course-set-no-length = Die überschriebene Länge entfernen, sodass wieder die gemessene angegeben wird
cli-arg-course-set-load = Erwartete Teilnehmerzahl der Bahn, 0 bis 100000
cli-arg-course-set-no-load = Die Teilnehmerzahl entfernen
cli-arg-course-set-hide-from-reports = Die Bahn in Auswertungen weglassen; sie wird weiter geprüft, exportiert und gedruckt
cli-arg-course-set-show-in-reports = Die Bahn wieder in Auswertungen zeigen
cli-arg-course-set-first-number = Nummer des ersten Postens, 1 bis 9999; die weiteren zählen von dort hoch. Nicht für Score-Bahnen
cli-arg-course-set-json = Die Antwort als JSON ausgeben, dieselbe wie beim MCP-Werkzeug
cli-arg-course-number-after = Position des Postens in der Bahn, ab 1 gezählt wie auf der Karte; Querungsstellen zählen als Positionen
cli-arg-course-number-direction = Grad, 0 = Osten, gegen den Uhrzeigersinn; jeder Wert wird auf 0 bis 360 umgerechnet
cli-arg-course-number-gap = Abstand zwischen Kreislinie und Nummer in Druckmillimetern, mehr als 0 und höchstens 10
cli-arg-course-number-clear = Die Nummernlage der Bahn entfernen, sodass wieder die zentrale oder die automatische Lage gilt
cli-arg-course-numbers-overwrite = Auch früher gesetzte Nummernlagen der Bahn ersetzen; Posten mit zentraler Nummernlage behalten sie [Standard: behalten]

## Prüfbefehle

cli-help-check = Die Einzelbahnen gegen das Regelprofil und seine Aufsätze prüfen
cli-help-check-exit-codes =
    Exit-Code 0: kein Befund der Schwere Fehler; akzeptierte Befunde zählen nicht.
    Exit-Code 1: mindestens ein Befund der Schwere Fehler, oder die Prüfung wurde abgelehnt, etwa weil Projektdatei oder Karte nicht lesbar sind.
    Exit-Code 2: falscher Aufruf, etwa eine unbekannte Option.
cli-arg-check-all = Auch die akzeptierten Befunde mit Begründung, die nicht zugeordneten Ausnahmen, die übersprungenen Prüfregeln mit dem Grund und unter jedem Befund die Anmerkung seiner Prüfregel zeigen
cli-check-group-event = Veranstaltung:
cli-check-group-course = Bahn { $course }:
cli-check-group-print = Druck:
check-print-layout-scale = { $course } druckt im Maßstab 1:{ $scale }, aber das Layout von freemapper-print hat dafür kein Blatt; print --reset-layout --yes baut das Layout neu auf
cli-check-heading-accepted = akzeptiert:
cli-check-heading-skipped = übersprungen:
cli-check-heading-unmatched = nicht zugeordnet:
cli-check-unmatched-hint = Diese Ausnahmen passen zu keinem Befund; finding remove entfernt eine, die nicht mehr gebraucht wird
cli-check-note = Begründung: { $note }
cli-check-rule-note = Zur Prüfregel: { $note }
cli-check-summary = { $errors } Fehler, { $warnings ->
        [one] 1 Warnung
       *[other] { $warnings } Warnungen
    }, { $hints ->
        [one] 1 Hinweis
       *[other] { $hints } Hinweise
    }; { $accepted } akzeptiert, { $unmatched ->
        [0] {""}
       *[other] { $unmatched } nicht zugeordnet,{" "}
    }{ $skipped } übersprungen
cli-check-show-all = check --all zeigt auch die akzeptierten Befunde, die nicht zugeordneten Ausnahmen und die übersprungenen Prüfregeln
cli-info-rule-profile = Regelprofil: { $value }
cli-info-rule-profile-overlays = Regelprofil: { $value }, { $count ->
        [one] Aufsatz
       *[other] Aufsätze
    }: { $list }

cli-help-finding = Befunde als gewollte Ausnahme akzeptieren oder wieder melden lassen
cli-help-finding-accept = Einen Befund mit Begründung als gewollte Ausnahme akzeptieren. Gib seinen Ort so an, wie check ihn zeigt: --controls, --leg oder --course, oder nichts davon für einen Befund der ganzen Veranstaltung. Wer denselben Befund noch einmal akzeptiert, ersetzt die Begründung
cli-help-finding-remove = Einen akzeptierten Befund entfernen, damit check ihn wieder meldet. Gib ihn so an wie beim Akzeptieren
cli-arg-finding-accept-rule = Kennung der Prüfregel, wie check sie zeigt, zum Beispiel wkb2026.distance.min
cli-arg-finding-accept-controls = Die Posten des Befunds, durch Kommas getrennt
cli-arg-finding-accept-leg = Die Strecke des Befunds als Bahn:N, die Strecke, die von Position N der Bahn abgeht: Die Positionen zählen die Posten der Bahn ab 1, Querungsstellen mitgezählt, und 0 ist der Start. N ist nicht die Postennummer auf der Karte; check nennt die Strecke nach ihren Enden, zum Beispiel 36–37. Für einen Befund an zwei Strecken wiederholen: --leg A:2 --leg A:5
cli-arg-finding-accept-course = Die Bahn eines Befunds, der die ganze Bahn betrifft
cli-arg-finding-accept-note = Warum die Ausnahme gewollt ist
cli-arg-finding-remove-rule = Kennung der Prüfregel, wie check sie zeigt, zum Beispiel wkb2026.distance.min
cli-arg-finding-remove-controls = Die Posten des Befunds, durch Kommas getrennt
cli-arg-finding-remove-leg = Die Strecke des Befunds als Bahn:N, die Strecke, die von Position N der Bahn abgeht: Die Positionen zählen die Posten der Bahn ab 1, Querungsstellen mitgezählt, und 0 ist der Start. N ist nicht die Postennummer auf der Karte; check nennt die Strecke nach ihren Enden, zum Beispiel 36–37. Für einen Befund an zwei Strecken wiederholen: --leg A:2 --leg A:5. Entfernt wird zuerst die Ausnahme für die Strecke, wie sie jetzt verläuft; gibt es keine, die an dieser Position, deren Strecke sich seitdem geändert hat
cli-arg-finding-remove-course = Die Bahn eines Befunds, der die ganze Bahn betrifft
cli-finding-bad-leg = { $value } ist keine Strecke; schreibe Bahn:N, zum Beispiel A:3, wobei N eine Position in der Bahn und 0 der Start ist
cli-finding-at = bei { $location }
cli-finding-at-event = für die Veranstaltung
cli-finding-accepted = Befund { $rule } { $location } akzeptiert
cli-finding-note-replaced = Begründung des akzeptierten Befunds { $rule } { $location } ersetzt
cli-finding-removed = Akzeptierten Befund { $rule } { $location } entfernt

cli-help-event = Einstellungen der ganzen Veranstaltung: Regelprofil, Startfenster, Datum und Veranstalter
cli-help-event-profile = Basis-Regelprofil und Aufsätze setzen. Die Profile werden vorher geladen; ein unbekanntes wird mit der Liste der verfügbaren Profile abgelehnt. Ohne --overlay hat die Veranstaltung keine Aufsätze
cli-arg-event-profile-base = Das Basis-Regelprofil, zum Beispiel wkb-2026
cli-arg-event-profile-overlay = Ein Aufsatz auf das Basisprofil, zum Beispiel nor-bb-2021; für mehrere wiederholen, sie gelten in dieser Reihenfolge
cli-help-event-start-window = Das Startfenster setzen, die Minuten vom ersten bis zum letzten Start, oder mit --none entfernen. Die Prüfung der Startkapazität teilt die erwarteten Starter dadurch
cli-help-event-set = Datum und Veranstalter der Veranstaltung setzen oder entfernen. Beide gehen in den IOF-XML-Export und werden nur geschrieben, wenn sie gesetzt sind
cli-arg-event-set-date = Datum der Veranstaltung als JJJJ-MM-TT
cli-arg-event-set-organizer = Name des Veranstalters
cli-arg-event-set-no-date = Das Datum entfernen
cli-arg-event-set-no-organizer = Den Veranstalter entfernen
cli-arg-event-start-window-minutes = Minuten vom ersten bis zum letzten Start, mindestens 1
cli-event-profile-set = Regelprofil { $value } gesetzt
cli-event-start-window-set = Startfenster auf { $minutes ->
        [one] 1 Minute
       *[other] { $minutes } Minuten
    } gesetzt
cli-event-profile-set-overlays = Regelprofil { $value } mit { $count ->
        [one] dem Aufsatz
       *[other] den Aufsätzen
    } { $list } gesetzt

## Exportbefehle

cli-help-export = Die Bahnen für andere Programme in eine Datei schreiben
cli-arg-export-project = Die Projektdatei
cli-arg-export-iof-xml = Die Einzel- und Score-Bahnen als IOF-XML-3.0-CourseData für Auswertungsprogramme wie OE schreiben; eine vorhandene Datei wird ersetzt
export-iof-xml-written = { $count ->
    [one] 1 Bahn nach { $path } geschrieben
   *[other] { $count } Bahnen nach { $path } geschrieben
}
export-iof-xml-skipped = { $course } ausgelassen: Bahnart { $kind } wird nicht nach IOF XML exportiert
export-iof-xml-no-geo = die Karte hat keine nutzbare Georeferenzierung, die Posten tragen daher keine Breite und Länge, nur Kartenpositionen
export-nothing-to-do = nichts zu exportieren; nenne ein Format, zum Beispiel --iof-xml DATEI, --ppen DATEI oder --csv DATEI mit --course NAME
export-json-one-target = --json nimmt ein Format auf einmal; rufe export für jede Datei einzeln auf
error-export-iof-xml-character = Export nicht möglich: Ein Text des Ereignisses enthält das Zeichen { $point }, das XML nicht erlaubt
error-export-iof-xml-course = Bahn { $course } kann nicht exportiert werden: { $source }
error-export-overwrites-input = { $path } ist die Projektdatei oder ihre Karte, der Export würde sie überschreiben; nenne eine andere Datei
cli-arg-export-ppen = Die Einzel- und Score-Bahnen in ein Purple-Pen-Event schreiben. Der Export ändert eine vorhandene Datei an Ort und Stelle und behält alles, was das Projekt nicht geändert hat. Eine fehlende Datei legt er an und verknüpft das Projekt mit ihr, wenn es noch kein sources.ppen hat. Die Purple-Pen-Kennungen des Projekts gelten nur für die verknüpfte Datei
cli-arg-export-new = Mit --ppen die Datei von Grund auf schreiben und eine vorhandene ersetzen; ein Projekt ohne sources.ppen wird mit ihr verknüpft
export-ppen-written = { $count ->
    [one] 1 Bahn in das neue Purple-Pen-Event { $path } geschrieben
   *[other] { $count } Bahnen in das neue Purple-Pen-Event { $path } geschrieben
}
export-ppen-patched = { $count ->
    [one] 1 Bahn in das Purple-Pen-Event { $path } geschrieben
   *[other] { $count } Bahnen in das Purple-Pen-Event { $path } geschrieben
}
export-ppen-note-line = Hinweis: { $note }
export-ppen-ids-stored = { $count ->
    [one] 1 Objekt des Projekts, das keine hatte, hat eine Purple-Pen-Kennung bekommen
   *[other] { $count } Objekte des Projekts, die keine hatten, haben eine Purple-Pen-Kennung bekommen
}
export-ppen-note-course-skipped = { $course } ausgelassen: Bahnart { $kind } wird nicht nach Purple Pen exportiert
export-ppen-note-score-details-not-stored = { $course }: Zeitlimit, Abzug und Pflichtverbindungen einer Score-Bahn kennt Purple Pen nicht; sie bleiben nur im Projekt
export-ppen-note-text-box-estimated = Text { $id } ist neu und hat noch keinen Rahmen; der Rahmen wird aus Text und Größe geschätzt, und Purple Pen kann ihn neu anpassen
export-ppen-note-special-skipped = Sonderobjekt { $id } ausgelassen: { $why }
export-ppen-note-symbol-without-id = Posten { $control }, Spalte { $column }: Symbol { $id } hat in Purple Pen keine Entsprechung und wird ausgelassen
export-ppen-note-symbol-not-in-standard = Posten { $control }, Spalte { $column }: Symbol { $id } gehört nicht zum Beschreibungsstandard { $standard } der Datei, es wird ausgelassen
export-ppen-note-symbol-wrong-column = Posten { $control }, Spalte { $column }: Purple Pen bietet das Symbol { $id } in dieser Spalte nicht an, es wird ausgelassen
export-ppen-note-symbol-variant-chosen = Posten { $control }, Spalte { $column }: Purple Pen kennt für { $id } mehrere Symbole; in die Datei kommt { $written }
export-ppen-note-column-text-dropped = Posten { $control }: Purple Pen hat für den Text in Spalte F bei einer Querungsstelle oder einem Ziel kein Feld, der Text wird ausgelassen
export-ppen-note-sheet-text-adopted = { $owner }: { $what } aus der Purple-Pen-Datei übernommen, damit das Schreiben des Projekts diese Angabe nicht löscht
word-adopted-text = der Text
word-adopted-line-before = die Textzeile davor
word-adopted-line-after = die Textzeile danach
word-adopted-standard = der Beschreibungsstandard
word-adopted-language = die Beschreibungssprache
word-adopted-symbol-text = der eigene Symboltext
export-ppen-note-code-not-stored = der Code „{ $code }“ hat Leerzeichen am Rand; beim erneuten Einlesen fallen sie weg, und der Posten kommt mit einem anderen Code zurück
export-ppen-note-flagging-implied = Bahn { $course }, Strecke { $from } nach { $to }: Purple Pen flaggt diese Strecke von selbst, obwohl das Projekt sie nicht abgeflaggt hat
export-ppen-note-partial-flagging-dropped = Bahn { $course }, Strecke { $from } nach { $to }: die Knickpunkte haben sich geändert und die Flaggung beginnt oder endet nicht mehr an einem Knickpunkt, daher entfällt die Teilflaggung
export-ppen-kept-control = Posten { $code } (Purple-Pen-Kennung { $id }) steht in der Datei, aber nicht im Projekt; der Export behält ihn, weil er nie löscht
export-ppen-kept-course = Bahn { $name } (Purple-Pen-Kennung { $id }) steht in der Datei, aber nicht im Projekt; der Export behält sie, weil er nie löscht
export-ppen-kept-special = Sonderobjekt der Art { $kind } (Purple-Pen-Kennung { $id }) steht in der Datei, aber nicht im Projekt; der Export behält es, weil er nie löscht
error-export-ppen-base = das vorhandene Purple-Pen-Event { $path } lässt sich nicht ändern: { $source }
error-export-ppen-unknown-version = das Purple-Pen-Event stammt aus einer Version, die dieses Programm nicht kennt ({ $version }); es wurde nichts geschrieben
error-export-ppen-unsupported = die Bahnen lassen sich nicht in ein Purple-Pen-Event schreiben: { $what }
error-export-ppen-invalid = die Bahnen ergeben kein gültiges Purple-Pen-Event: { $what }
error-export-ppen-shared-leg = die Bahnen { $first } und { $second } zeichnen die Strecke { $from } nach { $to } verschieden, und Purple Pen kennt je Postenpaar nur eine Strecke
error-export-ppen-shared-circle-gaps = die Bahnen { $first } und { $second } geben Posten { $control } bei 1:{ $scale } verschiedene Kreislücken
error-export-ppen-limit = zu groß für ein Purple-Pen-Event: { $what }
error-export-ppen-circle-gap-limit = zu groß für ein Purple-Pen-Event: die Bahnen würden mehr als { $limit } Kreislücken aus der vorhandenen Datei übernehmen
error-export-ppen-fork = die Gabelungen und Schleifen der Bahn { $course } lassen sich nicht schreiben: { $source }
error-fork-broken = die Zweige bilden keine Gabelungen und Schleifen, die Purple Pen durchlaufen kann: jeder Zweig muss von seinem Anfang bis zur Zusammenführung laufen, und kein Posten darf zweimal vorkommen
error-fork-too-many-branches = die Bahn hat mehr als { $max } Zweige
error-fork-too-deep = Gabelungen und Schleifen sind tiefer als { $max } Ebenen verschachtelt
error-fork-unverified = { $shape } wird abgelehnt, weil kein Purple-Pen-Beispiel ihre Buchstaben bestätigt
error-fork-score = eine Score-Bahn kann keine Gabelungen oder Schleifen haben
error-fork-too-large = die Bahn ist zu groß, um sie mit den anderen zu schreiben
error-fork-control = ein Posten der Bahn ist nicht definiert oder hat keine Position
fork-shape-loop-in-loop-body = eine Schleife im Körper einer Schleife
fork-shape-two-forks-in-loop-body = zwei Gabelungen hintereinander im Körper einer Schleife
fork-shape-split-in-fork-in-loop-body = eine Gabelung oder Schleife in einer Gabelung im Körper einer Schleife
fork-shape-deep-nesting = eine tiefere Verschachtelung, als die Purple-Pen-Beispiele zeigen
fork-shape-loop-at-end = eine Schleife am Ende der Bahn
fork-shape-loop-at-start = eine Schleife am Anfang der Bahn
fork-shape-other = diese Form
error-export-ppen-ids-not-stored = { $path } geschrieben, aber das Projekt ließ sich nicht speichern und hat daher die Purple-Pen-Kennungen dieser Datei nicht: { $source }
error-export-same-target = --iof-xml und --ppen nennen dieselbe Datei { $path }; nenne zwei verschiedene Dateien
export-ppen-linked = sources.ppen nennt jetzt { $path }
word-export-why-marked-route = Purple Pen hat kein Objekt für die abgeflaggte Strecke, die Flaggung gehört dort zu den Strecken
word-export-why-forbidden-route-with-several-points = Purple Pen zeichnet eine verbotene Route nur als einzelnes Kreuz
word-export-why-no-course-left = es gehört nur zu Bahnen, die ausgelassen wurden

## Purple-Pen-Import (init --ppen, import --ppen)

cli-help-import = Posten und Bahnen eines Purple-Pen-Events (.ppen) übernehmen
cli-arg-import-project = Die Projektdatei
cli-arg-import-ppen = Das zu importierende Purple-Pen-Event; es muss für die Karte des Projekts gezeichnet sein
cli-arg-import-replace = Die Posten, Bahnen und Sonderobjekte ersetzen, die das Projekt schon hat; Kategorien und akzeptierte Befunde bleiben
cli-arg-init-ppen = Von einem Purple-Pen-Event (.ppen) ausgehen, das für diese Karte gezeichnet ist
import-ppen-done = { $controls ->
    [one] 1 Posten
   *[other] { $controls } Posten
} und { $courses ->
    [one] 1 Bahn
   *[other] { $courses } Bahnen
} aus { $path } übernommen
import-ppen-note-line = Hinweis: { $note }
import-ppen-needs-replace = { $path } hat schon Posten, Bahnen oder Sonderobjekte; mit --replace erneut aufrufen, um sie durch den Inhalt des Purple-Pen-Events zu ersetzen
error-import-ppen-read = { $path } lässt sich nicht lesen: { $source }
error-ppen-not-a-file = { $path } ist keine Datei
error-ppen-too-large = { $path } ist größer als { $limit } MB, die Grenze für ein Purple-Pen-Event
error-import-ppen-scale-mismatch = das Purple-Pen-Event ist für 1:{ $file } gezeichnet, die Karte hat 1:{ $map }; die Bahnen für den Maßstab der Karte exportieren
error-import-ppen-map-scale-unknown = das Purple-Pen-Event ist für 1:{ $file } gezeichnet, und die Karte nennt keinen Maßstab; den Maßstab in der Kartendatei setzen
error-import-ppen-outside-map = nur { $inside } von { $total } Posten liegen auf der Karte; das Event gehört zu einer anderen Karte
error-import-ppen-invalid = das Purple-Pen-Event lässt sich nicht lesen: { $source }
error-import-ppen-fit = das Purple-Pen-Event passt nicht zur Karte: { $source }
mcp-error-not-ppen = { $path } ist kein Purple-Pen-Event; diese Dateien enden auf .ppen
mcp-error-ppen-symlink = Der Verweis sources.ppen des Projekts nennt { $path }, einen symbolischen Link. Der Server folgt keinen symbolischen Links.
mcp-error-sync-ppen-invalid = Die Purple-Pen-Datei { $path } lässt sich nicht abgleichen. Sie ist kein lesbares Purple-Pen-Event oder passt nicht zur Karte des Projekts. Öffne sie in Purple Pen, um sie zu prüfen.
mcp-error-sync-invalid = Das zusammengeführte Projekt wäre ungültig, deshalb wurde nichts geschrieben. Führe den Abgleich auf der Kommandozeile aus, um die Einzelheiten zu sehen.
import-ppen-note-unknown-element = unbekannt und ausgelassen: { $what }
import-ppen-note-skipped = Bahn { $course } ausgelassen: { $why }
import-ppen-note-gaps-limited = Bahn { $course }: ein Kreis oder eine Strecke hatte mehr als { $limit } Lücken; die übrigen entfallen
import-ppen-note-unmapped-symbol = Posten { $control }, Spalte { $column }: Symbol { $id } gibt es im Standard 2024 nicht und wird ausgelassen
import-ppen-note-number-into-circle = Posten { $control }: die Nummer berührt den Kreis oder reicht hinein; die Editoren verlangen einen Abstand über 0, die Platzierung bleibt wie in der Datei
import-ppen-note-fit-scale-unchecked = das Event nennt keinen Kartenmaßstab und wurde deshalb nicht mit dem der Karte verglichen
import-ppen-note-fit-orientation-assumed = die Positionen passen mit y nach oben und mit y nach unten auf die Karte; es gilt y nach oben, prüfe die Positionen daher
import-ppen-note-fit-axis-against-format = die y-Achse im Projekt widerspricht dem Dateiformat; das Blatt kann gespiegelt gedruckt werden
import-ppen-note-fit-other = die Anpassung an die Karte meldet etwas, wofür dieses Programm keinen Text hat
export-ppen-note-course-data-adopted = Bahn { $course }: aus der Purple-Pen-Datei ins Projekt übernommen: { $field }
export-ppen-note-description-adopted = Posten, Start oder Ziel { $control }: aus der Purple-Pen-Datei ins Projekt übernommen: { $field }
export-ppen-note-description-removed = Posten, Start oder Ziel { $control }: dem Projekt fehlt, was die Purple-Pen-Datei dort hat ({ $field }), deshalb entfernt das Schreiben der Datei diese Angabe
export-ppen-note-map-issue-not-written = Bahn { $course }: die Kartenausgabe { $control } wird nicht geschrieben, weil nur eine Purple-Pen-Datei, die den Punkt schon hat, eine Kartenausgabe aufnehmen kann; die Strecke läuft daran vorbei
export-ppen-note-leg-gaps-dropped = Bahn { $course }, Strecke { $from } nach { $to }: die Knickpunkte weichen von der Purple-Pen-Datei ab, deshalb entfallen die Lücken, die die Datei auf dieser Strecke hat
export-ppen-note-circle-gaps-removed = Bahn { $course }: das Projekt hat die Kreislücken nicht, die die Purple-Pen-Datei bei { $control } hat, deshalb entfernt das Schreiben der Datei sie
export-ppen-note-leg-gaps-removed = Bahn { $course }, Strecke { $from } nach { $to }: das Projekt hat die Lücken nicht, die die Purple-Pen-Datei auf dieser Strecke hat, deshalb entfernt das Schreiben der Datei sie
export-ppen-note-linked-file-not-read = die verknüpfte Purple-Pen-Datei ließ sich nicht lesen, deshalb ersetzt die neue Datei sie, ohne etwas daraus zu übernehmen
import-ppen-note-course-value-dropped = Bahn { $course }: { $field } im Event liegt außerhalb dessen, was ein Projekt aufnimmt, und entfällt
import-ppen-note-score-details-assumed = Score-Bahn { $course }: Ein Purple-Pen-Event enthält kein Zeitlimit, keinen Abzug und keine Pflichtverbindungen; die Bahn bekommt ein Zeitlimit von { $minutes } Minuten, setze das richtige
import-ppen-note-score-points-ignored = Score-Bahn { $course }, Posten { $control }: Die Punkte weichen vom Wert ab, den der Code trägt, und entfallen; ändere den Code, um den Wert zu ändern
import-ppen-note-flag-part-dropped = Bahn { $course }: die Teilabflaggung der Strecke { $from ->
    [start] ab dem Start
   *[control] nach Posten { $control }
} entfällt, weil ihr Punkt kein Knickpunkt dieser Strecke ist oder die Strecke über einen Kartenwechsel zusammengesetzt wurde
import-ppen-note-map-issue-as-start = Kartenausgabe { $id } wurde als Start übernommen
import-ppen-note-special-without-course = ein Sonderobjekt der Art { $kind } gilt nur für ausgelassene Bahnen und entfällt auch
import-ppen-note-course-renamed = Bahn „{ $from }“ heißt im Projekt „{ $to }“; Bahnnamen sind eindeutig und haben keine Leerzeichen an den Enden
import-ppen-note-control-without-position = Posten { $control } hat keine Position und wird von keiner Bahn benutzt und entfällt
import-ppen-note-special-without-box = ein Sonderobjekt der Art { $kind } hat nur eine Ecke, braucht für seinen Rahmen aber zwei, und entfällt
import-ppen-note-image-format = ein Bild ist als { $format } bezeichnet, seine Daten haben aber ein anderes oder kein Bildformat; das Bild entfällt
import-ppen-note-special-off-map = ein Sonderobjekt der Art { $kind } hat einen Punkt außerhalb der Karte und entfällt
import-ppen-note-number-gap-clamped = Posten { $control }: die Nummer liegt weit vom Kreis; der Abstand wird auf { $max } mm gekürzt
import-ppen-note-special-course-ambiguous = ein Sonderobjekt der Art { $kind } nennt die Bahn { $name }, aber mehrere Bahnen heißen so; es gilt für alle
import-ppen-note-forked = die Bahnen { $variants } sind die Varianten der Gabelung { $family }
import-ppen-note-notes-truncated = das Event hat mehr Hinweise, als der Import aufnimmt; der Rest entfällt
import-ppen-note-sheet-text-dropped = { $what } von { $owner } entfällt: Das Projekt hält Texte von 1 bis 200 Zeichen ohne Steuerzeichen
import-ppen-note-description-setting-dropped = Beschreibungseinstellung ({ $what }) der Datei entfällt: Das Projekt kann ihren Wert nicht halten
word-description-setting-language = Sprache
word-description-setting-symbol = eigener Symboltext
word-import-why-variations = sie hat Varianten
word-import-why-alternative-controls = sie hat alternative Posten
word-import-why-score-course = Score-Bahnen werden nicht übernommen
word-import-why-no-start = sie beginnt nicht an einem Start
word-import-why-no-finish = sie endet nicht an einem Ziel
word-import-why-start-or-finish-inside-the-course = ein Start oder Ziel liegt mitten in der Bahn
word-import-why-no-name = sie hat keinen Namen
word-import-field-secondary-title = der Zweittitel
word-import-field-length = die Längenangabe
word-import-field-load = die Teilnehmerzahl
word-import-field-first-control-number = die erste Postennummer
word-import-field-hide-from-reports = das Ausblenden in Auswertungen
word-import-field-partial-flagging = die Teilabflaggung
word-import-field-circle-gaps = die Lücken in den Kreisen
word-import-field-leg-gaps = die Lücken in den Strecken
word-import-field-column-text = der Text in Spalte F
word-import-field-description = die Beschreibung
word-import-special-out-of-bounds = Sperrgebiet
word-import-special-dangerous-area = Gefahrenbereich
word-import-special-forbidden-route = verbotene Route
word-import-special-boundary = Grenze
word-import-special-marked-route = abgeflaggte Strecke
word-import-special-first-aid = Erste-Hilfe-Stelle
word-import-special-water = Verpflegungsstelle
word-import-special-text = Text
word-import-special-line = Linie
word-import-special-white-out = Abdeckung
word-import-special-registration-mark = Passermarke
word-import-special-optional-crossing-point = optionale Querung
word-import-special-temporary-construction = vorübergehende Baustelle
word-import-special-image = Bild
word-import-special-rectangle = Rechteck
word-import-special-ellipse = Ellipse
word-import-special-descriptions = Beschreibungsfläche
mcp-tool-import-ppen = Die Posten, Bahnen und Sonderobjekte eines Purple-Pen-Events (.ppen) übernehmen, das für die Karte des Projekts gezeichnet ist. Erwartet project, path (die .ppen-Datei) und replace; ohne replace darf das Projekt noch keine Posten, Bahnen oder Sonderobjekte haben, mit replace werden sie durch die des Events ersetzt, Kategorien und akzeptierte Befunde bleiben. Gibt controls, courses und notes zurück, die Texte zu dem, was ausgelassen oder geändert wurde.
mcp-param-import-ppen-path = Das Purple-Pen-Event, ein absoluter Pfad oder einer mit ~ am Anfang, mit der Endung .ppen
mcp-param-import-ppen-replace = Vorhandenes ersetzen [Standard: false]

## Abgleich mit der verknüpften Purple-Pen-Datei (sync)

cli-cmd-sync = Das Projekt mit seiner verknüpften Purple-Pen-Datei abgleichen
cli-cmd-sync-exit-codes =
    Exitcode 0: abgeglichen, oder es gab nichts zu tun.
    Exitcode 1: Konflikte bleiben offen, oder der Abgleich wurde abgelehnt. Dann wird nichts abgeglichen; nur Entscheidungen der Form SCHLÜSSEL=SEITE landen in der Projektdatei.
    Exitcode 2: falscher Aufruf, zum Beispiel eine unbekannte Option.
cli-arg-sync-project = Die Projektdatei
cli-arg-sync-dry-run = Zeigen, was der Abgleich täte, und nichts schreiben, auch keine Entscheidungen
cli-arg-sync-take = Für Konflikte eine Seite wählen. ours ist das Projekt, theirs die Purple-Pen-Datei. Eine Seite allein entscheidet jeden offenen Konflikt. SCHLÜSSEL=SEITE entscheidet einen Konflikt und bleibt in der Projektdatei gespeichert, solange andere Konflikte offen sind. Darf mehrfach vorkommen
cli-arg-sync-json = Das Ergebnis als JSON ausgeben
sync-summary =
    Abgleich mit { $path }.
    Änderungen nach Purple Pen: { $ours }
    Änderungen ins Projekt: { $theirs }
    Auf beiden Seiten gleich geändert: { $both }
sync-change-line = { $side ->
    [ours] { $key } geht nach Purple Pen: { $value }
    [theirs] { $key } kommt aus Purple Pen: { $value }
   *[both] { $key } ist auf beiden Seiten gleich geändert: { $value }
}
sync-conflict-line =
    { $key } weicht ab.
      Basis: { $base }
      Projekt: { $ours }
      Purple Pen: { $theirs }
sync-conflicts-remain = { $count ->
    [one] 1 Konflikt ist noch offen.
   *[other] { $count } Konflikte sind noch offen.
} Es wurde nichts abgeglichen. Mit --take ours oder --take theirs wählst du für alle eine Seite, mit --take SCHLÜSSEL=ours oder --take SCHLÜSSEL=theirs für einen einzelnen Konflikt.
sync-decisions-stored = { $count ->
    [one] 1 Entscheidung in { $path } gespeichert.
   *[other] { $count } Entscheidungen in { $path } gespeichert.
} Sie gelten, solange die Konflikte gleich bleiben.
sync-stale-decision = Die gespeicherte Entscheidung für { $key } passt nicht mehr, weil sich einer der Werte geändert hat. Sie wird ignoriert.
sync-nothing-to-do = Das Projekt und { $path } stimmen schon überein. Nichts zu tun.
sync-dry-run = Probelauf. Es wurde nichts geschrieben.
sync-note-deletion-kept = Posten { $control } bleibt in der Purple-Pen-Datei, obwohl das Projekt ihn gelöscht hat, weil Bahn { $course } ihn noch anläuft
sync-note-leg-change-dropped = die geänderten Knickpunkte oder die Flaggung der Strecke { $from } nach { $to } entfallen, weil keine Bahn diese Strecke mehr läuft
sync-note-new-name-taken = das neue Objekt { $from } aus Purple Pen heißt im Projekt { $to }, weil das Projekt { $from } schon vergeben hat
sync-note-base-ignored = { $why }. Ohne Basiskopie löscht der Abgleich nichts und behandelt jeden Unterschied als Konflikt
error-sync-internal = interner Fehler im Abgleich ({ $what }). Bitte melden
error-sync-take-parse = Nach --take erwartet: ours, theirs, KEY=ours oder KEY=theirs, bekommen: `{ $value }`.
error-sync-take-twice-all = --take nennt ours und theirs für alle Konflikte. Gib eine Seite an.
error-sync-take-twice-key = --take nennt zwei verschiedene Seiten für { $key }. Gib eine Seite an.
error-sync-base-unusable = Die Basiskopie { $path } lässt sich nicht als Purple-Pen-Event lesen. Lösche die Datei und führe sync erneut aus: Der Abgleich arbeitet dann ohne Basis, löscht nichts und fragt bei jedem Unterschied nach.
sync-note-first-sync = erster Abgleich dieses Projekts mit dieser Datei. Es gibt noch keine Basiskopie, deshalb löscht der Abgleich nichts und behandelt jeden Unterschied als Konflikt; er schreibt die Basiskopie, sobald er ohne offene Konflikte durchgelaufen ist
sync-note-base-repaired = ein früherer Abgleich hat die Basiskopie nicht geschrieben. Sie stimmt jetzt wieder mit der verknüpften Datei überein
sync-note-not-written = nicht nach Purple Pen geschrieben: { $note }
word-sync-why-missing = es gibt keine brauchbare Basiskopie
word-sync-why-other-link = die Basiskopie gehört zu einer anderen Purple-Pen-Datei
word-sync-why-hash = die Basiskopie passt nicht zum Hashwert in der Projektdatei
word-sync-value-deleted = gelöscht
word-sync-value-none = keine
word-sync-value-empty = leer
word-sync-value-yes = ja
word-sync-value-no = nein
word-sync-kind-control = Posten
word-sync-kind-crossing-point = Querungsstelle
word-sync-kind-map-exchange = Kartenwechsel
word-sync-kind-map-issue-point = Kartenausgabe
word-sync-kind-start = Start
word-sync-kind-finish = Ziel
error-sync-no-link = { $path } hat keine Verknüpfung mit einer Purple-Pen-Datei. Verknüpfe sie zuerst mit export --ppen DATEI oder import --ppen DATEI
error-sync-link-missing = die verknüpfte Purple-Pen-Datei { $path } existiert nicht
error-sync-changed-meanwhile = { $path } hat sich während des Abgleichs geändert, wahrscheinlich weil Purple Pen gespeichert hat. Es wurde nichts geschrieben. Starte sync erneut
error-sync-partial = der Abgleich hat { $written } geschrieben und ist dann gescheitert: { $source }. Starte sync erneut, um ihn zu beenden
error-sync-take-unknown-key = kein offener Konflikt hat den Schlüssel { $key }
error-sync-base = die Basiskopie zu { $path } lässt sich nicht einlesen: { $source }
error-sync-theirs = die verknüpfte Purple-Pen-Datei { $path } lässt sich nicht einlesen: { $source }
error-sync-export = das Projekt lässt sich für { $path } nicht als Purple-Pen-Event schreiben: { $source }
error-sync-unknown-version = { $path } stammt aus einer Purple-Pen-Version, die dieses Programm nicht kennt ({ $version }). Es wurde nichts geschrieben
error-sync-unmatched = { $count ->
    [one] der Schreiber konnte 1 Objekt von { $path } nicht zuordnen: { $list }. Es wurde nichts geschrieben
   *[other] der Schreiber konnte { $count } Objekte von { $path } nicht zuordnen: { $list }. Es wurde nichts geschrieben
}
error-sync-invalid = das zusammengeführte Event ist nicht gültig, deshalb wurde nichts geschrieben: { $errors }
error-sync-verify = die Purple-Pen-Datei ließe sich nicht als das zusammengeführte Projekt wieder einlesen ({ $list }). Es wurde nichts geschrieben

## MCP-Server (Werkzeugnamen, Parameternamen und JSON-Felder bleiben Englisch)

cli-help-mcp = Das Bahnlegen über MCP auf stdin und stdout für KI-Assistenten anbieten

mcp-instructions =
    freemapper-courseplan legt Orientierungslauf-Bahnen auf einer OOM-Karte: Posten, Start und Ziel, Kategorien,
    Bahnen und die Postennummern. Jedes Werkzeug nimmt project, die Projektdatei der Veranstaltung, als absoluten
    Pfad oder mit ~ am Anfang. init_event macht aus einer Karte eine Projektdatei. Positionen stehen in
    Kartenmillimetern im Kartenmaßstab, y zeigt nach unten, und werden als Objekte mit den Zahlen x und y
    geschrieben. Ablauf: event_info, dann map_extent und map_features_near, um Positionen zu finden, dann
    add_special für Start und Ziel, add_control für jeden Posten, add_course, place_numbers und noch einmal
    event_info, um die Länge zu lesen. Jeder Aufruf speichert seine Änderung. Eine abgelehnte Änderung lässt die
    Datei, wie sie war. Einzel- und Score-Bahnen lassen sich bearbeiten und prüfen, eine gemessene Länge haben nur Einzelbahnen. Eine
    Score-Bahn legt add_score_course an; ihre Posten setzen set_score_controls und set_control_value, ihre
    Pflichtverbindungen add_score_link und remove_score_link, Zeitlimit und Abzug set_score_course_details und die
    Punktespanne und Paces der Veranstaltung set_score_settings. score_suggest listet Postenplätze, reject_site lässt einen von da an aus (unreject_site nimmt es zurück), score_draft entwirft
    eine Score-Bahn und schreibt nur mit apply true, score_length analysiert eine vorhandene. Alle drei brauchen
    Sekunden. Mannschafts- und Staffelbahnen lassen sich noch nicht bearbeiten. check prüft die Bahnen
    gegen das Regelprofil der Veranstaltung, das set_rule_profile ändert. Manche Prüfungen brauchen das Startfenster
    (set_start_window) oder Regelkategorie und erwartete Starterzahl einer Kategorie (set_class); fehlen sie, führt
    check die Prüfregel als übersprungen. Einen Befund, den der Bahnleger so haben will, bekommt accept_finding mit
    Begründung; remove_accepted_finding nimmt das zurück. check_update sagt, ob es ein neueres freemapper-courseplan
    gibt; install_update installiert es, nur mit confirm: true, nachdem die Person zugestimmt hat, und der Assistent
    startet danach den freemapper-courseplan-Server neu.
mcp-error-relative-path = { $path } ist ein relativer Pfad. Gib einen absoluten Pfad an oder einen mit ~ am Anfang
mcp-error-not-toml = { $path } ist keine Projektdatei. Projektdateien enden auf .toml
error-import-not-map = { $path } ist keine OOM-Karte. Karten enden auf .omap oder .xmap
mcp-error-not-map = { $path } ist keine OOM-Karte. Karten enden auf .omap oder .xmap
mcp-error-not-image = { $path } ist keine Bilddatei. Bilddateien enden auf .png, .jpg, .jpeg, .gif oder .bmp
mcp-error-image-unreadable = Die Bilddatei { $path } lässt sich nicht lesen
mcp-error-kind-needs-corners = { $kind } liegt in einem Rechteck. Gib from und to an und lass at und points weg
mcp-error-corners-only-for-boxes = from und to gehören zu den Arten image, descriptions, rectangle und ellipse, nicht zu { $kind }
mcp-error-image-needs-file = { $kind } braucht seine Datei. Gib file an
mcp-error-file-only-for-image = file gehört zur Art image, nicht zu { $kind }
mcp-error-turn-only-for-optional-crossing = orientation_deg und stretch gehören zur Art optional_crossing, nicht zu { $kind }
mcp-error-columns-only-for-descriptions = columns gehört zur Art descriptions, nicht zu { $kind }
mcp-error-corner-radius-only-for-rectangle = corner_radius_mm gehört zur Art rectangle, nicht zu { $kind }
mcp-error-bad-color = Die Farbe "{ $value }" ist weder black, purple, lower_purple noch cmyk:C,M,Y,K mit vier Zahlen von 0 bis 1
mcp-error-color-and-no-color = Gib color oder no_color an, nicht beides
mcp-error-bad-line-kind = Die Linienart "{ $value }" ist weder single, double noch dashed
mcp-error-not-xml = { $path } ist keine XML-Datei. Die Exportdatei endet auf .xml
mcp-error-project-parse = { $path } ist keine gültige Projektdatei. Das erste Problem liegt in Zeile { $line }, Spalte { $column }
mcp-error-project-parse-nopos = { $path } ist keine gültige Projektdatei
mcp-error-project-changed = { $path } hat sich auf der Platte geändert, nachdem es gelesen wurde. Es wurde nichts geschrieben. Lies das Projekt neu und wiederhole die Änderung
mcp-error-map-invalid = { $path } ist keine gültige OOM-Karte
mcp-error-no-home = Dieses System hat keinen Home-Ordner. Gib einen absoluten Pfad an
mcp-error-kind-needs-at = { $kind } ist ein einzelner Punkt. Gib at an und lass points weg
mcp-error-kind-needs-points = { $kind } wird durch Punkte gezeichnet. Gib points an und lass at weg
mcp-error-text-needs-text = { $kind } braucht seinen Text. Gib text an
mcp-error-text-only-for-text = text und size_mm gehören nur zur Art text, nicht zu { $kind }
mcp-error-no-courses-for-kind = { $kind } gilt für jede Bahn. Lass courses weg
mcp-error-leg-target = Gib entweder from_start oder after an, nicht beides und nicht keins
mcp-error-no-change = Nichts zu ändern. Gib mindestens eines von classes, climb_m, no_climb, print_scale, no_print_scale, secondary_title, no_secondary_title, length_override_m, no_length_override, load, no_load, hide_from_reports und first_control_number an
mcp-error-value-and-clear = Gib entweder { $value } oder { $clear } an, nicht beides
mcp-error-flag-and-taped = Gib entweder taped oder flag an, nicht beides
mcp-error-flag-pair = flag und flag_bend gehören zusammen. Gib beide an oder keines
mcp-error-start-window-choice = Gib entweder minutes oder no_start_window an: minutes setzt das Startfenster, no_start_window entfernt es
mcp-error-event-details-choice = Gib mindestens eines von date, no_date, organizer und no_organizer an, und nie date zusammen mit no_date oder organizer zusammen mit no_organizer
mcp-error-no-class-change = Nichts zu ändern. Gib mindestens eines von rule_category, no_rule_category, expected_starters und no_expected_starters an
mcp-error-number-args = Gib direction und gap_mm zusammen an, oder clear
mcp-error-bad-gap = gap_mm { $value } liegt außerhalb des Bereichs. Gib mehr als 0 und höchstens { $max } Druckmillimeter an
mcp-error-special-courses-args = Gib entweder courses mit mindestens einem Bahnnamen an oder all mit true

mcp-tool-event-info = Überblick über die Veranstaltung: Titel, Karte und Kartenart, Kartenausdehnung, die Zahl der Posten, Sonderobjekte, Kategorien und Bahnen, und je Bahn die Posten, den Anstieg, wie viele Postennummern gesetzt sind und die Bahndaten (secondary_title, length_override_m, load, hide_from_reports, first_control_number). length_m und length_km sind die angegebene Länge: length_override_m, wenn gesetzt, sonst die gemessene, die immer in measured_length_m steht. legs nennt die Strecken einer Einzelbahn mit after (0 ist die Strecke vom Start), taped, flag und flag_bend.
mcp-tool-list-controls = Die Posten auflisten, mit Code, Art, Position in Kartenmillimetern, Beschreibungssymbolen und Nummernlage.
mcp-tool-list-courses = Die Bahnen auflisten, mit Name, Art, Start, Ziel, Posten in Laufreihenfolge, Kategorien, Anstieg, geplantem Druckmaßstab und den Bahndaten (secondary_title, length_override_m, load, hide_from_reports, first_control_number). map_issue (code, bends, gaps) ist die Kartenausgabe vor dem Start, wenn die Bahn eine hat. length_m und length_km sind die angegebene Länge: length_override_m, wenn gesetzt, sonst die gemessene, die immer in measured_length_m steht. legs nennt die Strecken einer Einzelbahn mit after (0 ist die Strecke vom Start), taped, flag und flag_bend.
mcp-tool-list-specials = Die Sonderobjekte auflisten (Start, Ziel, Pflichtstrecken, Sperrgebiete, verbotene Routen, Gefahrenbereiche, Erste-Hilfe-Stellen, Verpflegungsstellen, Grenzlinien, Linien, Weißflächen, Texte, Passermarken, optionale Querungen, vorübergehende Baustellen, Bilder, Beschreibungsflächen, Rechtecke und Ellipsen), mit Geometrie, Bahnen und Aussehen: style eines Textes, appearance einer Linie, eines Rechtecks oder einer Ellipse, corner_radius_mm eines Rechtecks, orientation_deg und stretch einer optionalen Querung, columns einer Beschreibungsfläche. Ein Bild trägt format, bytes und einen hash, nie seine Daten.
mcp-tool-list-classes = Die Kategorien auflisten, mit Regelkategorie und erwarteten Startern.
mcp-tool-report-courses = Die Einzel- und Score-Bahnen zusammenfassen: name, score (true bei einer Score-Bahn), controls (Postenbesuche ohne Querungsstellen), length_m in ganzen Metern (die Längenangabe, wenn gesetzt; null bei einer Score-Bahn und bei einer Bahn, die sich nicht bauen lässt), climb_m, load und classes. Bahnen mit ausgeblendeter Auswertung fehlen, ebenso Team- und Staffelbahnen.
mcp-tool-report-cross-reference = Welche Bahn welchen Posten anläuft. courses benennt die Spalten; jede Zeile hat den Code eines Postens und visits, je Bahn eine Liste: die Postennummern der Anläufe, leer, wenn die Bahn ihn nicht anläuft, und [0], wenn eine Score-Bahn ihn aufführt (eine Score-Bahn hat keine Reihenfolge). Bahnen mit ausgeblendeter Auswertung fehlen.
mcp-tool-report-leg-lengths = Die gemessenen Strecken der Einzelbahnen mit from, to und length_m und je Bahn min_m, max_m und mean_m, alle in ganzen Metern. Eine Querungsstelle beendet keine Strecke. Bahnen mit ausgeblendeter Auswertung fehlen.
mcp-tool-report-load = Die erwarteten Teilnehmer je Posten und je Strecke: courses, load (die Summe der Teilnehmerzahlen dieser Bahnen) und courses_without_load. Eine Strecke hat eine Richtung, und eine Querungsstelle beendet sie nicht. Eine Score-Bahn zählt bei jedem ihrer Posten, deshalb ist ein solcher Wert eine Obergrenze. Bahnen mit ausgeblendeter Auswertung fehlen.
mcp-tool-add-control = Einen Posten an einer Position in Kartenmillimetern anlegen. Ohne code gilt der niedrigste freie Code ab 31. Die Position muss auf der Karte liegen. Ein Code mit Leerzeichen oder Steuerzeichen darin wird abgelehnt. Ein Code, der länger als 3 Zeichen ist, mit 0 beginnt oder gedreht als andere Zahl gelesen wird, wird angenommen. Gibt den Code und warnings zurück, eine Liste von code and rule pairs mit der Regel too_long, leading_zero oder invertible.
mcp-tool-move-control = Einen Posten an eine neue Position in Kartenmillimetern setzen. Die Position muss auf der Karte liegen. Ohne course wandert der Posten für jede Bahn, die ihn besucht. Mit course (eine Einzelbahn) geht nur diese Bahn an die neue Position: Besuchen auch andere Bahnen den Posten, entsteht an der Position ein neuer Posten mit dem nächsten freien Code oder new_code, mit einer Kopie von Beschreibung und Nummernlage des Originals; er ersetzt in dieser Bahn jeden Besuch des Originals, die anderen Bahnen behalten das Original. Einen Posten, den nur diese Bahn besucht, setzt der Aufruf einfach um. Besucht eine Wertungs-, Team- oder Staffelbahn den Posten, lehnt er course ab. Liefert code (nach einer Teilung der neue Code), split, cleared_legs (die Strecken, die Knicke, Markierung und Lücken verloren, weil sie jetzt zu oder von einem anderen Halt führen) und dropped_acceptances.
mcp-tool-set-control-code = Den Code eines Postens ändern. Die Bahnen, die akzeptierten Befunde und jede andere Stelle, die den Posten nennt, ziehen mit. In einer Score-Bahn übernimmt der Posten den Wert, den sein neuer Code trägt; ein Code ohne Wert lässt den alten Wert stehen. Der neue Code darf nicht leer sein, kein Leerzeichen und kein Steuerzeichen enthalten und ist höchstens 64 Zeichen lang. Hat ihn ein anderer Posten, wird der Aufruf abgelehnt, außer swap ist true; dann tauschen die beiden Posten ihre Codes überall, und swapped_with nennt den anderen Code. Gibt from, code und warnings zurück (wie add_control sie liefert).
mcp-tool-remove-control = Einen Posten samt seinen Besuchen in Einzelbahnen entfernen. Das Ergebnis nennt die Bahnen, die er verlassen hat, und in cleared_legs die Strecken, die Knickpunkte, Abflaggung und Lücken verloren haben, weil sie jetzt zu einem anderen Bahnpunkt führen.
mcp-tool-remove-unused-controls = Jeden Posten entfernen, den keine Bahn nutzt, Querungsstellen eingeschlossen. Ein Posten, den eine Score-, Team- oder Staffelbahn nutzt, gilt als benutzt. Start und Ziel bleiben. Mit dry_run listet der Aufruf die Posten auf und entfernt nichts. Gibt dry_run und removed zurück, die Liste der Codes.
mcp-tool-renumber-controls = Den Posten neue Codes geben, in der Reihenfolge, in der die Einzelbahnen sie anlaufen: start (Standard 31), dann die nächste Zahl und so weiter. Posten, die keine Einzelbahn anläuft, folgen in ihrer bisherigen Reihenfolge. Eine Querungsstelle behält ihren Code, und kein Posten bekommt diesen Code. Codes, die gedreht als andere Zahl gelesen werden (6, 9, 68 und so weiter), werden übersprungen, außer keep_invertible ist true. Der Aufruf wird abgelehnt, wenn eine Score-, Team- oder Staffelbahn einen Posten nutzt, weil der Code eines Score-Postens seinen Wert trägt. Mit dry_run listet der Aufruf die Änderungen auf und schreibt nichts. Gibt dry_run und changes zurück, eine Liste von from- und to-Paaren ohne die Posten, die ihren Code behalten.
mcp-tool-describe-control = Die Beschreibungssymbole eines Postens setzen, Spalte C bis H, als IOF-Symbol-IDs. Spalten, die du weglässt, behalten ihr Symbol. f_text setzt den freien Text der Spalte F (höchstens 200 Zeichen, keine Zeilenumbrüche; ein leerer Text löscht ihn); er ist vom Symbol der Spalte F getrennt. clear leert zuerst alle Spalten und den Text.
mcp-tool-set-control-number = Festlegen, wo die Nummer eines Postens steht, als Richtung in Grad (0 = Osten, gegen den Uhrzeigersinn) und Abstand zwischen Kreislinie und Nummer in Druckmillimetern. clear stellt den Standardplatz wieder her.
mcp-tool-add-special = Ein Sonderobjekt anlegen. Start, Ziel, Erste-Hilfe-Stelle, Verpflegungsstelle, Text, Passermarke und optionale Querung sind ein einzelner Punkt (at). Pflichtstrecke, verbotene Route, Sperrgebiet, Gefahrenbereich, Grenzlinie, Linie, Weißfläche und vorübergehende Baustelle werden durch Punkte gezeichnet (points; Grenzlinie und Linie brauchen 2, Weißfläche und Baustelle 3). Ein Bild, eine Beschreibungsfläche, ein Rechteck und eine Ellipse liegen zwischen zwei Ecken (from und to); ein Bild braucht außerdem file, eine Beschreibungsfläche nimmt columns, ein Rechteck nimmt corner_radius_mm (0 bis 50). Rechteck und Ellipse haben keine Füllung und drehen sich nicht; ihr Aussehen setzt set_line_appearance. Eine optionale Querung nimmt orientation_deg und stretch. Ein Text braucht außerdem text und nimmt size_mm. Die id ist freiwillig; ohne sie bekommt das Objekt die nächste freie seiner Art (T1, RM1, IMG1, RECT1, ELLIPSE1 und so weiter). Gibt die id zurück.
mcp-tool-remove-special = Ein Sonderobjekt anhand seiner id entfernen. Ein Start oder Ziel, den eine Bahn nutzt, lässt sich nicht entfernen.
mcp-tool-set-special-courses = Festlegen, zu welchen Bahnen ein Sonderobjekt gehört: eine Liste von Bahnnamen oder all mit true für alle Bahnen. Nicht für Start und Ziel. remove_course entfernt die einzige Bahn eines Sonderobjekts nicht, also hier zuerst erweitern oder umhängen.
mcp-tool-set-special-text = Den Text, die Schrifthöhe oder beides eines Textobjekts ändern. Gib text oder size_mm an, mindestens eins. Nur für Objekte der Art text.
mcp-tool-set-text-style = Das Aussehen eines Textobjekts ändern: font, bold, italic, auto_size, das Rechteck (box_width_mm und box_height_mm zusammen, oder no_box) und die Farbe (color oder no_color). Gib mindestens ein Feld an; weggelassene Felder bleiben. Nur für Objekte der Art text. Gibt id und den gespeicherten Stil zurück.
mcp-tool-set-line-appearance = Das Aussehen einer Linie, eines Rechtecks oder einer Ellipse ändern: kind (single, double oder dashed), color, width_mm, gap_mm und dash_mm, corner_radius_mm (nur Rechteck) oder no_appearance, um das eigene Aussehen zu entfernen. Ein Objekt ohne eigenes Aussehen beginnt beim Standard von Purple Pen (einfach, purpur, 0,35 mm). Gib mindestens ein Feld an. Nur für Objekte der Art line, rectangle oder ellipse. Gibt id und das gespeicherte Aussehen zurück, null wenn es keines gibt; ein Rechteck gibt außerdem corner_radius_mm zurück.
mcp-tool-add-class = Eine Kategorie anlegen.
mcp-tool-remove-class = Eine Kategorie samt ihrem Namen in allen Bahnen entfernen.
mcp-tool-set-class = Regelkategorie oder erwartete Starterzahl einer Kategorie ändern. Weggelassene Parameter bleiben, wie sie sind; no_rule_category und no_expected_starters entfernen den Wert. Die Tabellenprüfungen lesen die Regelkategorie, die Prüfung der Startkapazität die erwartete Starterzahl.
mcp-tool-add-course = Eine Einzelbahn aus Start, Ziel und den Postencodes in Laufreihenfolge anlegen. Start und Ziel sind IDs von Sonderobjekten.
mcp-tool-remove-course = Eine Bahn samt ihrem Namen bei den Sonderobjekten entfernen.
mcp-tool-rename-course = Eine Bahn umbenennen. Die Bahnlisten der Sonderobjekte und die akzeptierten Befunde ziehen mit. Der neue Name muss frei sein, darf nicht leer sein, keine Leerzeichen am Anfang oder Ende haben und höchstens 200 Zeichen lang sein.
mcp-tool-duplicate-course = Eine Einzel- oder Score-Bahn unter neuem Namen kopieren. Die Kopie hat dieselben Posten, Strecken mit Knicken, Abflaggung und Lücken, Höhenmeter, Druckmaßstab, Bahndaten und Nummernlagen. Sie hat keine Kategorien, weil eine Kategorie zu einer Bahn gehört, und übernimmt keine akzeptierten Befunde. Sie kommt zu jedem Sonderobjekt, das das Original nennt; ein Objekt für alle Bahnen bleibt eines. Der neue Name muss frei sein, nicht leer, ohne Leerzeichen an den Enden und höchstens 200 Zeichen lang. Team- und Staffelbahnen werden abgelehnt. Gibt from und name zurück.
mcp-tool-set-course-controls = Die Posten einer Bahn ersetzen. Der n-te Besuch eines Codes behält die Nummernlage des n-ten Besuchs davor. Eine Strecke behält Knickpunkte, Abflaggung und Lücken nur, solange sie zum selben nächsten Bahnpunkt führt; das Ergebnis nennt die geleerten Strecken in cleared_legs mit course und after (0 ist die Strecke vom Start).
mcp-tool-set-leg = Knickpunkte und Abflaggung einer Strecke einer Einzelbahn setzen: die Strecke vom Start (from_start) oder die nach einer Position (after, ab 1 wie auf der Karte gezählt, Querungsstellen zählen mit). Ohne bends verliert die Strecke ihre Knickpunkte. taped flaggt die ganze Strecke ab, flag mit flag_bend einen Teil davon. Ohne beides entfällt die Abflaggung der ganzen Strecke, und eine Teilabflaggung bleibt, wenn ihr Knickpunkt unter den neuen ist; sonst wird sie entfernt und flag_removed ist true.
mcp-tool-set-course-details = Die Bahndaten einer Einzel- oder Score-Bahn ändern: Kategorien, Anstieg, geplanter Druckmaßstab, Zweittitel, überschriebene Länge, Teilnehmerzahl, Ausblenden aus Auswertungen und erste Postennummer. Score-Bahnen nehmen weder eine überschriebene Länge noch eine erste Postennummer. Weggelassene Parameter bleiben, wie sie sind. Die Antwort nennt die gespeicherten Werte.
mcp-tool-place-numbers = Die Postennummern einer Bahn hinter dem Kreis setzen, von der ankommenden Strecke aus gesehen, frei von Strecken, Kreisen, anderen Nummern sowie Punkt- und Liniensymbolen der Karte. Gibt zurück, wie viele Nummern es gesetzt hat. Läuft nur auf Aufruf, also nach Änderungen an Strecken erneut aufrufen. Ein Posten mit zentraler Nummernlage (set_control_number) behält sie, und Nummernlagen der Bahn (set_course_number) bleiben, außer overwrite ist true. Die Nummer rückt bis zum größten Abstand des Regelprofils nach außen, bevor sie von der bevorzugten Richtung abweicht.
mcp-tool-set-course-number = Die Nummernlage eines Postens in einer Einzelbahn setzen oder zurücksetzen, an einer Position ab 1 gezählt wie auf der Karte (Querungsstellen eingeschlossen). Sie geht der zentralen Lage aus set_control_number und place_numbers vor. Richtung in Grad (0 = Osten, gegen den Uhrzeigersinn), Abstand zwischen Kreislinie und Nummer in Druckmillimetern, mehr als 0 und höchstens 10. clear entfernt sie, dann gilt wieder die zentrale oder die automatische Lage.
mcp-tool-map-features-near = Kartenobjekte im Umkreis radius_mm um eine Position, das nächste zuerst: Symbolnummer, Geometrieart (point, line, area), Abstand in mm und der Teil der Karte.
mcp-tool-map-extent = Kleinste und größte Ecke der Kartenobjekte in Kartenmillimetern, der Kartenmaßstab und die Kartenart.
mcp-tool-init-event = Eine Veranstaltung aus einer OOM-Karte (Sprint oder Schulhof) anlegen und ihre Projektdatei schreiben. Gibt den Pfad der Projektdatei zurück.
mcp-tool-check = Die Einzel- und Score-Bahnen gegen das Regelprofil und die Aufsätze der Veranstaltung prüfen. Nimmt project und optional all. Gibt in summary die Anzahlen zurück; die Befunde mit rule, profile, severity (error, warning oder hint), location als Objekt mit kind, message_id, args, source mit doc, section und title, rule_note und text. Mit all true kommen dazu accepted, die akzeptierten Befunde mit der Begründung des Bahnlegers; unmatched, die akzeptierten Befunde, zu denen kein Befund mehr passt, etwa weil ein Posten oder eine Bahn fehlt (remove_accepted_finding entfernt sie, wenn sie nicht mehr gebraucht werden; sie zählen nie als Fehler); und skipped mit dem Grund jeder übersprungenen Prüfregel, auch der von einem Aufsatz abgeschalteten. Ohne all enthalten diese drei Listen nur, was der Befehl check ohne --all zeigt: keine akzeptierten Befunde, keine nicht zugeordneten und nur die Bahnen, die gar nicht geprüft werden; ihre Anzahlen bleiben in summary. Eine Strecke in location hat course, after und die Kennungen ihrer Enden in from und to. Mannschafts- und Staffelbahnen werden noch nicht geprüft. Die Antwort hat auch print, eine Liste von Einträgen mit course, scale, text und source für Bahnen, deren Druckmaßstab die Layout-Datei von freemapper-print nicht als Blatt hat (leer ohne Layout-Datei). Das sind keine Befunde, und summary zählt sie nicht.
mcp-tool-accept-finding = Einen Befund mit Begründung als gewollte Ausnahme akzeptieren. Nenne ihn so, wie check ihn meldet: die Prüfregel und ihren Ort, als controls, Strecken in legs oder course. Auch die id eines Starts oder Ziels kann in controls stehen, so wie check sie meldet. Eine Strecke wird mit course und after angegeben; der Server speichert die Kennungen ihrer Enden aus der Bahn, wie sie jetzt ist, sodass der Befund wiederkommt, wenn die Strecke später zwischen anderen Punkten verläuft. Lass alle drei weg für einen Befund der ganzen Veranstaltung. Wer denselben Befund noch einmal akzeptiert, ersetzt die Begründung. check führt ihn dann unter accepted.
mcp-tool-remove-accepted-finding = Einen akzeptierten Befund entfernen, damit check ihn wieder meldet. Nenne ihn mit der Prüfregel und demselben Ort wie beim Akzeptieren. Eine Strecke wird mit course und after angegeben. Entfernt wird zuerst der Eintrag für die Strecke, wie sie jetzt verläuft; gibt es keinen, alle Einträge an dieser Position, sodass sich ein Eintrag aus unmatched auch dann entfernen lässt, wenn sich seine Strecke oder Bahn geändert hat. Gibt die entfernten Einträge zurück.
mcp-tool-set-rule-profile = Das Basis-Regelprofil der Veranstaltung und seine Aufsätze setzen. Beide werden vorher geladen; ein unbekanntes Profil oder ein Aufsatz als Basis wird mit der Liste der verfügbaren Profile abgelehnt. Ohne overlays hat die Veranstaltung keine Aufsätze.
mcp-tool-set-start-window = Das Startfenster der Veranstaltung setzen, die Minuten vom ersten bis zum letzten Start, mindestens 1, oder mit no_start_window entfernen. Die Prüfung der Startkapazität teilt die erwarteten Starter dadurch.
mcp-tool-set-event-details = Datum und Veranstalter der Veranstaltung setzen oder entfernen. Das Datum hat die Form JJJJ-MM-TT; beide gehen in den IOF-XML-Export als Event/StartTime/Date und Event/Organiser/Name und werden nur geschrieben, wenn sie gesetzt sind. Gib date oder no_date an, organizer oder no_organizer, mindestens eins.
mcp-tool-export-iof-xml = Die Einzel- und Score-Bahnen der Veranstaltung als IOF-XML-3.0-CourseData für Auswertungsprogramme wie OE schreiben. Erwartet project und path, die zu schreibende Datei mit der Endung .xml; eine vorhandene Datei wird ersetzt. Gibt path, courses (die Zahl der geschriebenen Bahnen) und skipped zurück, die ausgelassenen Mannschafts- und Staffelbahnen mit name und kind. Hat die Karte eine Georeferenzierung, tragen Posten, Start und Ziel Breite und Länge; geo_positions sagt, ob das der Fall war.
mcp-tool-export-ppen = Die Einzel- und Score-Bahnen der Veranstaltung in ein Purple-Pen-Event (.ppen) schreiben. Erwartet project, path (die .ppen-Datei) und new. Der Export ändert eine vorhandene Datei an Ort und Stelle und behält alles, was das Projekt nicht geändert hat. Eine fehlende Datei legt er an, und mit new schreibt er die Datei von Grund auf; in beiden Fällen wird ein Projekt ohne sources.ppen mit der Datei verknüpft. Der Export löscht nie; Objekte, die in der Datei stehen und im Projekt fehlen, bleiben und werden gemeldet. Die Purple-Pen-Kennungen des Projekts gelten nur für die Datei, die sources.ppen nennt, und nur für diese Datei speichert der Export die Kennungen, die er vergibt, im Projekt. Gibt path, courses (die Zahl der geschriebenen Bahnen), skipped (die ausgelassenen Mannschafts- und Staffelbahnen mit name und kind), notes (die Texte zu dem, was ausgelassen, geändert oder behalten wurde), patched (true, wenn eine vorhandene Datei geändert wurde) und ids_stored (wie viele Objekte des Projekts zum ersten Mal eine Purple-Pen-Kennung bekamen) zurück.

mcp-param-project = Projektdatei der Veranstaltung, ein absoluter Pfad oder einer mit ~ am Anfang, zum Beispiel ~/karten/halle.courseplan.toml
mcp-param-export-iof-xml-path = Die zu schreibende Datei, ein absoluter Pfad oder einer mit ~ am Anfang, mit der Endung .xml
mcp-param-export-ppen-path = Das zu schreibende Purple-Pen-Event, ein absoluter Pfad oder einer mit ~ am Anfang, mit der Endung .ppen; eine fehlende Datei wird angelegt
mcp-param-export-ppen-new = Die Datei von Grund auf schreiben und eine vorhandene ersetzen [Standard: false]
mcp-tool-sync-ppen = Das Projekt mit der Purple-Pen-Datei abgleichen, die sources.ppen nennt. Der Abgleich vergleicht beide mit der Basiskopie, die der letzte Abgleich hinterlassen hat. Eine Änderung auf einer Seite kommt so auf der anderen an, und eine Änderung am selben Feld auf beiden Seiten ist ein Konflikt. Erwartet project, dry_run und take. Mit dry_run wird nichts geschrieben. take (ours oder theirs) entscheidet alle offenen Konflikte nur für diesen Aufruf und speichert nichts. Solange Konflikte offen sind, schreibt der Abgleich nichts; mit resolve_sync_conflict entscheidest du sie einzeln. Ein Abgleich ohne offene Konflikte schreibt die Purple-Pen-Datei, das Projekt und die Basiskopie neben der Projektdatei. Gibt written (true, wenn der Abgleich Dateien geändert hat), dry_run, ppen_changed (die Purple-Pen-Datei hat sich geändert), base (use, repair, first oder ignore), changes (key, side und value jeder Änderung), conflicts (key, base, ours und theirs jedes offenen Konflikts), notes (Texte zur Basiskopie und zu dem, was behalten oder nicht geschrieben wurde) und stale (gespeicherte Entscheidungen, die nicht mehr passen) zurück.
mcp-tool-resolve-sync-conflict = Die Antwort auf einen offenen Abgleichskonflikt in der Projektdatei speichern, ohne abzugleichen. Erwartet project, key (so, wie sync_ppen ihn unter conflicts aufführt) und take (ours behält den Wert des Projekts, theirs den der Purple-Pen-Datei). Die Antwort gilt nur, solange beide Werte unverändert bleiben, und der nächste abgeschlossene Abgleich löscht sie. Ein Schlüssel, der kein offener Konflikt ist, wird abgelehnt. Gibt dieselben Felder zurück wie ein Probelauf von sync_ppen, conflicts enthält also, was noch offen ist; ist die Liste leer, schließt ein Aufruf von sync_ppen den Abgleich ab.
mcp-param-sync-ppen-dry-run = Melden, was der Abgleich täte, und nichts schreiben [Standard: false]
mcp-param-sync-ppen-take = Alle offenen Konflikte für diesen Aufruf mit dem Wert des Projekts (ours) oder der Purple-Pen-Datei (theirs) entscheiden; es wird nichts gespeichert [Standard: Konflikte bleiben offen]
mcp-param-resolve-sync-conflict-key = Der Schlüssel des Konflikts, so, wie sync_ppen ihn unter conflicts aufführt
mcp-param-resolve-sync-conflict-take = Welcher Wert bleibt, der des Projekts (ours) oder der der Purple-Pen-Datei (theirs)
mcp-param-init-event-project = Wohin die Projektdatei kommt, ein absoluter Pfad oder einer mit ~ am Anfang [Standard: neben der Karte, nach ihr benannt mit .courseplan.toml]
mcp-param-map = Die OOM-Karte (Sprint oder Schulhof), ein absoluter Pfad oder einer mit ~ am Anfang
mcp-param-title = Titel der Veranstaltung [Standard: der Titel in freemapper.toml neben der Karte, sonst der Kartenname]
mcp-param-code = Code des Postens, als Text oder ganze Zahl
mcp-param-set-control-code-from = Bisheriger Code des Postens, als Text oder ganze Zahl
mcp-param-set-control-code-to = Neuer Code, als Text oder ganze Zahl
mcp-param-swap = Die Codes der beiden Posten tauschen, wenn ein anderer Posten den neuen Code schon hat [Standard: false, ein vergebener Code wird abgelehnt]
mcp-param-remove-unused-controls-dry-run = Die Posten auflisten, die entfernt würden, und nichts entfernen [Standard: false]
mcp-param-renumber-controls-start = Der erste Code, eine ganze Zahl [Standard: 31]
mcp-param-renumber-controls-keep-invertible = Auch Codes verwenden, die gedreht als andere Zahl gelesen werden [Standard: false, solche Codes werden übersprungen]
mcp-param-renumber-controls-dry-run = Die Änderungen auflisten und nichts schreiben [Standard: false]
mcp-param-move-control-course = Den Posten nur für diese Einzelbahn verschieben [Standard: jede Bahn, die ihn besucht]
mcp-param-move-control-new-code = Code des neuen Postens, wenn die Verschiebung einen abspaltet, ein String oder eine ganze Zahl [Standard: die niedrigste freie Zahl ab 31]; nur mit course
mcp-param-rename-course-from = Bisheriger Name der Bahn
mcp-param-rename-course-to = Neuer Name der Bahn, den keine andere Bahn hat
mcp-param-duplicate-course-from = Name der Bahn, die kopiert wird
mcp-param-duplicate-course-to = Name der Kopie, den keine andere Bahn hat
mcp-param-add-control-code = Code des neuen Postens, als Text oder ganze Zahl [Standard: die niedrigste freie Zahl ab 31]
mcp-param-at = Position in Kartenmillimetern, y zeigt nach unten
mcp-param-add-special-at = Position einer Einzelpunkt-Art (start, finish, first_aid, water, text, registration_mark, optional_crossing)
mcp-param-add-special-text = Der Text eines Textobjekts; für die Art text nötig, für die anderen nicht erlaubt
mcp-param-add-special-size-mm = Schrifthöhe eines Textobjekts auf dem Druck, 1 bis 50 Millimeter [Standard: 3]
mcp-param-add-special-from = Eine Ecke eines Bildes, einer Beschreibungsfläche, eines Rechtecks oder einer Ellipse, in Kartenmillimetern
mcp-param-add-special-to = Die gegenüberliegende Ecke eines Bildes, einer Beschreibungsfläche, eines Rechtecks oder einer Ellipse, in Kartenmillimetern
mcp-param-add-special-file = Die Bilddatei eines Bildes: ein absoluter Pfad oder einer mit ~, endet auf .png, .jpg, .jpeg, .gif oder .bmp, höchstens 6 MiB
mcp-param-add-special-orientation-deg = Winkel einer optionalen Querung in Grad [Standard: 0]
mcp-param-add-special-stretch = Streckung einer optionalen Querung [Standard: 1]
mcp-param-add-special-columns = Spaltenzahl einer Beschreibungsfläche [Standard: die von Purple Pen]
mcp-param-add-special-corner-radius-mm = Radius der abgerundeten Ecken eines Rechtecks, 0 bis 50 Millimeter [Standard: 0, eckig]
mcp-param-set-text-style-id = ID des Textobjekts
mcp-param-set-text-style-font = Schriftname, zum Beispiel Arial [Standard: unverändert]
mcp-param-set-text-style-bold = Fett [Standard: unverändert]
mcp-param-set-text-style-italic = Kursiv [Standard: unverändert]
mcp-param-set-text-style-auto-size = Die Größe ist die Höhe des Rechtecks, nicht der Schrift [Standard: unverändert]
mcp-param-set-text-style-box-width-mm = Breite des Rechtecks in Millimetern im Druckmaßstab; gib auch box_height_mm an [Standard: unverändert]
mcp-param-set-text-style-box-height-mm = Höhe des Rechtecks in Millimetern im Druckmaßstab; gib auch box_width_mm an [Standard: unverändert]
mcp-param-set-text-style-no-box = Das Rechteck entfernen [Standard: false]
mcp-param-set-text-style-color = Farbe: black, purple, lower_purple oder cmyk:C,M,Y,K mit vier Zahlen von 0 bis 1 [Standard: unverändert]
mcp-param-set-text-style-no-color = Zurück zur Farbe, die Purple Pen wählt [Standard: false]
mcp-param-set-line-appearance-id = ID der Linie, des Rechtecks oder der Ellipse
mcp-param-set-line-appearance-kind = single, double oder dashed [Standard: unverändert]
mcp-param-set-line-appearance-color = Farbe: black, purple, lower_purple oder cmyk:C,M,Y,K mit vier Zahlen von 0 bis 1 [Standard: unverändert]
mcp-param-set-line-appearance-width-mm = Linienbreite in Millimetern im Druckmaßstab [Standard: unverändert]
mcp-param-set-line-appearance-gap-mm = Abstand zwischen den zwei Linien einer Doppellinie oder zwischen den Strichen, in Millimetern [Standard: unverändert]
mcp-param-set-line-appearance-dash-mm = Länge eines Strichs in Millimetern [Standard: unverändert]
mcp-param-set-line-appearance-corner-radius-mm = Radius der abgerundeten Ecken eines Rechtecks in Millimetern, 0 bis 50; nur für ein Rechteck [Standard: unverändert]
mcp-param-set-line-appearance-no-appearance = Das eigene Aussehen entfernen [Standard: false]
mcp-param-set-special-text-id = ID des Textobjekts
mcp-param-set-special-text-text = Der neue Text, höchstens 200 Zeichen; ein Zeilenumbruch ist erlaubt [Standard: unverändert]
mcp-param-set-special-text-size-mm = Die neue Schrifthöhe auf dem Druck, 1 bis 50 Millimeter [Standard: unverändert]
mcp-param-x = X in Kartenmillimetern
mcp-param-y = Y in Kartenmillimetern, zeigt nach unten
mcp-param-crossing-point = Eine Querungsstelle anlegen, die keine Nummer bekommt [Standard: false]
mcp-param-c = Symbol für Spalte C (IOF-Symbol-ID)
mcp-param-d = Symbol für Spalte D (IOF-Symbol-ID)
mcp-param-e = Symbol für Spalte E (IOF-Symbol-ID)
mcp-param-f = Symbol für Spalte F (IOF-Symbol-ID)
mcp-param-g = Symbol für Spalte G (IOF-Symbol-ID)
mcp-param-h = Symbol für Spalte H (IOF-Symbol-ID)
mcp-param-describe-control-f-text = Der Text der Spalte F, zum Beispiel 5x5|3 [Standard: Text behalten; ein leerer Text löscht ihn]
mcp-param-set-control-number-clear = Zum Standardplatz zurückkehren; dann direction und gap_mm weglassen [Standard: false]
mcp-param-describe-control-clear = Zuerst alle Spalten leeren; Spalten im selben Aufruf werden danach gesetzt [Standard: false]
mcp-param-direction = Grad, 0 = Osten, gegen den Uhrzeigersinn; jeder Wert wird auf 0 bis 360 umgerechnet
mcp-param-gap-mm = Abstand zwischen Kreislinie und Nummer in Druckmillimetern, mehr als 0 und höchstens 10
mcp-param-kind = Was das Objekt ist: start, finish, marked_route, out_of_bounds, forbidden_route, dangerous_area, first_aid, water, boundary, line, white_out, text, registration_mark, optional_crossing, temporary_construction, image oder descriptions
mcp-param-id = ID des Objekts, eindeutig unter den Sonderobjekten [Standard bei einem neuen Objekt: die nächste freie seiner Art]
mcp-param-points = Die Punkte von marked_route, forbidden_route, out_of_bounds, dangerous_area, boundary, line, white_out oder temporary_construction in Reihenfolge; jeder ist ein Objekt mit x und y in Kartenmillimetern
mcp-param-courses = Das Objekt auf diese Bahnen beschränken [Standard: alle Bahnen]; nicht für start und finish
mcp-param-set-special-courses-courses = Die Bahnen, zu denen das Objekt gehört, mindestens ein Name; weglassen, wenn all true ist
mcp-param-all = Das Objekt für alle Bahnen gelten lassen; dann courses weglassen [Standard: false]
mcp-param-set-special-courses-id = ID des Sonderobjekts; kein Start und kein Ziel
mcp-param-name = Name der Bahn
mcp-param-add-class-name = Name der Kategorie
mcp-param-remove-class-name = Name der Kategorie
mcp-param-rule-category = Regelkategorie der Kategorie
mcp-param-expected-starters = Erwartete Zahl der Starter
mcp-param-set-class-name = Name der Kategorie
mcp-param-no-rule-category = Die Regelkategorie entfernen [Standard: false]
mcp-param-no-expected-starters = Die erwartete Starterzahl entfernen [Standard: false]
mcp-param-minutes = Minuten vom ersten bis zum letzten Start, mindestens 1
mcp-param-start = ID des Sonderobjekts, das den Start bildet
mcp-param-finish = ID des Sonderobjekts, das das Ziel bildet
mcp-param-controls = Codes der Posten in Laufreihenfolge, als Text oder ganze Zahl; eine Querungsstelle zählt als Position [Standard: keine]
mcp-param-classes = Kategorien, die die Bahn laufen
mcp-param-climb-m = Anstieg in Metern
mcp-param-print-scale = Geplanter Druckmaßstab, zum Beispiel 3000 für 1:3000
mcp-param-codes = Codes in Laufreihenfolge, als Text oder ganze Zahl; eine leere Liste entfernt alle Posten
mcp-param-from-start = Die Strecke vom Start zum ersten Posten bearbeiten [Standard: false]
mcp-param-after = Die Strecke nach dieser Position bearbeiten, ab 1 gezählt wie auf der Karte; Querungsstellen zählen als Positionen
mcp-param-bends = Die Knickpunkte der Strecke in Reihenfolge, jeder ein Objekt mit x und y in Kartenmillimetern [Standard: keine, die Strecke verliert ihre Knickpunkte]
mcp-param-taped = Die ganze Strecke als Pflichtstrecke abflaggen [Standard: die Abflaggung der ganzen Strecke entfällt, eine Teilabflaggung bleibt, solange ihr Knickpunkt unter den neuen ist]
mcp-param-flag = Nur einen Teil der Strecke abflaggen: beginning (vom Anfang bis zum Knickpunkt), end (vom Knickpunkt bis zum Ende) oder middle (am Knickpunkt). Braucht flag_bend; nicht zusammen mit taped
mcp-param-flag-bend = Der Knickpunkt, auf den sich flag bezieht, ab 1 in bends gezählt
mcp-param-secondary-title = Zweite Titelzeile der Postenbeschreibung, höchstens 200 Zeichen; | beginnt eine neue Zeile (höchstens 4 Zeilen). Ein leerer Text entfernt sie
mcp-param-no-secondary-title = Den Zweittitel entfernen [Standard: false]
mcp-param-length-override-m = Anzugebende Länge in Metern, 1 bis 200000, statt der gemessenen; check rechnet weiter mit der gemessenen Länge. Nicht für Score-Bahnen
mcp-param-no-length-override = Die überschriebene Länge entfernen [Standard: false]
mcp-param-load = Erwartete Teilnehmerzahl der Bahn, 0 bis 100000
mcp-param-no-load = Die Teilnehmerzahl entfernen [Standard: false]
mcp-param-hide-from-reports = true lässt die Bahn in Auswertungen weg, false zeigt sie wieder; geprüft, exportiert und gedruckt wird sie in beiden Fällen
mcp-param-first-control-number = Nummer des ersten Postens, 1 bis 9999; die weiteren zählen von dort hoch. Nicht für Score-Bahnen
mcp-param-no-climb = Den Anstieg entfernen [Standard: false]
mcp-param-no-print-scale = Den geplanten Druckmaßstab entfernen [Standard: false]
mcp-param-no-start-window = Das Startfenster entfernen [Standard: false]
mcp-param-date = Datum der Veranstaltung als JJJJ-MM-TT, ohne Uhrzeit
mcp-param-organizer = Name des Veranstalters, nicht leer
mcp-param-no-date = Das Datum entfernen [Standard: false]
mcp-param-no-organizer = Den Veranstalter entfernen [Standard: false]
mcp-param-overwrite = Auch früher gesetzte Nummernlagen der Bahn ersetzen; zentrale Nummernlagen bleiben [Standard: false]
mcp-param-set-course-number-after = Position des Postens in der Bahn, ab 1 gezählt wie auf der Karte; Querungsstellen zählen als Positionen
mcp-param-set-course-number-clear = Die Nummernlage der Bahn entfernen, sodass wieder die zentrale oder die automatische Lage gilt; dann direction und gap_mm weglassen [Standard: false]
mcp-param-radius-mm = Suchradius in Kartenmillimetern
mcp-param-limit = Höchstzahl der Objekte [Standard: 20, höchstens 200]
mcp-param-rule = Kennung der Prüfregel, wie check sie meldet, zum Beispiel wkb2026.distance.min
mcp-param-note = Warum die Ausnahme gewollt ist
mcp-param-accept-finding-controls = Die Posten des Befunds, als Texte oder ganze Zahlen, wie in location von check; ids von Start und Ziel sind erlaubt [Standard: keine]
mcp-param-remove-accepted-finding-controls = Die Posten des Befunds, als Texte oder ganze Zahlen, wie in location von check [Standard: keine]
mcp-param-accept-finding-legs = Die Strecken des Befunds, jede ein Objekt mit course und after wie in location von check: eine Strecke oder zwei für einen Befund an zwei Strecken [Standard: keine]
mcp-param-remove-accepted-finding-legs = Die Strecken des Befunds, jede ein Objekt mit course und after wie in location von check: eine Strecke oder zwei für einen Befund an zwei Strecken [Standard: keine]
mcp-param-accept-finding-course = Name der Bahn; für einen Befund, der die ganze Bahn betrifft, und in legs für die Bahn der Strecke
mcp-param-remove-accepted-finding-course = Name der Bahn; für einen Befund, der die ganze Bahn betrifft, und in legs für die Bahn der Strecke
mcp-param-accept-finding-after = Position, von der die Strecke in der Punktliste der Bahn abgeht: Die Posten der Bahn zählen ab 1, Querungsstellen mitgezählt, und 0 ist die Strecke vom Start. Das ist nicht die Postennummer auf der Karte; anzugeben ist after aus dem Ort einer Strecke in check
mcp-param-remove-accepted-finding-after = Position, von der die Strecke in der Punktliste der Bahn abgeht: Die Posten der Bahn zählen ab 1, Querungsstellen mitgezählt, und 0 ist die Strecke vom Start. Das ist nicht die Postennummer auf der Karte; anzugeben ist after aus dem Ort einer Strecke in check
mcp-param-base = Das Basis-Regelprofil, zum Beispiel wkb-2026
mcp-param-overlays = Aufsätze auf das Basisprofil in der Reihenfolge, in der sie gelten, zum Beispiel nor-bb-2021 [Standard: keine]

## Editor (Befehl edit und Editorseite; editor-* Meldungen haben keine Argumente)

cli-help-edit = Den Bahnlegungs-Editor im Browser öffnen
cli-arg-edit-project = Die Projektdatei
cli-arg-edit-port = Port auf 127.0.0.1 [Vorgabe: ein freier Port]
cli-arg-edit-no-browser = Nur die Adresse ausgeben, den Browser nicht öffnen
cli-edit-stop-hint = Der Editor läuft. Beende ihn mit Strg+C oder mit „Editor schließen“ in der Seite.
cli-edit-browser-failed = Der Browser hat sich nicht geöffnet ({ $reason }). Öffne die Adresse oben von Hand.
cli-edit-bind-failed = Port { $port } auf 127.0.0.1 lässt sich nicht belegen ({ $reason }). Wähle mit --port einen anderen Port oder lass die Angabe weg, dann nimmt das Programm einen freien.
cli-edit-runtime-failed = Der Editor lässt sich nicht starten: { $reason }
cli-edit-server-failed = Der Editor ist mit einem Fehler beendet worden: { $reason }

editor-page-title = Bahnlegung
editor-menu-event = Veranstaltung
editor-menu-export-xml = IOF-XML exportieren (Download)
editor-menu-export-ppen = Nach Purple Pen exportieren…
editor-menu-import = Purple-Pen-Datei importieren…
editor-menu-sync = Mit Purple Pen abgleichen…
editor-menu-prune = Unbenutzte Posten entfernen…
editor-menu-renumber = Posten nummerieren…
editor-menu-close = Editor schließen
editor-pane-tree = Inhalt der Veranstaltung
editor-pane-map = Karte
editor-pane-props = Eigenschaften und Befunde
editor-tree-courses = Bahnen
editor-tree-classes = Kategorien
editor-tree-controls = Posten
editor-tree-specials = Sonderobjekte
editor-props-heading = Eigenschaften
editor-props-empty = Wähle eine Bahn, einen Posten oder ein Sonderobjekt, um die Eigenschaften zu sehen.
editor-findings-heading = Befunde
editor-findings-empty = Keine Befunde für diese Auswahl.
editor-toolbar-label = Werkzeuge
editor-tool-select = Auswählen
editor-tool-control = Posten setzen
editor-tool-crossing = Querungsstelle setzen
editor-tool-special = Sonderobjekt
editor-tool-course = Bahnmodus
editor-tool-preview = Druckvorschau
editor-tool-preview-hint = Zeigt die gewählte Bahn so, wie der Druck sie zeichnet. Solange sie an ist, lässt sich nichts bearbeiten. Wähle zuerst eine Bahn.
editor-status-label = Status
editor-status-ready = Bereit
editor-status-closed = Der Editor ist beendet. Du kannst diesen Tab schließen.
editor-status-busy = Eine andere Änderung läuft noch. Es wurde nichts gesendet; versuche es noch einmal.
editor-status-lost = Der Editor antwortet nicht. Starte ihn mit dem Befehl edit neu.
editor-map-bad-request = Der angeforderte Kartenausschnitt ist ungültig.
editor-map-too-large = Der Kartenausschnitt ist bei dieser Vergrößerung zu groß für die Darstellung. Die Bahnen bleiben sichtbar; verkleinere die Ansicht oder wähle einen kleineren Ausschnitt.
editor-map-clipped = Die Karte ist im Kartenmaßstab größer als ein A3-Blatt. Der Editor zeigt nur den mittleren Teil; Bahnen außerhalb bleiben im Overlay sichtbar.
editor-map-incomplete = Der Kartenzeichner hat einige Kartenobjekte weggelassen oder verkürzt, weil die Karte sehr detailreich ist. Die Kartenfläche ist unvollständig; die Bahnen sind nicht betroffen.
editor-tree-label = Baum der Veranstaltung
editor-tree-all-controls = Alle Posten
editor-none = keine
editor-kind-course = Bahn
editor-kind-control = Posten
editor-kind-crossing-point = Querungsstelle
editor-kind-start = Start
editor-kind-finish = Ziel
editor-kind-marked-route = Pflichtstrecke
editor-kind-out-of-bounds-area = Sperrgebiet
editor-kind-forbidden-route = Verbotene Route
editor-kind-dangerous-area = Gefahrenbereich
editor-kind-first-aid = Erste-Hilfe-Stelle
editor-kind-water = Verpflegungsstelle
editor-kind-boundary = Grenzlinie
editor-kind-line = Linie
editor-kind-white-out = Weißfläche
editor-kind-text = Text
editor-prop-name = Name
editor-prop-code = Kennzahl
editor-prop-id = Kennung
editor-prop-kind = Art
editor-prop-position = Position
editor-prop-description = Beschreibung
editor-prop-length = Länge
editor-prop-climb = Steigung
editor-prop-course-data = Bahndaten
editor-prop-secondary-title = Zweittitel
editor-prop-length-override = Längenangabe (m)
editor-prop-length-measured = Gemessene Länge
editor-prop-load = Teilnehmerzahl
editor-prop-first-number = Erste Postennummer
editor-prop-hide-from-reports = Auswertung ausblenden
editor-error-length = Gib eine Länge in Metern ein, zum Beispiel 4100.
editor-prop-stops = Posten der Bahn
editor-prop-start = Start
editor-prop-finish = Ziel
editor-prop-classes = Kategorien
editor-prop-used-in = Verwendet in
editor-desc-column-c = Spalte C
editor-desc-column-d = Spalte D
editor-desc-column-e = Spalte E
editor-desc-column-f = Spalte F
editor-desc-column-g = Spalte G
editor-desc-column-h = Spalte H
editor-legend-auto-number = Gestrichelte Nummernfelder sind automatisch platziert.
editor-zoom-in = Vergrößern
editor-zoom-out = Verkleinern
editor-zoom-fit = Karte ins Fenster einpassen
editor-status-map = Karte
editor-status-scale = Maßstab
editor-status-kind = Art
editor-status-cursor = Zeiger (mm)
editor-mapkind-sprint = Sprint
editor-mapkind-schoolyard = Schulhof
editor-mapkind-forest = Wald
editor-status-reloaded = Die Projektdatei hat sich geändert und wurde neu geladen.
editor-status-ppen-changed = Die Purple-Pen-Datei hat sich geändert. Abgleichen?
editor-status-state-failed = Das Projekt lässt sich nicht anzeigen. Die Serverkonsole nennt den Grund.
editor-status-overlay-failed = Die Bahnsymbole ließen sich nicht laden.
editor-status-course-unsupported = Diese Art von Bahn (Team- oder Staffelbahn) lässt sich im Editor noch nicht anzeigen.
editor-status-preview-on = Druckvorschau an. Die Bahn kommt vom Druck-Renderer, bearbeiten lässt sich nichts.
editor-status-preview-off = Druckvorschau aus.
editor-op-unknown = Diese Operation gibt es nicht.
editor-op-no-revision = Die Anfrage nennt nicht, auf welcher Revision der Projektdatei sie beruht.
editor-op-bad-body = Der Inhalt der Anfrage ist kein JSON-Objekt.
editor-op-stale = Die Projektdatei wurde außerhalb des Editors geändert. Der Editor hat den aktuellen Stand geladen; es wurde nichts geändert.
editor-io-failed = Die Projektdatei konnte nicht gelesen oder geschrieben werden. Es wurde nichts geändert.
editor-undo-nothing = Nichts zum Rückgängigmachen.
editor-redo-nothing = Nichts zum Wiederholen.
editor-undo-changed = Die Projektdatei wurde außerhalb des Editors geändert, daher sind Rückgängig und Wiederholen nicht mehr möglich. Es wurde nichts geändert.
editor-undo-failed = Die Projektdatei konnte nicht geschrieben werden
editor-op-add-control = Posten setzen
editor-op-move-control = Posten verschieben
editor-op-set-control-code = Code des Postens ändern
editor-op-remove-control = Posten löschen
editor-op-remove-unused-controls = Unbenutzte Posten entfernen
editor-op-renumber-controls = Posten nummerieren
editor-op-describe-control = Posten beschreiben
editor-op-set-control-number = Nummer des Postens setzen
editor-kind-registration-mark = Passermarke
editor-kind-optional-crossing = Optionale Querung
editor-kind-temporary-construction = Vorübergehende Baustelle
editor-kind-image = Bild
editor-kind-descriptions = Beschreibungsfläche
editor-kind-rectangle = Rechteck
editor-kind-ellipse = Ellipse
editor-special-file = Bilddatei
editor-status-image-pick = Zuerst in der Werkzeugleiste eine Bilddatei wählen (PNG, JPEG, GIF oder BMP, höchstens 6 MiB).
editor-status-image-picked = Bilddatei gewählt. Die beiden Ecken des Rahmens anklicken.
editor-status-text-style = Aussehen des Textes geändert.
editor-status-line-appearance = Aussehen der Linie geändert.
editor-prop-orientation = Ausrichtung
editor-prop-stretch = Streckung
editor-prop-image = Bild
editor-prop-columns = Spalten
editor-prop-transform-refused-kind = Diese Art nimmt die Änderung nicht an: Ein Bild, eine Beschreibungsfläche, ein Rechteck und eine Ellipse drehen sich nicht, eine Passermarke lässt sich nicht strecken.
editor-look-text = Aussehen des Textes
editor-look-line = Aussehen der Linie
editor-look-outline = Aussehen der Umrandung
editor-look-font = Schriftart
editor-look-bold = Fett
editor-look-italic = Kursiv
editor-look-box-width = Boxbreite (mm)
editor-look-box-height = Boxhöhe (mm)
editor-look-no-box = Keine Box
editor-look-color = Farbe
editor-look-color-keep = Unverändert
editor-look-color-black = Schwarz
editor-look-color-purple = Violett
editor-look-color-lower-purple = Unteres Violett
editor-look-kind = Art
editor-look-kind-single = Einfach
editor-look-kind-double = Doppelt
editor-look-kind-dashed = Gestrichelt
editor-look-width = Breite (mm)
editor-look-gap = Abstand (mm)
editor-look-dash = Strich (mm)
editor-look-corner-radius = Eckenradius (mm)
editor-op-add-special = Sonderobjekt hinzufügen
editor-op-remove-special = Sonderobjekt entfernen
editor-op-set-special-courses = Bahnen des Sonderobjekts setzen
editor-op-set-special-text = Text ändern
editor-op-set-text-style = Aussehen eines Textes ändern
editor-op-set-line-appearance = Aussehen einer Linie ändern
editor-op-move-special = Sonderobjekt verschieben
editor-op-rotate-special = Sonderobjekt drehen
editor-op-stretch-special = Sonderobjekt strecken
editor-op-add-class = Kategorie hinzufügen
editor-op-set-class = Kategorie ändern
editor-op-remove-class = Kategorie entfernen
editor-op-add-course = Bahn hinzufügen
editor-op-remove-course = Bahn entfernen
editor-op-rename-course = Bahn umbenennen
editor-op-duplicate-course = Bahn duplizieren
editor-op-set-course-controls = Posten der Bahn ändern
editor-op-set-leg = Strecke ändern
editor-op-set-course-details = Bahndaten ändern
editor-op-place-numbers = Nummern platzieren
editor-op-set-course-number = Nummer der Bahn setzen
editor-op-accept-finding = Befund akzeptieren
editor-op-remove-accepted-finding = Akzeptierten Befund zurücknehmen
editor-op-set-rule-profile = Regelprofil ändern
editor-op-set-start-window = Startfenster ändern
editor-op-set-event-details = Veranstaltungsangaben ändern
editor-op-resolve-sync-conflict = Synchronisationskonflikt lösen
editor-tool-undo = Rückgängig
editor-tool-redo = Wiederholen
editor-tool-help = Tastenkürzel
editor-banner-dismiss = Schließen
editor-help-title = Tastenkürzel
editor-help-close = Schließen
editor-key-undo = Rückgängig
editor-key-redo = Wiederholen
editor-key-delete = Gewählten Posten, Knickpunkt oder gewähltes Sonderobjekt löschen, oder den letzten Punkt einer Zeichnung zurücknehmen (Fokus auf Karte oder Liste; Rückgängig holt es zurück)
editor-key-cancel = Ziehen, Zeichnung oder gewählte Strecke abbrechen, oder zurück zum Auswahlwerkzeug
editor-key-select-tool = Auswahlwerkzeug
editor-key-control-tool = Werkzeug Posten setzen
editor-key-nudge = Gewählten Posten um 0,1 mm verschieben
editor-key-nudge-big = Gewählten Posten um 1 mm verschieben
editor-key-zoom-in = Vergrößern (Strg oder Cmd mit + zoomt weiterhin den Browser)
editor-key-zoom-out = Verkleinern
editor-key-fit = Karte ins Fenster einpassen
editor-key-help = Diese Liste anzeigen
editor-confirm-title = Posten löschen
editor-confirm-used = Diese Bahnen führen über den Posten. Beim Löschen verschwindet er aus ihnen.
editor-confirm-delete = Löschen
editor-swap-title = Codes tauschen?
editor-swap-question = Posten %FROM% und Posten %TO% tauschen ihre Codes überall, auch in den Bahnen.
editor-swap-yes = Tauschen
editor-move-title = Den Posten für welche Bahnen verschieben?
editor-move-question = Posten %CODE% gehört zu mehr als einer Bahn.
editor-move-all = Alle Bahnen
editor-move-course = Nur in %COURSE%
editor-status-moved-split = Posten nur für diese Bahn verschoben; er ist jetzt Posten %CODE%.
editor-status-code-swapped = Codes getauscht.
editor-cleanup-prune-title = Unbenutzte Posten entfernen
editor-cleanup-prune-intro = Keine Bahn nutzt diese Posten. Start und Ziel bleiben.
editor-cleanup-prune-none = Jeden Posten nutzt eine Bahn; es gibt nichts zu entfernen.
editor-cleanup-prune-apply = Entfernen
editor-cleanup-renumber-title = Posten nummerieren
editor-cleanup-renumber-intro = Die Posten bekommen die Codes unten, in der Reihenfolge, in der die Einzelbahnen sie anlaufen. Querungsstellen behalten ihren Code.
editor-cleanup-renumber-none = Die Posten haben diese Codes schon; es gibt nichts zu ändern.
editor-cleanup-renumber-apply = Nummerieren
editor-cleanup-start = Erster Code
editor-cleanup-keep-invertible = Auch Codes verwenden, die gedreht als andere Zahl gelesen werden
editor-cleanup-change = %FROM% wird %TO%
editor-status-pruned = Unbenutzte Posten entfernt.
editor-status-renumbered = Posten nummeriert.
editor-code-warning-too-long = Der Code hat mehr als 3 Zeichen.
editor-code-warning-leading-zero = Der Code beginnt mit 0.
editor-code-warning-invertible = Der Code wird auf dem Kopf stehend als andere Zahl gelesen.
editor-cancel = Abbrechen
editor-prop-x = X (mm)
editor-prop-y = Y (mm)
editor-prop-delete = Posten löschen
editor-prop-near-heading = Kartenobjekte im Umkreis von 3 mm
editor-prop-near-none = Keine Kartenobjekte in der Nähe.
editor-geometry-point = Punkt
editor-geometry-line = Linie
editor-geometry-area = Fläche
editor-error-number = Gib eine Zahl in Millimetern ein, zum Beispiel 12,5 oder 12.5.
editor-error-code = Gib einen Code aus 1 bis 64 Zeichen ein, ohne Leerzeichen.
editor-error-course-name = Gib einen Namen aus 1 bis 200 Zeichen ein, ohne Leerzeichen am Anfang oder Ende, den keine andere Bahn hat.
editor-status-code-changed = Code geändert.
editor-status-course-renamed = Bahn umbenannt.
editor-status-course-duplicated = Bahn dupliziert.
editor-status-placed-crossing = Querungsstelle gesetzt.
editor-status-placed = Posten gesetzt.
editor-status-moved = Posten verschoben.
editor-status-deleted = Posten gelöscht
editor-status-undone = Rückgängig gemacht
editor-status-redone = Wiederholt
editor-tree-event = Veranstaltung
editor-tree-event-settings = Einstellungen
editor-tree-new-course = Neue Bahn...
editor-tree-new-class = Neue Kategorie...
editor-new-course-title = Neue Bahn
editor-new-score-course-title = Neue Score-Bahn
editor-new-course-label = Name der Bahn
editor-new-class-title = Neue Kategorie
editor-new-class-label = Name der Kategorie
editor-create = Anlegen
editor-error-class-name = Gib einen Namen mit 1 bis 200 Zeichen ein, ohne Leerzeichen am Rand, den keine andere Kategorie trägt.
editor-error-count = Gib eine ganze Zahl ein, zum Beispiel 120.
editor-prop-print-scale = Geplanter Druckmaßstab (1:n)
editor-prop-rule-category = Regelkategorie
editor-prop-starters = Erwartete Starter
editor-prop-discipline = Disziplin
editor-prop-date = Datum (JJJJ-MM-TT)
editor-prop-organizer = Veranstalter
editor-error-date = Gib ein Datum als JJJJ-MM-TT an, zum Beispiel 2026-11-14.
editor-prop-rule-profile = Regelprofil
editor-prop-rule-overlays = Overlays (durch Kommas getrennt)
editor-prop-start-window = Startfenster (Minuten)
editor-prop-delete-course = Bahn löschen
editor-prop-duplicate-course = Bahn duplizieren
editor-duplicate-course-title = Bahn duplizieren
editor-prop-delete-class = Kategorie löschen
editor-stop-up = Nach oben
editor-stop-down = Nach unten
editor-stop-remove = Entfernen
editor-stops-empty = Die Bahn hat noch keine Posten. Wähle den Bahnmodus und klicke Posten in der Karte an.
editor-stops-hint = Alt mit Pfeil nach oben oder unten verschiebt den fokussierten Posten.
editor-leg-from-start = vom Start
editor-leg-after = nach Posten
editor-status-course-created = Bahn angelegt.
editor-status-course-changed = Bahn geändert.
editor-status-cleared = Diese Strecken verloren ihre Knicke oder Absperrband
editor-status-course-deleted = Bahn gelöscht.
editor-status-details-changed = Bahndaten geändert.
editor-status-class-added = Kategorie angelegt.
editor-status-class-changed = Kategorie geändert.
editor-status-class-deleted = Kategorie gelöscht.
editor-status-profile-changed = Regelprofil geändert.
editor-status-event-changed = Veranstaltungsangaben geändert.
editor-status-window-changed = Startfenster geändert.
editor-status-pick-course = Wähle zuerst eine Bahn im Baum.
editor-status-need-start-finish = Eine neue Bahn braucht genau einen Start und ein Ziel in der Veranstaltung. Setze sie zuerst.
editor-status-course-mode = Bahnmodus. Klicke einen Posten an, um ihn vor dem Ziel anzuhängen. Klicke eine Strecke und dann einen Posten, um ihn dort einzufügen.
editor-status-leg-picked = Klicke einen Posten, um ihn dort einzufügen. Esc verwirft die Wahl.
editor-leg-word = Strecke
editor-status-leg-cancelled = Wahl der Strecke verworfen.
editor-key-move-stop = Fokussierten Posten einer Bahn nach oben oder unten verschieben
error-editor-map = Die Karte { $file } lässt sich nicht lesen: { $reason }
error-editor-project-too-large = { $file } ist größer als { $limit } MiB. Der Editor öffnet keine so großen Projektdateien.
editor-prop-flagging = Abflaggung
editor-prop-flag-bend = Abflaggung am Knickpunkt
editor-flag-none = Keine
editor-flag-all = Ganze Strecke
editor-flag-beginning = Anfang (B)
editor-flag-end = Ende (E)
editor-flag-middle = Mitte (M)
editor-prop-bends = Knickpunkte
editor-prop-bend = Knickpunkt
editor-status-leg-selected = Ziehe an der Linie, um einen Knickpunkt einzufügen. Ziehe einen Knickpunkt, um ihn zu verschieben. Entf löscht den gewählten Knickpunkt.
editor-status-bend-added = Knickpunkt eingefügt.
editor-status-bend-moved = Knickpunkt verschoben.
editor-status-bend-removed = Knickpunkt gelöscht.
editor-status-flagging-changed = Abflaggung der Strecke geändert.
editor-status-flag-removed = Knickpunkt gelöscht. Die Teilabflaggung an ihm ist damit aufgehoben.
editor-prop-gaps = Lücken
editor-gap-add = Lücke hinzufügen
editor-gap-same-scale = Gleicher Maßstab
editor-status-gap-added = Lücke hinzugefügt. Ziehe ein Ende, um sie zu ändern. Entf löscht die gewählte Lücke.
editor-status-gap-changed = Lücke geändert.
editor-status-gap-removed = Lücke gelöscht.
editor-number-bad-request = Die Anfrage zur Nummernlage ist ungültig.
editor-number-not-found = Die Bahn oder die Nummer gibt es nicht.
editor-numbers-heading = Postennummern
editor-numbers-hint = Im Bahnmodus platzierst du ein Nummernfeld durch Ziehen. Gestrichelte Felder sind automatisch platziert.
editor-numbers-for-all = für alle Bahnen
editor-numbers-place = Nummern platzieren
editor-numbers-overwrite = auch gesetzte Nummern ersetzen
editor-status-number-moved = Nummer verschoben.
editor-status-numbers-placed = Nummern platziert:
editor-status-number-selected = Ziehe die Nummer, um sie zu verschieben.
editor-prop-source = Platzierung
editor-number-source-course = für diese Bahn gesetzt
editor-number-source-central = am Posten für alle Bahnen gesetzt
editor-number-source-auto = automatisch
editor-status-number-shadowed = Am Posten gespeichert. Diese Bahn hat eine eigene Lage für die Nummer, deshalb bleibt das Feld stehen.
editor-status-number-clamped = Der Abstand wurde auf den nächsten erlaubten Wert gesetzt, zwischen 0,01 und 10 mm.
editor-special-kind = Art
editor-special-id = Kennung
editor-special-text = Text
editor-special-size = Größe (mm)
editor-key-special-tool = Werkzeug Sonderobjekt
editor-key-finish = Gerade gezeichnete Linie oder Fläche abschließen
editor-key-preview = Druckvorschau ein- oder ausschalten
editor-prop-points = Punkte
editor-prop-courses = Bahnen
editor-prop-courses-all = Keine Bahn angehakt: Das Objekt gehört zu allen Bahnen.
editor-prop-courses-some = Das Objekt gehört nur zu den angehakten Bahnen.
editor-prop-delete-special = Sonderobjekt löschen
editor-prop-text = Text
editor-prop-text-size = Größe (mm)
editor-prop-text-apply = Übernehmen
editor-prop-transform = Drehen und strecken
editor-prop-rotate = Drehen um (Grad, im Uhrzeigersinn)
editor-prop-stretch-x = Strecken x
editor-prop-stretch-y = Strecken y
editor-prop-stretch-lock = Gleicher Faktor für x und y
editor-prop-transform-no-extent = Ein Objekt aus einem Punkt hat keine Mitte, um die es sich drehen oder strecken ließe.
editor-status-special-moved = Objekt verschoben.
editor-status-special-rotated = Objekt gedreht.
editor-status-special-stretched = Objekt gestreckt.
editor-error-special-id = Gib eine Kennung mit 1 bis 200 Zeichen ohne Leerzeichen an den Enden ein, die kein anderes Sonderobjekt hat.
editor-status-special-tool = Sonderobjekt. Wähle eine Art und klicke dann in die Karte.
editor-status-draft-points = Punkte
editor-status-draft-hint = Klick fügt einen Punkt hinzu. Enter oder Doppelklick schließt ab, Esc bricht ab, Entf nimmt den letzten Punkt zurück.
editor-status-draft-cancelled = Zeichnung abgebrochen.
editor-status-draft-short = Zu wenige Punkte für diese Art. Füge weitere hinzu.
editor-status-special-added = Sonderobjekt hinzugefügt.
editor-status-special-deleted = Sonderobjekt gelöscht.
editor-status-special-courses = Bahnen des Sonderobjekts geändert.
editor-status-special-text-changed = Text geändert.
editor-symbols-bad-request = Die Spalte muss ein Buchstabe von C bis H sein.
editor-desc-heading = Postenbeschreibung
editor-desc-heading-special = Beschreibung von Start und Ziel
editor-desc-hint = Pfeiltasten bewegen, Enter wählt ein Symbol, Ziffern und Punkt springen zu einer Nummer.
editor-description-f-text = Text für Spalte F
editor-desc-none = Kein Symbol
editor-desc-loading = Symbole werden geladen.
editor-desc-failed = Die Symbole konnten nicht geladen werden.
editor-desc-selected = gewählt
editor-desc-current = aktueller Wert:
editor-status-described = Beschreibung geändert.
editor-severity-error = Fehler
editor-severity-warning = Warnung
editor-severity-hint = Hinweis
editor-findings-errors = Fehler
editor-findings-warnings = Warnungen
editor-findings-hints = Hinweise
editor-findings-open = Alle Befunde der Veranstaltung anzeigen
editor-findings-pending = Prüfung läuft.
editor-findings-failed = Die Prüfung konnte nicht laufen.
editor-findings-pick = Wähle einen Posten, eine Strecke oder eine Bahn, um ihre Befunde zu sehen. Die Statusleiste zählt die der ganzen Veranstaltung.
editor-findings-accepted = Hier akzeptiert
editor-findings-accept = Akzeptieren…
editor-findings-remove = Akzeptanz zurücknehmen
editor-findings-note = Begründung
editor-accept-title = Befund akzeptieren
editor-accept-label = Warum ist das in Ordnung? Die Begründung steht in der Projektdatei, höchstens 200 Zeichen.
editor-accept-ok = Akzeptieren
editor-error-accept-note = Schreibe eine Begründung von 1 bis 200 Zeichen.
editor-drawer-title = Befunde der Veranstaltung
editor-drawer-close = Schließen
editor-drawer-findings = Offene Befunde
editor-drawer-accepted = Akzeptiert
editor-drawer-unmatched = Akzeptanzen, die nichts mehr treffen
editor-drawer-skipped = Nicht geprüft
editor-drawer-none = Keine offenen Befunde.
editor-drawer-all-checked = Jede Regel ist gelaufen.
editor-status-accepted = Befund akzeptiert.
editor-status-acceptance-removed = Akzeptanz zurückgenommen.
editor-status-located = Auf der Karte gezeigt.

editor-export-xml-title = IOF-XML
editor-export-ppen-title = Nach Purple Pen exportieren
editor-export-ppen-intro = Wähle, wohin die Purple-Pen-Datei geht.
editor-export-ppen-linked = Verknüpfte Datei
editor-export-ppen-to-linked = In die verknüpfte Datei schreiben
editor-export-ppen-linked-note = Die verknüpfte Datei wird an Ort und Stelle aktualisiert. Rückgängig und Wiederholen sind danach leer.
editor-export-ppen-download = Neue Datei herunterladen
editor-export-ppen-download-note = Eine neue Datei aus dem aktuellen Projekt. Im Projekt wird nichts gespeichert.
editor-export-no-link = Diese Veranstaltung ist mit keiner Purple-Pen-Datei verknüpft. Der Befehl export --ppen DATEI legt eine an und verknüpft sie. Bis dahin lässt sich eine neue Datei herunterladen.
editor-export-link-refused = Die verknüpfte Purple-Pen-Datei muss auf .ppen enden und darf kein symbolischer Link sein. Es wurde nichts geschrieben.
editor-export-ppen-failed = Die Purple-Pen-Datei ließ sich nicht schreiben. Entweder passt das Projekt nicht zu seiner Karte, oder die vorhandene Datei ist keine lesbare Purple-Pen-Veranstaltung. Führe den Export auf der Kommandozeile aus, um die Einzelheiten zu sehen. Es wurde nichts geändert.
editor-export-bad-request = Die Export-Anfrage ist ungültig.
editor-import-title = Purple-Pen-Datei importieren
editor-import-file = Purple-Pen-Datei (.ppen)
editor-import-replace = Ersetzen, was die Veranstaltung jetzt hat
editor-import-replace-warning = Die Posten, Bahnen und Sonderobjekte dieser Veranstaltung werden durch die der Datei ersetzt. Rückgängig und Wiederholen sind danach leer.
editor-import-has-content = Diese Veranstaltung hat schon Posten, Bahnen oder Sonderobjekte. Setze das Häkchen bei Ersetzen, um sie zu überschreiben.
editor-import-ok = Importieren
editor-import-no-file = Wähle zuerst eine Datei.
editor-import-needs-replace = Diese Veranstaltung hat schon Posten, Bahnen oder Sonderobjekte. Setze das Häkchen bei Ersetzen, um sie zu überschreiben. Es wurde nichts geändert.
editor-import-invalid = Die Datei ist keine Purple-Pen-Veranstaltung, die der Editor lesen kann. Es wurde nichts geändert.
editor-import-too-large = Die Datei ist für den Editor zu groß. Es wurde nichts geändert.
editor-import-bad-request = Die Import-Anfrage ist ungültig.
editor-report-title-ppen = Purple-Pen-Export
editor-report-title-import = Purple-Pen-Import
editor-report-close = Schließen
editor-report-courses = Bahnen
editor-report-controls = Posten
editor-report-skipped = Ausgelassene Bahnen
editor-report-ids = Neue Purple-Pen-IDs gespeichert
editor-report-patched = Die verknüpfte Datei wurde an Ort und Stelle aktualisiert.
editor-report-created = Eine neue Datei wurde angelegt.
editor-report-linked-now = Die Datei ist jetzt mit der Veranstaltung verknüpft.
editor-report-notes = Hinweise
editor-report-no-notes = Keine Hinweise.
editor-report-xml-no-geo = Die Karte hat keine brauchbare Georeferenz, deshalb enthält die Datei keine geografischen Positionen.
editor-report-xml-skipped = Im IOF-XML ausgelassene Bahnen (Team-, Staffel- und Score-Bahnen)
editor-status-iof-downloaded = IOF-XML heruntergeladen.
editor-status-ppen-downloaded = Purple-Pen-Datei heruntergeladen.
editor-status-ppen-exported = Purple-Pen-Datei geschrieben.
editor-status-imported = Purple-Pen-Datei importiert.
editor-status-exchange-failed = Die Anfrage ist fehlgeschlagen. Es wurde nichts geändert.

editor-sync-warn-title = Vor dem Abgleich
editor-sync-warn-text = Schließe diese Veranstaltung in Purple Pen, bevor du abgleichst. Speichert Purple Pen später, geht verloren, was der Abgleich hinzugefügt hat.
editor-sync-warn-hide = In dieser Sitzung nicht mehr zeigen
editor-sync-warn-continue = Weiter
editor-sync-title = Mit Purple Pen abgleichen
editor-sync-linked = Verknüpfte Datei
editor-sync-checking = Projekt und Purple-Pen-Datei werden verglichen …
editor-sync-nothing = Nichts abzugleichen. Beide Dateien stimmen überein.
editor-sync-changes = Änderungen
editor-sync-side-ours = Courseplan
editor-sync-side-theirs = Purple Pen
editor-sync-side-both = beide
editor-sync-conflicts = Konflikte
editor-sync-conflicts-open = offen
editor-sync-col-base = Vorher
editor-sync-col-ours = Courseplan
editor-sync-col-theirs = Purple Pen
editor-sync-keep-ours = Courseplan behalten
editor-sync-take-theirs = Purple Pen übernehmen
editor-sync-all-ours = Alles von Courseplan
editor-sync-all-theirs = Alles von Purple Pen
editor-sync-all-note = Die beiden Knöpfe „Alle“ gleichen sofort ab und nehmen bei jedem offenen Konflikt diese Seite.
editor-sync-resolve-first = Wähle zuerst bei jedem Konflikt eine Seite. Dann ist „Abgleichen“ möglich.
editor-sync-history-note = Rückgängig und Wiederholen werden nach dem Abgleich geleert.
editor-sync-run = Abgleichen
editor-sync-run-first = Basiskopie anlegen
editor-sync-first-note = Die beiden Dateien stimmen überein, aber es gibt noch keine Basiskopie. Ohne sie gilt die nächste Änderung auf einer Seite als Konflikt. Dieser Schritt legt die Basiskopie an und ändert sonst nichts.
editor-sync-close = Schließen
editor-sync-stale = Eine gespeicherte Wahl passt nicht mehr, weil sich die Werte geändert haben:
editor-sync-done = Abgeglichen.
editor-sync-written-ppen = Die Purple-Pen-Datei wurde aktualisiert.
editor-sync-written-project = Das Projekt wurde aktualisiert.
editor-sync-conflicts-left = Es bleiben Konflikte. Es wurde nichts geschrieben.
editor-sync-notes = Hinweise
editor-sync-no-link = Diese Veranstaltung ist nicht mit einer Purple-Pen-Datei verknüpft. Der Befehl export --ppen DATEI legt eine an und verknüpft sie. Es wurde nichts geändert.
editor-sync-link-missing = Die verknüpfte Purple-Pen-Datei existiert nicht. Es wurde nichts geändert.
editor-sync-bad-request = Die Abgleich-Anfrage ist ungültig.
editor-sync-ppen-invalid = Die verknüpfte Purple-Pen-Datei lässt sich nicht abgleichen. Sie ist keine lesbare Purple-Pen-Veranstaltung oder passt nicht zur Karte. Öffne sie in Purple Pen und prüfe sie. Es wurde nichts geändert.
editor-sync-invalid = Die zusammengeführte Veranstaltung wäre ungültig. Führe den Abgleich auf der Kommandozeile aus, um die Einzelheiten zu sehen. Es wurde nichts geändert.
editor-status-synced = Mit Purple Pen abgeglichen.
editor-status-conflict-chosen = Wahl gespeichert.
editor-status-sync-failed = Der Abgleich ist fehlgeschlagen. Es wurde nichts geändert.

## Listen- und Kartenbefehle

cli-help-list = Posten, Bahnen, Sonderobjekte oder Kategorien eines Projekts als Tabelle oder JSON auflisten
cli-help-list-controls = Die Posten mit Kennung, Art, Lage in Kartenmillimetern und Nummernlage auflisten. Mit --json ist die Ausgabe die des MCP-Werkzeugs list_controls
cli-help-list-courses = Die Bahnen mit Art, Start, Ziel, Postenzahl, Länge in Kilometern, Steigung und Kategorien auflisten. Mit --json ist die Ausgabe die des MCP-Werkzeugs list_courses
cli-help-list-specials = Die Sonderobjekte mit Kennung, Art, Lage und Bahnen auflisten. Mit --json ist die Ausgabe die des MCP-Werkzeugs list_specials
cli-help-list-classes = Die Kategorien mit Regelkategorie und erwarteten Startern auflisten. Mit --json ist die Ausgabe die des MCP-Werkzeugs list_classes
cli-arg-list-controls-json = Die Ausgabe als JSON drucken, genau wie das MCP-Werkzeug sie gibt
cli-arg-list-courses-json = Die Ausgabe als JSON drucken, genau wie das MCP-Werkzeug sie gibt
cli-arg-list-specials-json = Die Ausgabe als JSON drucken, genau wie das MCP-Werkzeug sie gibt
cli-arg-list-classes-json = Die Ausgabe als JSON drucken, genau wie das MCP-Werkzeug sie gibt
cli-help-report = Berichte über die Bahnen: Bahnübersicht, Posten-Kreuzliste, Streckenlängen und Belastung von Posten und Strecken
cli-help-report-courses = Jede Bahn zusammenfassen: Art, Posten, Länge in Kilometern, Steigung, Teilnehmerzahl und Kategorien. Mit --json ist die Ausgabe die des MCP-Werkzeugs report_courses
cli-help-report-cross-reference = Zeigen, welche Bahn welchen Posten anläuft, mit den Postennummern; x heißt, dass eine Score-Bahn den Posten aufführt. Mit --json ist die Ausgabe die des MCP-Werkzeugs report_cross_reference
cli-help-report-leg-lengths = Die Strecken der Einzelbahnen mit ihrer gemessenen Länge auflisten, dazu je Bahn die kürzeste, die längste und die mittlere Strecke. Mit --json ist die Ausgabe die des MCP-Werkzeugs report_leg_lengths
cli-help-report-load = Die erwarteten Teilnehmer je Posten und je Strecke zusammenzählen. Mit --json ist die Ausgabe die des MCP-Werkzeugs report_load
cli-arg-report-courses-json = Die Ausgabe als JSON drucken, genau wie das MCP-Werkzeug sie gibt
cli-arg-report-cross-reference-json = Die Ausgabe als JSON drucken, genau wie das MCP-Werkzeug sie gibt
cli-arg-report-leg-lengths-json = Die Ausgabe als JSON drucken, genau wie das MCP-Werkzeug sie gibt
cli-arg-report-load-json = Die Ausgabe als JSON drucken, genau wie das MCP-Werkzeug sie gibt
cli-help-map = Den Umfang der Karte und die Kartenobjekte nahe einem Punkt zeigen
cli-help-map-extent = Den Umfang des Karteninhalts in Kartenmillimetern, den Maßstab und die Kartenart zeigen. Mit --json ist die Ausgabe die des MCP-Werkzeugs map_extent
cli-help-map-near = Die Kartenobjekte im Umkreis eines Punkts auflisten, das nächste zuerst. Punkte und Radius sind Kartenmillimeter im Rahmen der .omap-Datei. Mit --json ist die Ausgabe die des MCP-Werkzeugs map_features_near
cli-arg-map-extent-json = Die Ausgabe als JSON drucken, genau wie das MCP-Werkzeug sie gibt
cli-arg-map-near-at = Der Punkt: X,Y in Kartenmillimetern
cli-arg-map-near-radius = Suchradius in Kartenmillimetern, größer als 0
cli-arg-map-near-limit = Höchstzahl der Objekte, 1 bis 200 [Standard: 20]
cli-arg-map-near-json = Die Ausgabe als JSON drucken, genau wie das MCP-Werkzeug sie gibt
cli-col-code = Kennung
cli-col-kind = Art
cli-col-position = Lage
cli-col-number = Nummer
cli-col-name = Name
cli-col-start = Start
cli-col-finish = Ziel
cli-col-controls = Posten
cli-col-length = km
cli-col-climb = Steigung m
cli-col-classes = Kategorien
cli-col-first = erste Nummer
cli-col-id = Kennung
cli-col-courses = Bahnen
cli-col-category = Regelkategorie
cli-col-starters = Starter
cli-col-distance = mm
cli-col-symbol = Symbol
cli-col-geometry = Geometrie
cli-col-part = Teil
cli-col-title = Zweittitel
cli-col-load = Teilnehmer
cli-col-hidden = ausgeblendet
cli-col-course = Bahn
cli-col-from = von
cli-col-to = nach
cli-col-min = kürzeste km
cli-col-max = längste km
cli-col-mean = mittlere km
cli-col-without-load = ohne Teilnehmerzahl
cli-list-empty = nichts aufzulisten
cli-list-points = { $count } Punkte
cli-map-kind-point = Punkt
cli-map-kind-line = Linie
cli-map-kind-area = Fläche
cli-map-extent = Umfang: { $min } bis { $max } mm
cli-map-extent-none = Umfang: Die Karte hat keinen Inhalt
cli-map-scale = Maßstab: 1:{ $scale }
cli-map-near-total = { $count } von { $total } Objekten gezeigt
cli-map-bad-radius = { $value } ist kein Radius. Gib eine Zahl in Kartenmillimetern über 0 an, mit Punkt als Dezimaltrenner
cli-arg-event-start-window-none = Das Startfenster entfernen, statt es zu setzen
cli-event-start-window-removed = Startfenster entfernt
cli-event-date-set = Datum auf { $value } gesetzt
cli-event-date-removed = Datum entfernt
cli-event-organizer-set = Veranstalter auf { $value } gesetzt
cli-event-organizer-removed = Veranstalter entfernt
error-model-link-to-unknown-control = Bahn { $course } hat eine Verbindung zwischen { $a } und { $b }, aber { $code } gehört nicht zu ihren Posten
error-model-link-to-itself = Bahn { $course } verbindet Posten { $code } mit sich selbst
error-model-duplicate-link = Bahn { $course } verbindet { $a } und { $b } mehr als einmal
error-model-link-branches = Bahn { $course } verbindet Posten { $code } mit mehr als zwei Posten; Verbindungen müssen Ketten bilden
error-model-score-setting-out-of-range = Score-Einstellung { $what } liegt außerhalb des Bereichs: { $reason }
word-score-problem-must-be-1-to-9 = muss 1 bis 9 sein
word-score-problem-must-be-more-than-0 = muss größer als 0 sein
word-score-problem-low-is-above-high = der untere Wert liegt über dem oberen
word-score-problem-must-not-exceed-100 = darf 100 nicht überschreiten
error-model-link-cycle = Bahn { $course } verbindet { $a } und { $b } und schließt damit einen Kreis; Verbindungen müssen Ketten bilden
word-score-problem-must-be-below-the-good-pace = muss unter der Pace des guten Läufers liegen
word-score-problem-must-be-0-to-10 = muss zwischen 0 und 10 liegen
word-score-problem-must-be-20-to-300 = muss zwischen 20 und 300 liegen
word-score-problem-must-be-50-to-2000 = muss zwischen 50 und 2000 liegen
word-score-problem-must-be-0-to-200 = muss zwischen 0 und 200 liegen
word-score-problem-must-not-start-below-the-good-band = darf nicht unter dem Band des guten Läufers beginnen

## Score-Bahnen (ADR 0067)

word-what-link = Verbindung
error-edit-score-course = Bahn { $course } ist eine Score-Bahn. Diese Änderung gibt es nur für Einzelbahnen
error-edit-not-score-course = Bahn { $course } ist keine Score-Bahn
error-edit-value-disagrees = Der Code von Posten { $code } trägt den Wert { $expected }, nicht { $value }. Ändere stattdessen den Code, der Wert folgt ihm
error-edit-code-carries-no-value = Der Code von Posten { $code } trägt keinen Wert. Gib einen an
error-edit-duplicate-score-control = Posten { $code } steht zweimal in der Score-Bahn
error-edit-bad-time-limit = Das Zeitlimit muss mindestens 1 Minute betragen
error-edit-value-max-below-control = Der höchste Wert kann nicht { $value_max } sein: Posten { $code } ist { $value } Punkte wert. Gib diesem Posten zuerst einen anderen Code oder entferne ihn.
error-score-unreachable = Auf dieser Karte gibt es keinen Weg von ({ $from_x }, { $from_y }) nach ({ $to_x }, { $to_y })
error-score-start-unreachable = Der Start bei ({ $x }, { $y }) ist nicht erreichbar, er liegt in einem gesperrten Bereich
error-score-finish-unreachable = Das Ziel bei ({ $x }, { $y }) ist nicht erreichbar, es liegt in einem gesperrten Bereich
error-score-start-finish-too-far = Start bei ({ $start_x }, { $start_y }) und Ziel bei ({ $finish_x }, { $finish_y }) liegen { $metres } m auseinander. Eine erzeugte Bahn erlaubt höchstens { $limit } m. Verschiebe einen von beiden oder erhöhe die Einstellung start_finish_max_m (score settings --start-finish-max).
error-score-end-too-close-to-map-edge = { $kind ->
        [start] Der Start
       *[finish] Das Ziel
    } bei ({ $x }, { $y }) ist { $metres } m vom Rand der kartierten Fläche entfernt. Eine erzeugte Bahn braucht mindestens { $limit } m. Verschiebe es nach innen oder senke die Einstellung map_margin_m (score settings --map-margin).
error-score-map-empty = Die Karte hat keine Objekte, daher gibt es nichts, worauf sich Wege suchen lassen
error-score-bad-route-setting = Die Wegeeinstellung { $name } liegt außerhalb des Bereichs: { $value }
error-score-grid-too-large = Die Karte bräuchte { $cells } Rasterzellen, mehr als die Grenze von { $limit }
error-score-code-space-exhausted = Für die gewünschten Posten sind nur noch { $limit } freie Codes übrig
error-score-value-space-exhausted = Nur { $limit } freie Codes tragen den Wert { $value }, gewünscht waren mehr Posten dieses Werts
error-score-bad-value = Ein Postenwert muss von 1 bis { $value_max } reichen, nicht { $value }
error-score-positions-mismatch = { $values } Werte, aber { $coords } Positionen angegeben
error-score-link-does-not-fit = Die Verbindung zwischen Posten { $a } und { $b } passt nicht ins Zeitlimit
error-score-bad-link = Die Verbindung zwischen Posten { $a } und { $b } nennt einen Posten, den es nicht gibt, oder zweimal denselben
error-score-link-end-not-candidate = Ein Ende der gewünschten Verbindung { $link } liegt auf keinem Kandidaten
error-score-links-not-a-chain = Die Verbindungen an Posten { $control } bilden keine Kette: Ein Posten hat höchstens zwei Verbindungen, und sie dürfen keinen Ring schließen
error-score-link-tour-not-found = Es wurde keine Runde gefunden, die alle Verbindungen im Zeitlimit hält. Die Verbindung zwischen Posten { $a } und { $b } passt am schlechtesten. Bei größeren Bahnen sucht das Programm nicht erschöpfend, das ist also kein Beweis
mcp-error-no-score-settings-change = nichts zu ändern; gib mindestens eines von value_max, good_pace_s_per_km, very_good_pace_s_per_km, good_band_percent, very_good_band_percent, band_tolerance_percent, mix_hard_percent, seed, value1_min_m, min_gap_m, max_reach_m, auto_reach, high_value_gap_m, dead_end_max_m, start_finish_max_m und map_margin_m an
mcp-error-no-score-course-change = nichts zu ändern; gib time_limit_min, penalty_per_min, no_penalty oder score_column an
mcp-error-bad-score-column = die Beschreibungsspalte „{ $value }“ ist nicht bekannt; nimm a, b, h oder none
mcp-error-score-code-empty = Ein Posten einer Score-Bahn braucht einen Code
mcp-tool-add-score-course = Eine Score-Bahn ohne Posten anlegen, aus Start, Ziel und einem Zeitlimit in Minuten. Ohne Abzug speichert die Bahn keinen und nimmt den Standard: den höchsten Postenwert der Bahn, mindestens value_max, damit sich eine Minute zu viel nie lohnt. Gibt name, time_limit_min, penalty_per_min und penalty_is_default zurück. Die Posten kommen mit set_score_controls dazu.
mcp-tool-set-score-controls = Die Posten einer Score-Bahn ersetzen, in beliebiger Reihenfolge. Jeder Eintrag hat einen Code und kann einen Wert haben. Ohne Wert gibt der Code ihn vor: die zweite Ziffer eines zweistelligen Codes, die letzte eines längeren. Ein Wert, der vom Code abweicht, wird abgelehnt, ebenso einer außerhalb von 1 bis value_max. Ein Posten braucht einen Code und darf nur einmal vorkommen, und ein Posten, den eine Verbindung nennt, lässt sich nicht weglassen. Ein Standardabzug folgt den Posten von selbst. Gibt name, controls mit code und value, penalty_per_min und penalty_is_default zurück.
mcp-tool-set-control-value = Den Wert eines Postens einer Score-Bahn setzen. Der Code trägt den Wert, daher wird nur der Wert des Codes angenommen; um einem Posten einen anderen Wert zu geben, ändere seinen Code mit set_control_code, der Wert folgt. Der Aufruf repariert einen gespeicherten Wert, der nicht mehr zum Code passt. Gibt name, code und value zurück.
mcp-tool-add-score-link = Verlangen, dass zwei Posten einer Score-Bahn direkt nacheinander gelaufen werden, in beliebiger Richtung. Wer es nicht tut, wird disqualifiziert. Beide Posten müssen zur Bahn gehören, ein Posten hat höchstens zwei Verbindungen, und Verbindungen dürfen keinen Ring schließen. Gibt name, a, b und links zurück, alle Verbindungen der Bahn.
mcp-tool-remove-score-link = Die Verbindung zwischen zwei Posten einer Score-Bahn entfernen; die Reihenfolge der beiden ist gleich. Gibt name, a, b und links zurück, die verbleibenden Verbindungen.
mcp-tool-set-score-settings = Die Score-Einstellungen ändern, die alle Score-Bahnen der Veranstaltung teilen: value_max (höchster Punktewert, 1 bis 9), good_pace_s_per_km und very_good_pace_s_per_km (Sekunden je Kilometer), good_band_percent und very_good_band_percent (Zielbänder als [unten, oben] in Prozent; der gute Läufer holt diesen Anteil aller Punkte, der sehr gute Läufer ist nach diesem Anteil des Limits im Ziel), band_tolerance_percent (Prozentpunkte außerhalb eines Bandes, die noch als nahe am Ziel gelten, 0 bis 10), mix_hard_percent (Anteil schwerer Posten), seed (legt die Entwurfssuche fest), value1_min_m (kleinster Abstand eines Postens von Start und Ziel in Metern), min_gap_m (kleinster Abstand zweier Posten, mindestens 100 m), max_reach_m (größter Abstand vom Start; auto_reach stellt ihn zurück auf ein Viertel der Strecke, die der gute Läufer im Zeitlimit schafft), high_value_gap_m (kleinster Abstand zweier hochwertiger Posten), dead_end_max_m (größte Strecke in eine Sackgasse hinein, die ein Posten verlangen darf, 20 bis 300 m, Standard 60), start_finish_max_m (größter Abstand zwischen Start und Ziel einer erzeugten Bahn, 50 bis 2000 m, Standard 400) und map_margin_m (kleinster Abstand von Start, Ziel und Posten zum Rand der kartierten Fläche, 0 bis 200 m, Standard 50). Die letzten drei steuern auch check, das warnt, einen Hinweis gibt oder einen Fehler meldet. Nicht genannte Felder bleiben. Gibt alle Einstellungen zurück.
mcp-tool-set-score-course-details = Das Zeitlimit in Minuten, den Abzug je angefangene Minute oder die Beschreibungsspalte, die die Punkte zeigt (score_column: a, b, h oder none), einer Score-Bahn ändern. penalty_per_min speichert einen Abzug; no_penalty kehrt zum Standard zurück, dem höchsten Postenwert der Bahn, mindestens value_max. Gibt name, time_limit_min, penalty_per_min und penalty_is_default zurück.
mcp-param-time-limit-min = Zeitlimit in Minuten, mindestens 1
mcp-param-penalty-per-min = Abzug in Punkten je angefangene Minute über dem Limit [Standard: der höchste Postenwert der Bahn, mindestens value_max]
mcp-param-set-score-course-details-time-limit-min = Zeitlimit in Minuten, mindestens 1 [Standard: unverändert]
mcp-param-set-score-course-details-penalty-per-min = Abzug in Punkten je angefangene Minute über dem Limit [Standard: unverändert]
mcp-param-set-score-course-details-no-penalty = Zum Standardabzug zurückkehren, dem höchsten Postenwert der Bahn, mindestens value_max [Standard: false]
mcp-param-set-score-course-details-score-column = Die Spalte der Beschreibung, die die Punkte der Posten zeigt: a, b, h oder none [Vorgabe: a]
mcp-param-set-score-controls-controls = Die Posten der Bahn, jeder ein Objekt mit code und optional value
mcp-param-set-score-controls-value = Punkte des Postens [Standard: der Wert, den der Code trägt]
mcp-param-value = Punkte des Postens, von 1 bis zum höchsten Wert der Veranstaltung
mcp-param-a = Ein Posten der Verbindung, ein Code
mcp-param-b = Der andere Posten der Verbindung, ein Code
mcp-param-value-max = Höchster Punktewert, 1 bis 9
mcp-param-good-pace-s-per-km = Pace eines guten Läufers in Sekunden je Kilometer
mcp-param-very-good-pace-s-per-km = Pace eines sehr guten Läufers in Sekunden je Kilometer, unter der Pace eines guten Läufers
mcp-param-good-band-percent = Zielband des guten Läufers als [unten, oben], Anteil an allen Punkten in Prozent [Standard: 87 und 93]
mcp-param-very-good-band-percent = Zielband des sehr guten Läufers als [unten, oben], Zielzeit als Anteil am Zeitlimit in Prozent [Standard: 95 und 100]
mcp-param-band-tolerance-percent = Prozentpunkte außerhalb eines Bandes, die noch als nahe am Ziel gelten, 0 bis 10 [Standard: 3]
mcp-param-mix-hard-percent = Anteil schwerer Posten in der Mischung, 0 bis 100 Prozent
mcp-param-seed = Startwert der Entwurfssuche; derselbe Startwert gibt denselben Entwurf
cli-help-score = Score-Bahnen bearbeiten: Posten mit Werten, Pflichtverbindungen, Einstellungen
cli-help-score-controls = Die Posten einer Score-Bahn ersetzen. Jeder Posten ist ein Code, wahlweise gefolgt von = und seinem Wert; ohne Wert gibt der Code ihn vor
cli-help-score-value = Den Wert eines Postens einer Score-Bahn setzen. Der Code trägt den Wert, daher wird nur dieser Wert angenommen; zum Ändern des Werts den Code ändern
cli-help-score-link = Pflichtverbindungen einer Score-Bahn hinzufügen oder entfernen
cli-help-score-link-add = Verlangen, dass zwei Posten direkt nacheinander gelaufen werden, in beliebiger Richtung
cli-help-score-link-remove = Die Verbindung zwischen zwei Posten entfernen
cli-help-score-settings = Die Score-Einstellungen der Veranstaltung ändern
cli-help-score-course = Eine Score-Bahn ändern
cli-help-score-course-set = Zeitlimit, Abzug oder Punktespalte einer Score-Bahn ändern; --no-penalty setzt den Abzug auf die Vorgabe zurück
cli-arg-score-controls-codes = Posten, durch Kommas getrennt, zum Beispiel 31,42 oder 31=1,42=2
cli-arg-score-value-value = Punkte des Postens
cli-arg-score-json = Die Antwort als JSON ausgeben, dieselbe wie das MCP-Werkzeug
cli-arg-score-link-a = Ein Posten der Verbindung
cli-arg-score-link-b = Der andere Posten der Verbindung
cli-arg-score-settings-value-max = Höchster Punktewert, 1 bis 9
cli-arg-score-settings-good-pace = Pace eines guten Läufers, in Sekunden je Kilometer oder als m:ss
cli-arg-score-settings-very-good-pace = Pace eines sehr guten Läufers, in Sekunden je Kilometer oder als m:ss
cli-arg-score-settings-good-band = Zielband des guten Läufers, Anteil an allen Punkten in Prozent, als MIN-MAX [Standard: 87-93]
cli-arg-score-settings-very-good-band = Zielband des sehr guten Läufers, Zielzeit als Anteil am Limit in Prozent, als MIN-MAX [Standard: 95-100]
cli-arg-score-settings-band-tolerance = Prozentpunkte außerhalb eines Bandes, die noch als nahe am Ziel gelten, 0 bis 10 [Standard: 3]
cli-arg-score-settings-mix-hard = Anteil schwerer Posten in der Mischung, 0 bis 100 Prozent
cli-arg-score-settings-seed = Startwert der Entwurfssuche
cli-arg-score-settings-value1-min = Kleinster Abstand eines Postens von Start und Ziel in Metern, ab dem Wert 1 beginnt
cli-arg-score-settings-min-gap = Kleinster Abstand zweier Posten in Metern, mindestens 100
cli-arg-score-settings-max-reach = Größter Abstand eines Postens vom Start in Metern
cli-arg-score-settings-auto-reach = Reichweite aus dem Zeitlimit: ein Viertel der Strecke, die der gute Läufer schafft
cli-arg-score-settings-high-value-gap = Kleinster Abstand zweier hochwertiger Posten in Metern
cli-arg-score-settings-dead-end-max = Größte Strecke in Metern in eine Sackgasse hinein, die ein Posten verlangen darf, 20 bis 300 [Standard: 60]
cli-arg-score-settings-start-finish-max = Größter Abstand in Metern zwischen Start und Ziel einer erzeugten Bahn, 50 bis 2000 [Standard: 400]
cli-arg-score-settings-map-margin = Kleinster Abstand in Metern von Start, Ziel und Posten zum Rand der kartierten Fläche, 0 bis 200 [Standard: 50]
cli-score-reach-automatic = automatisch
mcp-param-value1-min-m = Kleinster Abstand eines Postens von Start und Ziel in Metern
mcp-param-min-gap-m = Kleinster Abstand zweier Posten in Metern, mindestens 100
mcp-param-max-reach-m = Größter Abstand eines Postens vom Start in Metern
mcp-param-auto-reach = true stellt die Reichweite auf automatisch zurück: ein Viertel der Strecke, die der gute Läufer im Zeitlimit schafft
mcp-param-dead-end-max-m = Größte Strecke in Metern in eine Sackgasse hinein, die ein Posten verlangen darf, 20 bis 300 [Standard: 60]. Entwurf und Vorschlag lassen tiefere Stellen aus, check warnt vor tieferen Posten.
mcp-param-start-finish-max-m = Größter Abstand in Metern zwischen Start und Ziel einer erzeugten Bahn, 50 bis 2000 [Standard: 400]. Ein Entwurf lehnt ein weiteres Paar ab, check gibt für ein weiteres einen Hinweis.
mcp-param-map-margin-m = Kleinster Abstand in Metern von Start, Ziel und Posten zum Rand der kartierten Fläche, 0 bis 200 [Standard: 50]. Entwurf und Vorschlag halten ihn ein, check meldet einen kleineren als Fehler.
mcp-param-high-value-gap-m = Kleinster Abstand zweier hochwertiger Posten in Metern (die oberen 40 Prozent der Werte)
editor-score-value1-min = Wert 1 ab (m)
editor-score-min-gap = Posten auseinander (m)
editor-score-max-reach = Reichweite vom Start (m, leer: automatisch)
editor-score-high-value-gap = Hohe Werte auseinander (m)
editor-score-dead-end-max = Tiefste Sackgasse (m)
editor-score-start-finish-max = Start bis Ziel höchstens (m)
editor-score-map-margin = Abstand vom Kartenrand (m)
cli-arg-score-course-set-time-limit = Zeitlimit in Minuten
cli-arg-score-course-set-penalty = Abzug in Punkten je angefangene Minute über dem Limit
cli-arg-score-course-set-no-penalty = Zum Standardabzug zurückkehren, dem höchsten Postenwert der Bahn, mindestens dem höchsten Wert der Veranstaltung
cli-arg-score-course-set-column = Die Spalte der Beschreibung, die die Punkte der Posten zeigt: a, b, h oder none
cli-arg-course-add-kind = Art der Bahn, individual oder score
cli-arg-course-add-time-limit = Zeitlimit in Minuten; für eine Score-Bahn nötig
cli-arg-course-add-json = Die Antwort als JSON ausgeben, dieselbe wie das MCP-Werkzeug
cli-arg-course-add-penalty = Abzug in Punkten je angefangene Minute über dem Limit [Standard: der höchste Postenwert der Bahn, mindestens der höchste Wert der Veranstaltung]
cli-score-course-added = Score-Bahn { $name } angelegt: { $limit } Minuten, { $penalty } Punkte Abzug je Minute über dem Limit{ $default ->
    [yes] { " " }(der Standard)
   *[no] { "" }
}
cli-score-controls = { $name }: { $count } Posten, { $total } Punkte ({ $list })
cli-score-value = Posten { $code } von { $name } zählt { $value } Punkte
cli-score-link-added = { $a } und { $b } in { $name } verbunden
cli-score-link-removed = Verbindung zwischen { $a } und { $b } in { $name } entfernt
cli-score-settings = Score-Einstellungen: höchster Wert { $value_max }, guter Läufer { $good } s/km, sehr guter Läufer { $very_good } s/km, Band des guten Läufers { $good_band } Prozent, Band des sehr guten Läufers { $very_good_band } Prozent, Toleranz { $tolerance } Prozentpunkte, { $mix_hard } Prozent schwere Posten, Startwert { $seed }, Wert 1 ab { $value1_min } m, Posten { $min_gap } m auseinander, hohe Werte { $high_gap } m auseinander, Reichweite { $reach }, tiefste Sackgasse { $dead_end } m, Start bis Ziel höchstens { $start_finish } m, { $map_margin } m vom Kartenrand
cli-score-course-set = { $name }: { $limit } Minuten, { $penalty } Punkte Abzug je Minute über dem Limit{ $default ->
    [yes] { " " }(der Standard)
   *[no] { "" }
}
cli-score-bad-band = { $value } ist kein Band; schreibe zwei ganze Prozentzahlen, die kleinere zuerst, etwa 87-93
cli-score-bad-pace = { $value } ist keine Pace; gib Sekunden je Kilometer an, etwa 250, oder Minuten und Sekunden, etwa 4:10
cli-score-bad-control = { $value } ist kein Posten mit Wert; schreibe den Code oder den Code, = und den Wert, etwa 31 oder 31=1
cli-course-add-score-only = --time-limit und --penalty gehören zu --kind score
cli-course-add-needs-time-limit = eine Score-Bahn braucht --time-limit
cli-course-add-individual-only = --controls, --classes, --climb und --print-scale gelten nicht für --kind score; die Posten kommen mit score controls, die Klassen mit course set
editor-op-add-score-course = Score-Bahn hinzufügen
editor-op-set-score-controls = Score-Posten ändern
editor-op-set-control-value = Postenwert setzen
editor-op-add-score-link = Verbindung hinzufügen
editor-op-remove-score-link = Verbindung entfernen
editor-op-reject-site = Standort ablehnen
editor-op-unreject-site = Ablehnung zurücknehmen
editor-op-set-score-settings = Score-Einstellungen ändern
editor-op-set-score-course-details = Score-Bahn ändern
editor-op-add-fork = Gabelung hinzufügen
editor-op-add-loop = Schleife hinzufügen
editor-op-set-branch = Zweig ändern
editor-op-remove-split = Gabelung oder Schleife entfernen
score-near-suffix = Das liegt innerhalb der Toleranz von { $tolerance } Prozentpunkten und gilt als nahe am Ziel.
score-miss-good-below = Der gute Läufer holt { $percent } Prozent aller Punkte, { $miss } Prozentpunkte unter dem Band von { $low } bis { $high } Prozent. Die Menge ist für das Limit zu lang.
score-miss-good-above = Der gute Läufer holt { $percent } Prozent aller Punkte, { $miss } Prozentpunkte über dem Band von { $low } bis { $high } Prozent. Die Menge ist für das Limit zu kurz.
score-miss-very-good-misses = Der sehr gute Läufer schafft nicht alle Posten im Limit. { $missing } Punkte, { $miss } Prozent aller Punkte, bleiben außer Reichweite.
score-miss-very-good-over = Der sehr gute Läufer braucht { $percent } Prozent des Limits für alle Posten, { $miss } Prozentpunkte zu viel.
score-miss-very-good-early = Der sehr gute Läufer holt alle Posten und ist nach { $percent } Prozent des Limits im Ziel, { $miss } Prozentpunkte vor dem Band von { $low } bis { $high } Prozent.
score-draft-best = Der nächste Versuch hat { $count } Posten mit { $points } Punkten.
score-draft-hint-limit-up = Ein längeres Zeitlimit würde helfen.
score-draft-hint-limit-down = Ein kürzeres Zeitlimit würde helfen.
score-draft-hint-more-candidates = Die Karte bietet für dieses Limit zu wenige geeignete Stellen. Mehr Kartenobjekte oder ein kürzeres Limit würden helfen.
score-draft-hint-code-space = Die Karte hat genug Stellen, aber die freien Codes gehen vorher aus. Erhöhe den höchsten Wert in den Score-Einstellungen (höchstens 9) oder gib Codes auf der Karte frei.
score-draft-hint-faster-profile = Der gute Läufer holt zu wenige Punkte. Ein schnelleres Tempo für den guten Läufer in den Score-Einstellungen würde helfen.
score-draft-hint-impossible = Mit diesen Eingaben hilft weder ein anderes Limit noch ein anderes Tempo. Prüfe Start, Ziel und Verbindungen.
mcp-error-score-no-start = das Event hat keinen Start; lege zuerst mit add_special einen an
mcp-error-score-no-finish = das Event hat kein Ziel; lege zuerst mit add_special eines an
mcp-error-score-bad-distance = { $value } ist keine Entfernung; gib Kartenmillimeter an, null oder mehr
mcp-error-score-draft-ends = die Score-Bahn { $name } hat schon Start und Ziel; lass start und finish weg oder nenne die der Bahn
mcp-tool-score-suggest = Schlägt Postenstellen für eine Score-Bahn aus der Karte vor, nach Routenwahl geordnet. Jeder Kandidat hat eine Position in Kartenmillimetern, den Symbolcode seines Objekts, route_choice und difficulty von 0 bis 1, effort_s (Sekunden vom Start für den guten Läufer) und den vorgeschlagenen Wert. Schreibt nichts. Braucht auf einer großen Karte Sekunden. Start und Ziel sind standardmäßig die der genannten Bahn, sonst der jeweils erste im Event; liegt ein Ende in einem gesperrten Gebiet, wird es abgelehnt.
mcp-tool-score-draft = Entwirft eine Score-Bahn: Posten mit Werten und Codes, sodass der gute Läufer im Zeitlimit etwa 90 Prozent aller Punkte holt und der sehr gute Läufer alle Posten schafft und knapp unter dem Limit ins Ziel kommt. Schreibt nichts, solange apply nicht true ist; dann legt es die Score-Bahn an oder ersetzt die Posten einer vorhandenen Score-Bahn, eine Bahn anderer Art wird abgelehnt. links nennt Paare von Positionen, jede aus score_suggest, die direkt nacheinander gelaufen werden. Die Bänder sind Zielwerte mit einer Toleranz (Einstellungen good_band_percent, very_good_band_percent und band_tolerance_percent). Die Antwort length.state nennt in_band, near (innerhalb der Toleranz, ein Erfolg, die Abweichung steht in length.issues) oder missed; ein Entwurf, der verfehlt, kommt als Fehler zurück, der jede Abweichung mit ihrer Größe nennt und was helfen würde. Braucht Sekunden.
mcp-tool-score-length = Analysiert die Länge einer vorhandenen Score-Bahn: die besten Runden des guten und des sehr guten Läufers im Limit, den Anteil an Punkten und am Limit und jede Abweichung von den Bändern mit ihrer Größe. length.state ist in_band, near (innerhalb der Toleranz) oder missed. Meldet nur; ändert die Bahn nie.
mcp-param-reject-site-at = Position des abzulehnenden Standorts in Kartenmillimetern im Kartenmaßstab; ein Kandidat aus score_suggest hat eine. Ein Standort innerhalb von 3 m eines abgelehnten gilt als derselbe
mcp-param-unreject-site-at = Position des Standorts, dessen Ablehnung zurückgenommen wird, in Kartenmillimetern im Kartenmaßstab; jeder abgelehnte Standort innerhalb von 3 m davon entfällt
mcp-param-score-suggest-limit = Höchstzahl der Kandidaten [Standard: 60, höchstens 200]
mcp-param-score-suggest-min-distance-mm = Kleinster Abstand in Kartenmillimetern zwischen Kandidaten, Posten, Start und Ziel [Standard: 15 m im Gelände bei 1:4000 und größeren Maßstäben, sonst 30 m]
mcp-param-score-suggest-course = Name einer Score-Bahn. Ihr Start und ihr Ziel werden benutzt; eine zusätzlich angegebene Start- oder Ziel-Id hat Vorrang
mcp-param-score-suggest-start = Id des Start-Sonderobjekts [Standard: der erste Start]
mcp-param-score-suggest-finish = Id des Ziel-Sonderobjekts [Standard: das erste Ziel]
mcp-param-score-draft-start = Id des Start-Sonderobjekts einer neuen Bahn [Standard: der erste Start]
mcp-param-score-draft-finish = Id des Ziel-Sonderobjekts einer neuen Bahn [Standard: das erste Ziel]
mcp-param-score-draft-links = Paare von Positionen, die direkt nacheinander gelaufen werden; jedes Ende ist die Position eines Kandidaten aus score_suggest
mcp-param-score-draft-a = Ein Ende der Verbindung, eine Position in Kartenmillimetern
mcp-param-score-draft-b = Das andere Ende der Verbindung, eine Position in Kartenmillimetern
mcp-param-score-draft-apply = Den Entwurf als Score-Bahn schreiben [Standard: false, der Entwurf wird nur zurückgegeben]
editor-op-score-draft = Score-Bahn entwerfen
editor-op-score-apply-draft = Score-Entwurf übernehmen
editor-score-heading = Score-Bahn
editor-score-limit = Zeitlimit (Minuten)
editor-score-column = Punkte in Spalte
editor-score-column-none = nicht angezeigt
editor-score-penalty = Strafpunkte je Minute darüber
editor-score-penalty-default = Standardstrafe
editor-score-controls = Posten und Werte
editor-score-col-code = Code
editor-score-col-value = Wert
editor-score-col-choice = Routenwahl
editor-score-col-difficulty = Schwierigkeit
editor-score-col-effort = Ab Start (s)
editor-score-links = Pflichtverbindungen
editor-score-links-none = Keine Verbindungen.
editor-score-link-hint = Eine Verbindung ist als gestrichelte Linie zwischen ihren beiden Posten gezeichnet.
editor-score-link-remove = Verbindung entfernen
editor-score-link-add = Verbindung hinzufügen
editor-score-link-a = Erster Posten
editor-score-link-b = Zweiter Posten
editor-score-rejected = Abgelehnte Standorte
editor-score-rejected-none = Keine abgelehnten Standorte.
editor-score-unreject = Zurücknehmen
editor-score-status-unrejected = Ablehnung zurückgenommen. Der Standort kann wieder vorgeschlagen werden.
editor-score-settings = Läufer und Mischung (alle Score-Bahnen)
editor-score-value-max = Höchster Wert
editor-score-good-pace = Tempo guter Läufer (s je km)
editor-score-very-good-pace = Tempo sehr guter Läufer (s je km)
editor-score-mix-hard = Schwere Posten (Prozent)
editor-score-seed = Startwert des Entwurfs
editor-score-good-band-low = Ziel des guten Läufers von (Prozent aller Punkte)
editor-score-good-band-high = Ziel des guten Läufers bis (Prozent aller Punkte)
editor-score-very-good-band-low = Ziel des sehr guten Läufers von (Zielzeit, Prozent des Limits)
editor-score-very-good-band-high = Ziel des sehr guten Läufers bis (Zielzeit, Prozent des Limits)
editor-score-band-tolerance = Toleranz um die Ziele (Prozentpunkte)
editor-score-suggest = Posten vorschlagen
editor-score-draft = Bahn entwerfen
editor-score-length-run = Länge prüfen
editor-score-forest-note = Vorschlag, Entwurf und Längenprüfung gibt es auf einer Waldkarte nicht: Die Routensuche kennt weder Höhe noch Vegetationsgeschwindigkeit. Posten, Werte und Verbindungen lassen sich von Hand setzen.
editor-score-apply = Entwurf übernehmen
editor-score-discard = Verwerfen
editor-score-accept = Übernehmen
editor-score-working = Läuft. Das kann einige Sekunden dauern.
editor-score-candidates = Kandidaten
editor-score-candidates-hint = Kandidaten und Entwürfe sind als gestrichelte Kreise mit ihrem Wert gezeichnet. Sie sind nicht gespeichert, bis du sie übernimmst.
editor-score-no-code-hint = Einige Kandidaten haben keinen freien Code, weil die Codes für ihren Wert aufgebraucht sind. Erhöhe den höchsten Wert oder entferne Posten.
editor-score-no-code = Kein freier Code
editor-score-draft-result = Entwurf
editor-score-draft-hard = Schwere Posten (tatsächlich / gewünscht)
editor-score-length-heading = Längenbericht
editor-score-good = Guter Läufer, Punkte
editor-score-good-share = Guter Läufer, Anteil aller Punkte
editor-score-very-good = Sehr guter Läufer, Punkte
editor-score-very-good-share = Sehr guter Läufer, Zieleinlauf (Prozent des Limits)
editor-score-bands-ok = Beide Läufer liegen in ihren Spannen.
editor-score-bands-near = Jeder Läufer liegt in seiner Spanne oder nahe am Ziel, innerhalb der Toleranz.
editor-score-bands-missed = Eine Spanne wird verfehlt.
editor-score-discarded = Das Projekt hat sich außerhalb des Editors geändert. Kandidaten und Entwurf sind verworfen.
editor-score-status-suggested = Kandidaten gefunden.
editor-score-status-drafted = Entwurf fertig. Die Bahn bleibt, wie sie ist, bis du den Entwurf übernimmst.
editor-score-status-applied = Entwurf übernommen.
editor-score-status-length = Länge geprüft.
editor-score-status-accepted = Posten zur Bahn hinzugefügt.
editor-score-no-course-mode = Der Bahnmodus bearbeitet Einzelbahnen. Für diese Bahn dient das Score-Fenster.
editor-forks-heading = Gabelungen und Schleifen
editor-forks-none = Keine Gabelungen oder Schleifen.
editor-forks-fork = Gabelung
editor-forks-loop = Schleife
editor-forks-branch = Zweig
editor-forks-body = Schleifenkörper
editor-forks-change = Ändern
editor-forks-remove = Entfernen
editor-forks-place = Stelle
editor-forks-from-start = Direkt hinter dem Start
editor-forks-after = Hinter Posten
editor-forks-codes = Posten
editor-forks-codes-hint = Codes durch Kommas getrennt. Bei einer Gabelung trennt ein Semikolon die Zweige, zum Beispiel 32,33; 34.
editor-forks-add-fork = Gabelung hinzufügen
editor-forks-add-loop = Schleife hinzufügen
editor-forks-changed = Gabelungen und Schleifen geändert.
editor-forks-dropped = Gabelungen und Schleifen geändert. Die Bahn speichert Knicke, Lücken, Nummernplätze und Markierungen ihrer Posten nicht mehr.
editor-forks-no-course-mode = Der Bahnmodus bearbeitet Einzelbahnen. Für diese Bahn dient das Fenster Gabelungen und Schleifen.
editor-tree-new-score-course = Neue Score-Bahn...
editor-status-score-created = Score-Bahn angelegt.
cli-help-score-suggest = Schlägt Postenstellen für eine Score-Bahn vor, nach Routenwahl geordnet. Schreibt nichts. Braucht auf einer großen Karte Sekunden. Mit --json ist die Antwort die des MCP-Werkzeugs score_suggest
cli-help-score-draft = Entwirft eine Score-Bahn, sodass beide Läuferprofile die Zielbänder erreichen, innerhalb der Toleranz. Schreibt nur mit --apply. Ein Entwurf, der ein Band über die Toleranz hinaus verfehlt, endet mit 1 und nennt jede Abweichung; ein Entwurf nahe am Ziel endet mit 0 und nennt die Abweichung. Mit --json ist die Antwort die des MCP-Werkzeugs score_draft
cli-help-score-length = Analysiert die Länge einer Score-Bahn und meldet jede Abweichung von den Bändern. Ändert nichts. Mit --json ist die Antwort die des MCP-Werkzeugs score_length
cli-arg-score-suggest-limit = Höchstzahl der Kandidaten, höchstens 200 [Standard: 60]
cli-arg-score-suggest-min-distance = Kleinster Abstand zwischen Kandidaten in Kartenmillimetern [Standard: aus dem Kartenmaßstab]
cli-arg-score-suggest-course = Score-Bahn, deren Start und Ziel benutzt werden; --start und --finish haben Vorrang [Standard: erster Start und erstes Ziel]
cli-arg-score-suggest-start = Id des Start-Sonderobjekts [Standard: der erste Start]
cli-arg-score-suggest-finish = Id des Ziel-Sonderobjekts [Standard: das erste Ziel]
cli-arg-score-draft-time-limit = Zeitlimit in Minuten
cli-arg-score-draft-start = Id des Start-Sonderobjekts einer neuen Bahn [Standard: der erste Start]
cli-arg-score-draft-finish = Id des Ziel-Sonderobjekts einer neuen Bahn [Standard: das erste Ziel]
cli-arg-score-draft-link = Zwei Positionen von Kandidaten, X,Y;X,Y in Kartenmillimetern, die direkt nacheinander gelaufen werden; für mehr Verbindungen wiederholen
cli-help-score-reject = Lehnt einen Kandidatenstandort ab, sodass suggest und draft ihn auslassen. Die Ablehnung steht in der Projektdatei; ein Standort innerhalb von 3 m gilt als derselbe. Mit --json ist die Antwort die des MCP-Werkzeugs reject_site
cli-help-score-unreject = Nimmt die Ablehnung eines Standorts zurück. Mit --json ist die Antwort die des MCP-Werkzeugs unreject_site
cli-arg-score-reject-at = Der abzulehnende Standort: X,Y in Kartenmillimetern, zum Beispiel eine Position aus score suggest
cli-arg-score-unreject-at = Der Standort, dessen Ablehnung zurückgenommen wird: X,Y in Kartenmillimetern
cli-score-rejected = Standort bei { $at } abgelehnt; insgesamt { $count } abgelehnt
cli-score-rejected-already = Der Standort bei { $at } war schon abgelehnt; insgesamt { $count } abgelehnt
cli-score-unrejected = Ablehnung bei { $at } zurückgenommen; { $count } bleiben abgelehnt
mcp-tool-reject-site = Lehnt einen Kandidatenstandort aus score_suggest ab, sodass score_suggest und score_draft ihn von nun an auslassen. Die Ablehnung steht in der Projektdatei. Erwartet at, die Position des Standorts in Kartenmillimetern; ein Standort innerhalb von 3 m eines abgelehnten gilt als derselbe. Ein schon abgelehnter Standort ändert nichts. Liefert at, added (false, wenn er schon abgelehnt war) und rejected_sites, die Zahl der abgelehnten Standorte. Ein Posten, der am Standort steht, bleibt, wo er ist.
mcp-tool-unreject-site = Nimmt die Ablehnung eines Standorts zurück, sodass score_suggest und score_draft ihn wieder anbieten dürfen. Erwartet at, die Position in Kartenmillimetern; jeder abgelehnte Standort innerhalb von 3 m davon entfällt. Ein Standort, der nicht abgelehnt ist, ist ein Fehler. Liefert at, removed und rejected_sites, die Zahl der abgelehnten Standorte, die bleiben.
editor-score-col-actions = Aktionen
editor-score-reject = Ablehnen
editor-score-reject-title = Diesen Standort aus allen späteren Kandidatenlisten auslassen
editor-score-status-rejected = Standort abgelehnt. Er kommt nicht wieder vor.
cli-arg-score-draft-apply = Den Entwurf als Score-Bahn schreiben; eine Bahn dieses Namens wird ersetzt, wenn sie eine Score-Bahn ist
cli-score-suggest = { $count ->
    [one] 1 Kandidat
   *[other] { $count } Kandidaten
}, beste Routenwahl zuerst
cli-score-suggest-line = { $at }  { $symbol }  Wert { $value }, Routenwahl { $choice }, Schwierigkeit { $difficulty }, { $effort } s vom Start
cli-score-draft = Entwurf der Score-Bahn { $name }: { $count } Posten, { $points } Punkte; nichts geschrieben, mit --apply wird er geschrieben
cli-score-draft-applied = Score-Bahn { $name } geschrieben: { $count } Posten, { $points } Punkte
cli-score-draft-control = { $code }  Wert { $value }  bei { $at }
cli-score-length = { $name }: { $count } Posten, Zeitlimit { $limit } Minuten
cli-score-length-good = guter Läufer: { $points } von { $all } Punkten, { $percent } Prozent (Band { $low } bis { $high } Prozent)
cli-score-length-very-good = sehr guter Läufer: { $points } Punkte, im Ziel nach { $percent } Prozent des Limits (Band { $low } bis { $high } Prozent)
cli-score-length-ok = beide Läufer liegen in den Bändern
cli-score-length-near = jeder Läufer liegt im Band oder innerhalb der Toleranz von { $tolerance } Prozentpunkten: nahe am Ziel, kein Fehlschlag
cli-score-bad-link-ends = { $value } ist keine Verbindung; schreibe zwei Positionen als X,Y;X,Y
cli-score-bad-distance = { $value } ist keine Entfernung; gib Kartenmillimeter an, null oder mehr
mcp-error-interrupted = der Vorgang wurde vor dem Ende abgebrochen
error-score-unknown-course = Die Bahn { $course } gibt es nicht
error-score-not-a-score-course = Die Bahn { $course } ist keine Score-Bahn
error-score-unknown-control = Die Bahn nennt Posten { $code }, den die Veranstaltung nicht hat
cli-arg-export-csv = Die Posten einer Score-Bahn als CSV mit Code, Wert und Position in Kartenmillimetern schreiben; braucht --course. Eine vorhandene Datei wird ersetzt
cli-arg-export-sheet = Den Auswertungsbogen einer Score-Bahn als Markdown schreiben; braucht --course. Eine vorhandene Datei wird ersetzt
cli-arg-export-course = Die Score-Bahn für --csv und --sheet
export-needs-course = --csv und --sheet brauchen --course NAME, die Score-Bahn, die geschrieben werden soll
export-csv-written = Postenliste der Bahn { $course } nach { $path } geschrieben
export-sheet-written = Auswertungsbogen der Bahn { $course } nach { $path } geschrieben
mcp-tool-export-score-csv = Die Posten einer Score-Bahn als CSV schreiben. Erwartet project, course und path, die zu schreibende Datei mit der Endung .csv; eine vorhandene Datei wird ersetzt. Die erste Zeile ist die Kopfzeile code,value,x_mm,y_mm. Positionen sind Kartenmillimeter im Kartenmaßstab, y zeigt nach unten, mit Punkt geschrieben. Die Zeilen sind nach Code geordnet. Liefert path, course und controls, die Zahl der Zeilen. Eine Bahn, die keine Score-Bahn ist, wird abgelehnt.
mcp-tool-export-score-sheet = Den Auswertungsbogen einer Score-Bahn als Markdown-Datei schreiben, die sich gut drucken lässt. Erwartet project, course und path, die zu schreibende Datei mit der Endung .md; eine vorhandene Datei wird ersetzt. Der Bogen nennt das Zeitlimit, den Abzug je angefangene Minute, die Regel, dass bei gleicher Punktzahl die schnellere Läuferin oder der schnellere Läufer gewinnt, die Pflichtverbindungen mit der Regel, dass disqualifiziert wird, wer eine Verbindung nicht direkt läuft, und jeden Posten mit seinem Wert. Liefert path und course. Eine Bahn, die keine Score-Bahn ist, wird abgelehnt.
mcp-param-export-score-csv-path = Die zu schreibende Datei, ein absoluter Pfad oder einer mit ~ am Anfang, mit der Endung .csv
mcp-param-export-score-sheet-path = Die zu schreibende Datei, ein absoluter Pfad oder einer mit ~ am Anfang, mit der Endung .md
mcp-param-export-score-csv-course = Name der Score-Bahn
mcp-param-export-score-sheet-course = Name der Score-Bahn
mcp-error-not-csv = { $path } endet nicht auf .csv; nenne eine .csv-Datei
mcp-error-not-md = { $path } endet nicht auf .md; nenne eine .md-Datei
score-sheet-title = Auswertungsbogen für { $course }
score-sheet-event = Veranstaltung: { $title }
score-sheet-time-limit = Zeitlimit: { $minutes ->
    [one] 1 Minute
   *[other] { $minutes } Minuten
}
score-sheet-penalty = Abzug: { $points ->
    [one] 1 Punkt
   *[other] { $points } Punkte
} für jede angefangene Minute über dem Limit
score-sheet-penalty-default = Abzug: { $points ->
    [one] 1 Punkt
   *[other] { $points } Punkte
} für jede angefangene Minute über dem Limit. Die Bahn legt keinen Abzug fest, das ist der Standard.
score-sheet-tie = Bei gleicher Punktzahl gewinnt, wer schneller ist.
score-sheet-total = Punkte insgesamt: { $points } auf { $count ->
    [one] 1 Posten
   *[other] { $count } Posten
}
score-sheet-links-heading = Pflichtverbindungen
score-sheet-no-links = Diese Bahn hat keine Pflichtverbindungen.
score-sheet-links-rule = Eine Verbindung sind zwei Posten, die direkt nacheinander angelaufen werden müssen, in beliebiger Reihenfolge. Wer eine Verbindung nicht direkt läuft, wird disqualifiziert.
score-sheet-col-first = Erster Posten
score-sheet-col-second = Zweiter Posten
score-sheet-controls-heading = Posten
score-sheet-col-code = Code
score-sheet-col-value = Wert
export-course-unused = --course gilt nur mit --csv oder --sheet; für --iof-xml und --ppen gibt es keine Bahnauswahl

## update (ADR 0076)

cli-warning-line = Warnung: { $text }
cli-help-update = Eine neuere freemapper-courseplan-Version aus den GitHub-Releases installieren, nach Rückfrage. Ein aus dem Quellcode gebautes Programm nennt stattdessen den Weg zum Aktualisieren
cli-help-update-exit-codes =
    Exit-Code 0: erledigt, oder diese Version ist aktuell.
    Exit-Code 1: die Aktualisierung ist fehlgeschlagen.
    Exit-Code 2: falscher Aufruf, zum Beispiel eine unbekannte Option.
    Exit-Code 10: mit --check, es gibt eine neuere Version.
cli-arg-update-check = Nur prüfen. Exit-Code 10, wenn es eine neuere Version gibt, 0, wenn diese aktuell ist
cli-arg-update-yes = Ohne Rückfrage installieren. Nötig, wenn die Eingabe kein Terminal ist
cli-arg-update-version = Diese Version (x.y.z) statt der neuesten installieren, auch eine ältere
cli-arg-update-rollback = Zur Version zurückkehren, die die letzte Aktualisierung ersetzt hat
cli-arg-update-mode = Festlegen, was die tägliche Prüfung tut, wenn sie eine neuere Version findet (Standard notify). Funktioniert in jedem Build, weil nur die Einstellung geschrieben wird
update-source-build = Dieses freemapper-courseplan wurde aus dem Quellcode gebaut. Aktualisiere es mit git pull und cargo build --release --locked.
update-current = freemapper-courseplan { $version } ist aktuell.
update-available = freemapper-courseplan { $new } ist verfügbar (du hast { $old }), erschienen am { $released }.
update-details =
    Versionshinweise: { $notes }
    Download: { $size } MB
update-decimal-separator = ,
update-ask = Jetzt installieren? [j/N]
update-not-installed = Es wurde nichts installiert.
update-needs-yes = Die Eingabe ist kein Terminal, deshalb kann freemapper-courseplan vor der Installation nicht fragen. Mit freemapper-courseplan update --yes wird ohne Rückfrage installiert
update-installing = freemapper-courseplan { $version } wird geladen und geprüft
update-done = freemapper-courseplan wurde von { $old } auf { $new } aktualisiert. Versionshinweise: { $notes }
update-mcp-restart = Ein laufender MCP-Server behält die alte Version, bis der KI-Assistent ihn neu startet.
update-rolled-back = Zurück zu freemapper-courseplan { $version }. Die verlassene Version liegt als { $path } bereit.
update-not-writable = In den Programmordner { $path } kann nicht geschrieben werden, und freemapper-courseplan fragt nicht nach Administratorrechten. Entpacke die neue Version dort von Hand oder verschiebe freemapper-courseplan in einen Ordner, in den du schreiben darfst
update-too-old = freemapper-courseplan { $new } lässt sich nicht durch die Selbstaktualisierung von { $old } installieren. Installiere { $needed } oder neuer von Hand, siehe { $notes }
update-busy = Im Programmordner läuft schon eine Aktualisierung oder ein Zurücksetzen (Sperrdatei { $path }). Warte, bis der Vorgang beendet ist, und versuche es dann erneut
update-bad-signature = Die neue Version ließ sich nicht verifizieren ({ $error }). Es wurde nichts installiert
update-check-bad-signature = Die neueste freemapper-courseplan-Version ließ sich nicht verifizieren ({ $error }). Es wurde nichts installiert
update-no-manifest = Die neueste Version kann sich nicht selbst installieren (ihr fehlt das Aktualisierungsmanifest). Lade sie von { $page } herunter
update-no-manifest-version = Die Version { $version } gibt es nicht, oder sie kann sich nicht selbst installieren (ihr fehlt das Aktualisierungsmanifest); siehe { $page }
update-no-asset = Die neue Version enthält kein Programm für dieses System ({ $platform }). Es wurde nichts installiert
update-no-previous = Es gibt keine vorherige Version, zu der zurückgekehrt werden kann ({ $path } fehlt)
update-failed = Die Aktualisierung ist fehlgeschlagen: { $error }
update-mode-set = Aktualisierungsmodus { $mode } in { $path } gespeichert.
update-mode-env = FREEMAPPER_COURSEPLAN_UPDATE={ $value } hat Vorrang vor dieser Einstellung, solange die Variable gesetzt ist.
update-mode-failed = { $path } ließ sich nicht schreiben: { $error }
update-notice = freemapper-courseplan { $new } ist verfügbar (du hast { $old }). Aktualisieren mit: freemapper-courseplan update
update-applies-next-start = Die neue Version gilt ab dem nächsten Start von freemapper-courseplan.
update-install-failed = freemapper-courseplan { $new } wurde nicht installiert: { $error }
update-no-config-dir = Dieses System hat keinen Ordner für Einstellungen. Setze FREEMAPPER_COURSEPLAN_CONFIG_DIR
update-mcp-note = Hinweis für die Person: freemapper-courseplan { $new } ist verfügbar (dies ist { $old }). Frag sie, bevor du install_update aufrufst.
update-mcp-needs-confirm = Es wurde nichts installiert. Frag zuerst die Person und rufe install_update nach ihrer Zustimmung mit confirm: true auf
update-mcp-note-manual = Hinweis für die Person: freemapper-courseplan { $new } ist verfügbar (dies ist { $old }), lässt sich aber nicht mit install_update installieren. { $needed } oder neuer muss von Hand installiert werden, siehe { $notes }
update-mcp-note-bad-signature = Hinweis für die Person: Die neueste freemapper-courseplan-Version ließ sich nicht verifizieren ({ $error }); es wurde nichts installiert. Sag es ihr und installiere sie nicht auf anderem Weg.
update-mcp-restart-now = Starte den freemapper-courseplan-MCP-Server jetzt neu, denn er läuft noch mit der alten Version.
mcp-tool-check-update = Ob es eine neuere freemapper-courseplan-Version gibt, mit Versionsnummer, Erscheinungsdatum, Versionshinweisen und Downloadgröße, oder dass diese Version aktuell ist. Installiert nichts.
mcp-tool-install-update = Installiert die neueste freemapper-courseplan-Version über dieses Programm. Ruf es erst auf, wenn die Person zugestimmt hat, und mit confirm true. Die neue Version gilt, sobald der Assistent den freemapper-courseplan-Server neu startet.
mcp-param-install-update-confirm = true, sobald die Person der Installation der neueren Version zugestimmt hat; ohne das wird nichts installiert.
update-editor-notice = freemapper-courseplan { $version } ist verfügbar (du hast { $current }).
update-editor-howto = Aktualisieren mit: freemapper-courseplan update
update-editor-notes = Versionshinweise
print-warning-scale = Die Layout-Datei hat kein Layout für den Druckmaßstab 1:{ $scales }, den deine Bahnen brauchen; diese Blätter erscheinen in einem anderen Maßstab. Mit --reset-layout --yes baust du das Layout neu auf; deine eigenen Änderungen bleiben in freemapper-print.toml.old.
cli-help-print = Die Bahnen über freemapper-print als PDF drucken
cli-arg-print-project = Die Projektdatei
cli-arg-print-course = Nur diese Bahn drucken
cli-arg-print-print-bin = Das freemapper-print, das laufen soll; ohne Angabe werden FREEMAPPER_PRINT, print_path in settings.toml, der Ordner dieses Programms und PATH durchsucht, in dieser Reihenfolge
cli-arg-print-open = Den Ordner mit den PDFs öffnen, wenn sie geschrieben sind
cli-arg-print-reset-layout = freemapper-print.toml als freemapper-print.toml.old beiseitelegen und das Layout neu aufbauen; braucht --yes
cli-arg-print-yes = --reset-layout bestätigen
print-not-found = freemapper-print wurde nicht gefunden. Installiere Version { $needed } oder neuer von https://github.com/HenryJobst/freemapper-print/releases/latest und lege es neben freemapper-courseplan oder in den PATH, oder nenne es mit --print-bin oder FREEMAPPER_PRINT.
print-missing = { $path } gibt es nicht; prüfe --print-bin oder FREEMAPPER_PRINT
print-relative-path = { $path } ist ein relativer Pfad; nenne freemapper-print mit seinem absoluten Pfad
print-not-executable = { $path } lässt sich nicht starten; prüfe, ob es freemapper-print ist und ausgeführt werden darf
print-version-unreadable = { $path } hat auf --version nicht wie freemapper-print geantwortet; ist es das richtige Programm?
print-too-old = freemapper-print { $found } ist zu alt, courseplan braucht { $needed } oder neuer; aktualisiere es von https://github.com/HenryJobst/freemapper-print/releases/latest
init-print-nothing-yet = Das Projekt ist geschrieben; es gibt noch nichts zu drucken, lege eine Bahn an und rufe dann print auf
print-warning-off-map = Diese Punkte liegen außerhalb der Karte, vermutlich weil sich die Karte geändert hat: { $codes }; verschiebe sie oder korrigiere die Karte und drucke dann erneut
print-warning-needs-first-number = Dieses freemapper-print ({ $found }) nummeriert die Karte ab 1 und ignoriert die gesetzte erste Postennummer; ab { $needed } wird sie benutzt. Die Beschreibung zählt in jeder Version ab 1.
print-warning-needs-score = Dieses freemapper-print ({ $found }) zeigt die Punkte einer Score-Bahn nicht auf dem Blatt; ab { $needed } tut es das.
print-warning-needs-flag-part = Dieses freemapper-print ({ $found }) zeichnet eine nur teilweise markierte Strecke ganz oder gar nicht als markiert; ab { $needed } wird der Teil gezeichnet.
print-warning-needs-shapes = Dieses freemapper-print ({ $found }) zeichnet Rechtecke und Ellipsen nicht auf das Blatt. freemapper-print hat noch nicht gesagt, ab welcher Version es das tut.
print-nothing-to-print = das Ereignis hat keine Einzel- oder Score-Bahn zum Drucken; Team- und Staffelbahnen werden nicht gedruckt
print-unknown-course = das Ereignis hat keine Bahn { $course }
print-reset-needs-yes = --reset-layout legt deine Layout-Datei beiseite; bestätige mit --yes
print-init-failed = freemapper-print init endete mit Exit-Code { $exit }
print-failed = freemapper-print endete mit Exit-Code { $exit }; sein Text steht oben
print-done = { $count ->
    [one] 1 PDF nach { $dir } geschrieben
   *[other] { $count } PDFs nach { $dir } geschrieben
}
print-pdf-line = { $path }
print-skipped = ausgelassen { $course }: { $kind }-Bahnen werden nicht gedruckt
mcp-tool-print-courses = Die Bahnen des Ereignisses über das installierte freemapper-print (Version 0.15.0 oder neuer, bleibt optional) als PDF drucken. Nimmt project und optional course, um nur diese Bahn zu drucken, open (true öffnet den Ordner mit den PDFs, wenn welche geschrieben wurden) und reset_layout mit yes (beide true legen freemapper-print.toml als freemapper-print.toml.old beiseite und bauen das Layout neu auf; nur setzen, wenn die Person es verlangt hat). courseplan schreibt <name>.print/event.ppen neben die Projektdatei, ruft freemapper-print init einmal und freemapper-print export jedes Mal auf und ersetzt in <name>.print/out/ nur die PDFs gleichen Namens; das Layout steht in <name>.print/freemapper-print.toml, die freemapper-print und der Person gehört und nie überschrieben wird. Liefert pdfs, die Dateien dieses Laufs, exit, notes, den Text von freemapper-print, skipped, die ausgelassenen Team- und Staffelbahnen mit course und kind, und warnings. Endet freemapper-print mit Exit 1 oder 2, gibt es ein Fehlerergebnis, das die zuvor geschriebenen PDFs und seinen Text nennt. Dauert Sekunden bis Minuten.
mcp-param-print-courses-course = Die eine Bahn, die gedruckt werden soll; ohne Angabe werden alle Einzelbahnen gedruckt
print-editor-no-address = freemapper-print edit hat innerhalb von 10 Sekunden keine Adresse gemeldet, deshalb wurde der Layout-Editor nicht geöffnet
editor-print-busy = Ein Druck läuft noch; warte, bis er fertig ist
editor-tool-print = Drucken
editor-tool-print-hint = Druckt die gewählte Bahn oder alle Bahnen über freemapper-print als PDF. Die Vorschau hier ist die eigene Zeichnung von courseplan und kennt das Druck-Layout nicht.
editor-tool-layout = Layout bearbeiten
editor-tool-layout-hint = Öffnet den Layout-Editor von freemapper-print für dieses Ereignis in einem neuen Tab.
editor-tool-reports = Berichte
editor-tool-reports-hint = Zeigt die Berichte über die Bahnen
editor-reports-title = Berichte über die Bahnen
editor-reports-tab-courses = Bahnübersicht
editor-reports-tab-cross-reference = Posten-Kreuzliste
editor-reports-tab-leg-lengths = Streckenlängen
editor-reports-tab-load = Belastung
editor-reports-close = Schließen
editor-reports-failed = Der Bericht konnte nicht geladen werden
editor-reports-kind-individual = Einzelbahn
editor-reports-kind-score = Score-Bahn
editor-reports-col-name = Name
editor-reports-col-kind = Art
editor-reports-col-controls = Posten
editor-reports-col-length = Länge (m)
editor-reports-col-climb = Steigung (m)
editor-reports-col-load = Teilnehmer
editor-reports-col-classes = Kategorien
editor-reports-col-code = Kennung
editor-reports-col-course = Bahn
editor-reports-col-from = Von
editor-reports-col-to = Nach
editor-reports-col-courses = Bahnen
editor-reports-col-without-load = Ohne Teilnehmerzahl
editor-reports-shortest = Kürzeste Strecke
editor-reports-longest = Längste Strecke
editor-reports-mean = Mittlere Strecke
editor-reports-controls = Posten
editor-reports-legs = Strecken
editor-print-title = Drucken
editor-print-running = freemapper-print läuft ...
editor-print-done = Geschriebene PDFs:
editor-print-failed = freemapper-print meldet ein Problem
editor-print-unavailable = freemapper-print wurde nicht gefunden oder ist zu alt; installiere Version 0.15.0 oder neuer
editor-print-preview-note = Die Vorschau auf dem Bildschirm ist die eigene Zeichnung von courseplan. Die PDFs folgen dem Layout in freemapper-print.toml.
editor-print-close = Schließen
editor-print-layout-starting = Der Layout-Editor von freemapper-print startet ...
editor-print-layout-open = Der Layout-Editor läuft. Falls sich kein Tab geöffnet hat, nutze diese Adresse:
editor-key-print = Die Bahnen als PDF drucken
mcp-param-print-courses-open = true öffnet den Ordner mit den PDFs, wenn welche geschrieben wurden
mcp-param-print-courses-reset-layout = true legt freemapper-print.toml als freemapper-print.toml.old beiseite und baut das Layout neu auf; braucht yes und nur auf Wunsch der Person
mcp-param-print-courses-yes = true bestätigt reset_layout
mcp-param-check-all = true listet auch die akzeptierten Befunde, die nicht zugeordneten Ausnahmen und die übersprungenen Prüfregeln mit dem Grund; ohne bleiben davon nur die Anzahlen in summary
editor-start-page-title = freemapper-courseplan
editor-start-title = freemapper-courseplan
editor-start-intro = Wähle ein Projekt oder eine Karte. Eine Karte bekommt ihre Projektdatei daneben, und der Bahnen-Editor öffnet sich.
editor-start-recent = Zuletzt geöffnet
editor-start-recent-none = Es wurde noch kein Projekt geöffnet.
editor-start-browse = Ordner
editor-start-up = Nach oben
editor-start-empty = Dieser Ordner hat keinen Unterordner, keine Karte und kein Projekt.
editor-start-cut = Der Ordner hat mehr Einträge, als die Liste zeigt.
editor-start-kind-map = Karte: Veranstaltung beginnen
editor-start-kind-project = Projekt
editor-start-opening = Der Editor wird geöffnet ...
editor-start-closed = Das Programm ist beendet. Du kannst diesen Tab schließen.
editor-start-quit = Beenden
editor-start-error-generic = Das hat nicht geklappt.
error-start-path = { $path } ist kein absoluter Pfad
error-start-missing = { $path } gibt es nicht oder es ist keine Datei
error-start-kind = { $path } ist weder eine Karte (.omap, .xmap) noch ein Projekt (.courseplan.toml)
error-start-folder = Der Ordner { $path } lässt sich nicht lesen: { $reason }
cli-help-start = Die Startseite im Browser öffnen: zuletzt benutzte Projekte und ein Ordner-Browser für Karten und Projekte. Das Programm ohne Befehl auf einer Konsole zu starten tut dasselbe
cli-start-stop-hint = Die Startseite läuft. Beende sie mit Strg+C oder mit „Beenden“ auf der Seite.

## Beschreibungen von Start und Ziel (ADR 0107)

cli-edit-special-described = Beschreibung des Sonderobjekts { $id }: { $columns }
cli-help-special-describe = Die Beschreibung eines Starts oder Ziels setzen
cli-arg-special-describe-id = ID des Starts oder Ziels
cli-arg-special-describe-c = Symbol für Spalte C (IOF-Symbol-ID); ein Ziel nimmt nur diese Spalte
cli-arg-special-describe-d = Symbol für Spalte D (IOF-Symbol-ID)
cli-arg-special-describe-e = Symbol für Spalte E (IOF-Symbol-ID)
cli-arg-special-describe-f = Symbol für Spalte F (IOF-Symbol-ID)
cli-arg-special-describe-g = Symbol für Spalte G (IOF-Symbol-ID)
cli-arg-special-describe-h = Symbol für Spalte H (IOF-Symbol-ID)
cli-arg-special-describe-f-text = Text für Spalte F, nach dem Symbol dieser Spalte (höchstens 200 Zeichen, keine Zeilenumbrüche; nur für einen Start)
cli-arg-special-describe-clear-f-text = Den Text der Spalte F entfernen
cli-arg-special-describe-clear = Zuerst alle Spalten leeren; Spalten im selben Aufruf werden danach gesetzt
mcp-tool-describe-special = Die Beschreibung eines Starts oder Ziels setzen, als IOF-Symbol-IDs für die Spalten C bis H. Ein Start nimmt alle sechs Spalten und den freien Text f_text der Spalte F (höchstens 200 Zeichen, keine Zeilenumbrüche; ein leerer Text löscht ihn). Ein Ziel nimmt ein Symbol in Spalte C, eines von denen, die Purple Pen für ein Ziel anbietet, und keinen Text. Spalten, die du weglässt, behalten ihr Symbol. clear leert zuerst die Beschreibung. Andere Sonderobjekte haben keine Beschreibung.
mcp-param-describe-special-id = ID des Starts oder Ziels
mcp-param-describe-special-f-text = Der Text der Spalte F, zum Beispiel 5x5|3; nur für einen Start [Standard: Text behalten; ein leerer Text löscht ihn]
mcp-param-describe-special-clear = Zuerst alle Spalten leeren; Spalten im selben Aufruf werden danach gesetzt [Standard: false]
editor-op-describe-special = Start oder Ziel beschreiben

## Kreislücken und Streckenlücken

cli-help-course-gap = Die Kreislücken eines Postens oder des Ziels oder die Lücken einer Strecke setzen. Die Bereiche ersetzen die alten; --clear entfernt sie
cli-arg-course-gap-control = Die Kreislücken des Postens an dieser Position setzen, ab 1 gezählt wie auf der Karte; Querungsstellen zählen als Positionen, haben aber keine Kreislücken
cli-arg-course-gap-at-finish = Die Kreislücken des Ziels setzen
cli-arg-course-gap-leg-after = Die Lücken der Strecke nach dieser Position setzen, ab 1 gezählt wie auf der Karte
cli-arg-course-gap-leg-from-start = Die Lücken der Strecke vom Start zum ersten Posten setzen
cli-arg-course-gap-range = Eine Lücke als A,B. Beim Kreis in Grad im Uhrzeigersinn ab Osten, wie der Editor sie zeigt; bei einer Strecke in Kartenmillimetern ab der Mitte des ersten Postens. Die Option für weitere Lücken wiederholen
cli-arg-course-gap-clear = Alle Lücken des gewählten Kreises oder der gewählten Strecke entfernen
cli-arg-course-gap-no-same-scale = Nur die genannte Bahn ändern. Standardmäßig bekommen die anderen Bahnen im selben Druckmaßstab, die den Posten besuchen oder im Ziel enden, dieselben Kreislücken, weil Purple Pen sie teilt; der Export lehnt Bahnen ab, die sich widersprechen
cli-edit-course-gap-circle = { $site ->
    [finish] Kreislücken am Ziel der Bahn { $name } gesetzt, Bereiche: { $count }
   *[control] Kreislücken an Position { $index } der Bahn { $name } gesetzt, Bereiche: { $count }
}
cli-edit-course-gap-leg = { $site ->
    [start] Lücken der Strecke ab dem Start der Bahn { $name } gesetzt, Bereiche: { $count }
   *[after] Lücken der Strecke nach Position { $index } der Bahn { $name } gesetzt, Bereiche: { $count }
}
cli-edit-bad-range = { $value } ist kein Bereich. Schreibe A,B mit Punkt als Dezimaltrenner, zum Beispiel 100,140

mcp-error-gap-target = Gib entweder control oder finish an, nicht beides und nicht keins
mcp-tool-set-circle-gaps = Die Kreislücken eines Postenbesuchs oder des Ziels einer Einzelbahn setzen: der Posten an einer Position (control, ab 1 gezählt wie auf der Karte, Querungsstellen eingeschlossen, eine Querungsstelle nimmt aber keine) oder das Ziel (finish: true). Die Lücken sind Winkelbereiche in Grad, auf der Karte im Uhrzeigersinn ab Osten, wie der Editor sie zeigt. Die Liste ersetzt die alte; eine leere Liste entfernt alle. Solange same_scale nicht false ist, bekommen die anderen Bahnen im selben Druckmaßstab, die den Posten besuchen oder im Ziel enden, dieselben Bereiche, weil Purple Pen Kreislücken je Posten und Maßstab teilt. Jeder Besuch des Postens in der genannten Bahn bekommt sie ebenfalls. Die Antwort nennt diese Bahnen.
mcp-tool-set-leg-gaps = Die Lücken einer Strecke einer Einzelbahn setzen: die Strecke ab dem Start (from_start) oder die nach einer Position (after, ab 1 gezählt wie auf der Karte, Querungsstellen eingeschlossen). Jede Lücke ist ein Bereich in Kartenmillimetern entlang der Strecke, von der Mitte ihres ersten Postens gemessen. Die Liste ersetzt die alte; eine leere Liste entfernt alle.
mcp-param-set-circle-gaps-control = Position des Postens in der Bahn, ab 1 gezählt wie auf der Karte; Querungsstellen zählen als Positionen, nehmen aber keine Lücken. Weglassen, wenn finish true ist
mcp-param-set-circle-gaps-finish = Die Lücken des Zielkreises statt eines Postens setzen [Standard: false]
mcp-param-set-circle-gaps-gaps = Die Lücken, jede ein Objekt mit start und end in Grad. Überlappende Bereiche werden verbunden. Eine leere Liste entfernt alle Lücken
mcp-param-set-circle-gaps-start = Anfang der Lücke in Grad, auf der Karte im Uhrzeigersinn ab Osten
mcp-param-set-circle-gaps-end = Ende der Lücke in Grad, nach start und höchstens 360 Grad dahinter; eine Lücke über Osten endet über 360
mcp-param-same-scale = Dieselben Bereiche allen anderen Bahnen im selben Druckmaßstab geben, die den Posten besuchen oder im Ziel enden; false ändert nur die genannte Bahn, und der Export lehnt dann Bahnen ab, die sich widersprechen [Standard: true]
mcp-param-set-leg-gaps-gaps = Die Lücken, jede ein Objekt mit from und to in Kartenmillimetern entlang der Strecke. Überlappende Bereiche werden verbunden. Eine leere Liste entfernt alle Lücken
mcp-param-set-leg-gaps-from = Anfang der Lücke in Kartenmillimetern ab der Mitte des ersten Postens der Strecke
mcp-param-set-leg-gaps-to = Ende der Lücke in Kartenmillimetern ab der Mitte des ersten Postens, nach from und nicht hinter dem Ende der Strecke
editor-op-set-circle-gaps = Kreislücken ändern
editor-op-set-leg-gaps = Streckenlücken ändern

cli-edit-special-moved = Sonderobjekt { $id } um { $dx },{ $dy } verschoben
cli-edit-special-rotated = Sonderobjekt { $id } um { $degrees } Grad gedreht
cli-edit-special-stretched = Sonderobjekt { $id } um { $fx } x { $fy } gestreckt
cli-help-special-move = Ein Sonderobjekt um eine Strecke in Kartenmillimetern verschieben
cli-help-special-rotate = Ein Sonderobjekt im Uhrzeigersinn um seine Mitte oder einen Drehpunkt drehen
cli-help-special-stretch = Ein Sonderobjekt um seine Mitte oder einen Fixpunkt strecken
cli-arg-special-move-id = ID des Sonderobjekts, auch Start und Ziel
cli-arg-special-move-by = Strecke als DX,DY in Kartenmillimetern, y zeigt nach unten
cli-arg-special-move-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-special-rotate-id = ID des Sonderobjekts, auch Start und Ziel
cli-arg-special-rotate-degrees = Winkel in Grad, im Uhrzeigersinn auf dem Papier, von -360 bis 360
cli-arg-special-rotate-pivot = Drehpunkt als X,Y in Kartenmillimetern; bei einem Objekt aus einem Punkt nötig [Standard: Mitte des umschließenden Rechtecks]
cli-arg-special-rotate-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-special-stretch-id = ID des Sonderobjekts, auch Start und Ziel
cli-arg-special-stretch-factor = Ein Faktor für beide Achsen, 0,01 bis 100; schließt die Faktoren je Achse aus
cli-arg-special-stretch-factor-x = Faktor in x-Richtung, 0,01 bis 100 [Standard: 1]
cli-arg-special-stretch-factor-y = Faktor in y-Richtung, 0,01 bis 100 [Standard: 1]
cli-arg-special-stretch-pivot = Fixpunkt als X,Y in Kartenmillimetern; bei einem Objekt aus einem Punkt nötig [Standard: Mitte des umschließenden Rechtecks]
cli-arg-special-stretch-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
mcp-error-stretch-factors = Gib entweder factor an oder factor_x und factor_y oder eins von beiden
mcp-tool-move-special = Ein Sonderobjekt, auch Start und Ziel, um dx und dy Kartenmillimeter verschieben (y zeigt nach unten). Jeder Punkt wandert; das Ergebnis muss auf der Karte bleiben. Antwortet mit den jetzt gespeicherten Punkten.
mcp-tool-rotate-special = Ein Sonderobjekt, auch Start und Ziel, um degrees (-360 bis 360, im Uhrzeigersinn auf dem Papier) um pivot drehen, ohne pivot um die Mitte des umschließenden Rechtecks. Ein Objekt aus einem Punkt braucht einen pivot. Ein Text bewegt nur seine Ecke; die Schrift bleibt waagerecht.
mcp-tool-stretch-special = Ein Sonderobjekt, auch Start und Ziel, um pivot strecken, ohne pivot um die Mitte des umschließenden Rechtecks. Gib factor für beide Achsen an oder factor_x und factor_y (eine fehlende gilt als 1); jeder Wert liegt zwischen 0,01 und 100, nicht beide sind 1. Ein Objekt aus einem Punkt braucht einen pivot. Ein Text behält seinen Wortlaut und bekommt die Größe mal die Wurzel aus factor_x mal factor_y.
mcp-param-move-special-id = ID des Sonderobjekts
mcp-param-move-special-dx = Strecke in x-Richtung in Kartenmillimetern
mcp-param-move-special-dy = Strecke in y-Richtung in Kartenmillimetern, nach unten positiv
mcp-param-rotate-special-id = ID des Sonderobjekts
mcp-param-rotate-special-degrees = Winkel in Grad, im Uhrzeigersinn auf dem Papier, von -360 bis 360
mcp-param-rotate-special-pivot = Drehpunkt in Kartenmillimetern, auf der Karte [Standard: Mitte des umschließenden Rechtecks; bei einem Objekt aus einem Punkt nötig]
mcp-param-stretch-special-id = ID des Sonderobjekts
mcp-param-stretch-special-factor = Ein Faktor für beide Achsen, 0,01 bis 100; dann factor_x und factor_y weglassen
mcp-param-stretch-special-factor-x = Faktor in x-Richtung, 0,01 bis 100 [Standard: 1]
mcp-param-stretch-special-factor-y = Faktor in y-Richtung, 0,01 bis 100 [Standard: 1]
mcp-param-stretch-special-pivot = Fixpunkt in Kartenmillimetern, auf der Karte [Standard: Mitte des umschließenden Rechtecks; bei einem Objekt aus einem Punkt nötig]
cli-arg-control-remove-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-control-describe-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-control-number-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-special-add-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-special-text-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-special-text-style-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-special-line-style-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-special-remove-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-special-describe-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-special-courses-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-class-add-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-class-set-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-class-remove-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-help-exit-codes-edit =
    Exit-Code 0: die Änderung wurde gemacht.
    Exit-Code 1: die Änderung wurde abgelehnt, etwa weil ein Name unbekannt oder die Projektdatei nicht lesbar ist. Die Projektdatei bleibt, wie sie war.
    Exit-Code 2: falscher Aufruf, etwa eine fehlende Option oder ein Wert, der kein Punkt ist.
cli-help-exit-codes-read =
    Exit-Code 0: die Antwort wurde ausgegeben.
    Exit-Code 1: der Befehl wurde abgelehnt, etwa weil Projektdatei oder Karte nicht lesbar sind.
    Exit-Code 2: falscher Aufruf, etwa eine unbekannte Option.
cli-help-init-exit-codes =
    Exit-Code 0: die Projektdatei wurde geschrieben.
    Exit-Code 1: abgelehnt, etwa weil die Karte nicht lesbar ist, ihr Zeichenvorrat nicht unterstützt wird oder die Projektdatei schon existiert.
    Exit-Code 2: falscher Aufruf, etwa eine unbekannte Option.
cli-help-import-exit-codes =
    Exit-Code 0: Posten und Bahnen wurden übernommen.
    Exit-Code 1: abgelehnt, etwa weil die Purple-Pen-Datei nicht lesbar ist oder zu einer anderen Karte gehört. Dann wird nichts geschrieben.
    Exit-Code 2: falscher Aufruf, etwa eine unbekannte Option.
cli-help-export-exit-codes =
    Exit-Code 0: die Datei wurde geschrieben. Bahnen, die das Format nicht tragen kann, werden übersprungen und genannt.
    Exit-Code 1: abgelehnt, etwa weil die Projektdatei nicht lesbar ist oder das Ziel nicht geschrieben werden kann.
    Exit-Code 2: falscher Aufruf, etwa kein Ziel angegeben oder --course fehlt bei --csv.
cli-help-print-exit-codes =
    Exit-Code 0: freemapper-print lief und endete mit 0.
    Exit-Code 1: freemapper-print wurde nicht gefunden oder endete mit einem Fehler. Die zuvor geschriebenen PDFs werden genannt.
    Exit-Code 2: falscher Aufruf, etwa --reset-layout ohne --yes.
cli-help-score-draft-exit-codes =
    Exit-Code 0: der Entwurf liegt in den Bändern oder innerhalb der Toleranz nahe daran. Die Abweichung wird genannt.
    Exit-Code 1: der Entwurf verfehlt ein Band über die Toleranz hinaus, oder er wurde abgelehnt, etwa weil der Start nicht erreichbar ist. Jedes Verfehlen wird genannt.
    Exit-Code 2: falscher Aufruf, etwa eine unbekannte Option.
cli-help-event-transform = Alle Positionen des Ereignisses auf einmal verschieben, skalieren und drehen: Posten, Start, Ziel, Sonderobjekte, Knickpunkte, Druckbereiche und abgelehnte Standorte. Reihenfolge: um den Drehpunkt skalieren, um den Drehpunkt drehen, dann verschieben. Ein Ergebnis außerhalb der Karte wird abgelehnt, dann wird nichts geschrieben
cli-arg-event-transform-move-by = Strecke als DX,DY in Kartenmillimetern, y zeigt nach unten
cli-arg-event-transform-scale = Skalierfaktor für beide Achsen, 0,01 bis 100
cli-arg-event-transform-rotate = Winkel in Grad, auf dem Papier im Uhrzeigersinn, von -360 bis 360
cli-arg-event-transform-pivot = Drehpunkt für Skalieren und Drehen als X,Y in Kartenmillimetern [Standard: Mitte aller Posten und Sonderobjekte]
cli-arg-event-transform-dry-run = Die neue Ausdehnung melden und nichts ändern
cli-arg-event-transform-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-event-transform-done = { $controls } Posten und { $specials } Sonderobjekte angepasst; sie reichen jetzt von { $min } bis { $max }
cli-event-transform-dry-run = Probelauf, nichts geschrieben: { $controls } Posten und { $specials } Sonderobjekte würden von { $min } bis { $max } reichen
mcp-tool-transform-event = Alle Positionen des Ereignisses auf einmal verschieben, skalieren und drehen: Posten, Start, Ziel, Sonderobjekte, Knickpunkte, Druckbereiche und abgelehnte Standorte. Jeder Punkt wird um den Drehpunkt skaliert, um den Drehpunkt gedreht und dann um dx und dy verschoben. Kreislücken und die Richtung der Nummernlage drehen mit, Streckenlücken und Textgrößen folgen dem Maßstab. Der Aufruf wird abgelehnt, wenn ein Ergebnis außerhalb der Karte liegt oder das Ereignis ein Bild oder einen Beschreibungsrahmen hat und eine Drehung verlangt ist; dann wird nichts geschrieben. Mit dry_run wird nur berichtet. Antwortet mit dry_run, controls, specials und extent, dem Rechteck um alle Posten und Sonderobjekte danach.
mcp-param-transform-event-dx = Strecke längs x in Kartenmillimetern [Standard: 0]
mcp-param-transform-event-dy = Strecke längs y in Kartenmillimetern, zeigt nach unten [Standard: 0]
mcp-param-transform-event-scale = Skalierfaktor für beide Achsen, 0,01 bis 100 [Standard: 1]
mcp-param-transform-event-rotate-deg = Winkel in Grad, auf dem Papier im Uhrzeigersinn, von -360 bis 360 [Standard: 0]
mcp-param-transform-event-pivot = Drehpunkt für Skalieren und Drehen in Kartenmillimetern [Standard: Mitte aller Posten und Sonderobjekte]
mcp-param-transform-event-dry-run = Die neue Ausdehnung melden und nichts schreiben [Standard: false]
editor-menu-transform = Veranstaltung verschieben…
editor-op-transform-event = Veranstaltung verschieben, skalieren und drehen
editor-status-transformed = Veranstaltung verschoben.
editor-transform-title = Veranstaltung verschieben
editor-transform-intro = Verschiebt, skaliert und dreht alle Posten, Sonderobjekte, Knickpunkte und Druckbereiche auf einmal. Die Reihenfolge ist skalieren, drehen, verschieben. Ein leeres Feld lässt den Wert, wie er ist.
editor-transform-dx = Verschieben x (mm)
editor-transform-dy = y (mm)
editor-transform-scale = Skalierfaktor
editor-transform-rotate = Drehen (Grad, im Uhrzeigersinn)
editor-transform-pivot = Drehpunkt x, y (mm; leer: Mitte aller Posten und Sonderobjekte)
editor-transform-apply = Veranstaltung verschieben
editor-transform-nothing = Gib eine Verschiebung, einen Maßstab ungleich 1 oder eine Drehung an.
editor-transform-bad-number = Ein Feld enthält keine Zahl, oder nur eines der beiden Drehpunktfelder ist ausgefüllt.
editor-transform-refused = Die Veranstaltung lässt sich so nicht verschieben; die Meldung oben nennt den Grund.
editor-transform-preview = %CONTROLS% Posten und %SPECIALS% Sonderobjekte würden von %MIN% bis %MAX% reichen.
cli-help-event-set-map = Die Veranstaltung auf eine andere Kartendatei gleichen Maßstabs zeigen lassen, etwa nachdem die Karte in Mapper neu gezeichnet wurde. Sonst ändert sich nichts. Abgelehnt, wenn der Maßstab abweicht oder ein Posten oder Sonderobjekt außerhalb der neuen Karte liegt
cli-arg-event-set-map-map = Die neue Karte, eine .omap- oder .xmap-Datei
cli-arg-event-set-map-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-event-set-map-done = die Veranstaltung nutzt jetzt die Karte { $map }
mcp-tool-set-event-map = Die Veranstaltung auf eine andere Kartendatei (.omap oder .xmap, ein absoluter Pfad oder einer mit ~) gleichen Maßstabs zeigen lassen, etwa nachdem die Karte neu gezeichnet wurde. Sonst ändert sich nichts, und die Verknüpfung mit einer Purple-Pen-Datei behält ihren Pfad. Abgelehnt, ohne etwas zu schreiben, wenn der Maßstab der neuen Karte abweicht, ein Posten oder ein Punkt eines Sonderobjekts außerhalb liegt (der Fehler nennt den ersten) oder es eine Waldkarte außerhalb von ISOM 2017-2 ist. Antwortet mit map, dem Pfad relativ zur Projektdatei, wie er gespeichert ist. Frag die Person vor dem Aufruf.
mcp-param-set-event-map-map = Die neue Kartendatei, ein absoluter Pfad oder einer mit ~
cli-help-course-fork = Gabelungen zu einer Bahn hinzufügen oder ihre Zweige ändern
cli-help-course-loop = Schleifen zu einer Bahn hinzufügen
cli-help-course-fork-add = Eine Gabelung hinter einem Posten anlegen. Die Zweige treffen sich am nächsten Posten wieder. Aus einer einfachen Bahn wird eine Gabelbahn
cli-help-course-fork-set = Die Posten eines Zweigs einer Gabelung oder Schleife ersetzen
cli-help-course-fork-remove = Eine Gabelung oder Schleife entfernen. Eine Gabelung behält ihren ersten Zweig auf der Bahn, eine Schleife ihren Ausgang; ist die letzte weg, ist die Bahn wieder eine einfache Bahn
cli-help-course-loop-add = Eine Schleife vor dem Posten hinter einer Position anlegen. Die Läufer laufen ihren Körper beliebig oft und gehen dann zu diesem Posten weiter
cli-arg-course-fork-add-from-start = Die Gabelung liegt direkt hinter dem Start
cli-arg-course-fork-add-after = Die Gabelung liegt hinter diesem Posten, gezählt ab 1 wie auf der Karte; Querungsstellen zählen als Positionen
cli-arg-course-fork-add-branch = Die Posten eines Zweigs, durch Kommas getrennt; die Option steht einmal je Zweig, mindestens zweimal
cli-arg-course-fork-add-json = Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-course-fork-set-split = Nummer der Gabelung oder Schleife, ab 1 in der Reihenfolge von `list courses`
cli-arg-course-fork-set-branch = Nummer des Zweigs, ab 1; auch die Körper einer Schleife zählen ab 1
cli-arg-course-fork-set-controls = Die neuen Posten des Zweigs, durch Kommas getrennt
cli-arg-course-fork-set-json = Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-course-fork-remove-split = Nummer der Gabelung oder Schleife, ab 1 in der Reihenfolge von `list courses`
cli-arg-course-fork-remove-json = Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-course-loop-add-from-start = Die Schleife liegt direkt hinter dem Start
cli-arg-course-loop-add-after = Die Schleife liegt hinter diesem Posten, gezählt ab 1 wie auf der Karte; Querungsstellen zählen als Positionen
cli-arg-course-loop-add-body = Die Posten des Schleifenkörpers, durch Kommas getrennt
cli-arg-course-loop-add-json = Antwort des MCP-Werkzeugs als JSON ausgeben
cli-edit-course-fork = Bahn { $name }: { $kind ->
    [individual] keine Gabelungen oder Schleifen mehr, wieder eine einfache Bahn
   *[forked] { $variations } Varianten, { $splits } Gabelungen und Schleifen
}
cli-edit-fork-stop-data-dropped = Bahn { $name }: Knicke, Lücken, Nummernplätze und Markierungen ihrer Posten blieben nicht erhalten, weil eine Gabelbahn sie nicht speichert
mcp-tool-add-fork = Legt eine Gabelung in einer Bahn an. Sie liegt direkt hinter dem Start (from_start) oder hinter einem Posten (after, ab 1 wie auf der Karte gezählt, Querungsstellen eingeschlossen); die Zweige treffen sich am folgenden Posten wieder. branches ist eine Liste von Listen von Codes, mindestens zwei Zweige mit je mindestens einem Posten; ein Posten darf in mehreren Zweigen stehen. Aus einer einfachen Bahn wird eine Gabelbahn, und Knicke, Lücken, Nummernplätze und Markierungen ihrer Posten bleiben nicht erhalten (stop_data_dropped meldet das). Ein Graph, den die Regeln von Purple Pen oder die geprüften Formen nicht zulassen, wird abgelehnt, und nichts ändert sich. Liefert kind (forked), variations (wie viele verschiedene Bahnen die Gabelungen ergeben), splits (Gabelungen und Schleifen) und stop_data_dropped. list_courses zeigt die Gabelungen mit ihren Nummern.
mcp-tool-add-loop = Legt eine Schleife in einer Bahn an. Sie liegt direkt hinter dem Start (from_start) oder hinter einem Posten (after, ab 1 wie auf der Karte gezählt, Querungsstellen eingeschlossen); die Läufer laufen ihren Körper beliebig oft und gehen dann zum folgenden Posten weiter. body ist eine Liste von Codes, mindestens einer. Eine Schleife vor dem Ziel, eine Schleife in einer Schleife und einige andere Formen werden abgelehnt, weil kein Purple-Pen-Beispiel ihre Buchstaben zeigt. Liefert wie add_fork.
mcp-tool-set-branch = Ersetzt die Posten eines Zweigs einer Gabelung oder eines Körpers einer Schleife. split ist die Nummer der Gabelung oder Schleife, branch die Nummer des Zweigs oder Körpers, beide ab 1 gezählt, wie list_courses (forks) sie zeigt. Auch der erste Zweig einer Gabelung lässt sich ersetzen. Ein Zweig mit einer eigenen Gabelung oder Schleife wird abgelehnt; ändere oder entferne zuerst diese. Liefert wie add_fork.
mcp-tool-remove-split = Entfernt eine Gabelung oder Schleife. Eine Gabelung behält ihren ersten Zweig auf der Bahn und verliert die anderen, eine Schleife behält ihren Ausgang und verliert den Körper. Ist die letzte weg, ist die Bahn wieder eine einfache Bahn (kind individual, variations null). split zählt ab 1, wie list_courses es zeigt. Liefert wie add_fork.
mcp-param-add-fork-from-start = Die Gabelung liegt direkt hinter dem Start [default: false]
mcp-param-add-fork-after = Die Gabelung liegt hinter diesem Posten, gezählt ab 1 wie auf der Karte; Querungsstellen zählen als Positionen
mcp-param-add-fork-branches = Die Zweige: eine Liste von Listen von Codes, als Text oder ganze Zahl, mindestens zwei Listen mit je mindestens einem Code
mcp-param-add-loop-from-start = Die Schleife liegt direkt hinter dem Start [default: false]
mcp-param-add-loop-after = Die Schleife liegt hinter diesem Posten, gezählt ab 1 wie auf der Karte; Querungsstellen zählen als Positionen
mcp-param-add-loop-body = Codes des Schleifenkörpers in Laufreihenfolge, als Text oder ganze Zahl, mindestens einer
mcp-param-set-branch-split = Nummer der Gabelung oder Schleife, ab 1 wie list_courses sie zeigt
mcp-param-set-branch-branch = Nummer des Zweigs einer Gabelung oder des Körpers einer Schleife, ab 1
mcp-param-set-branch-controls = Die neuen Codes des Zweigs in Laufreihenfolge, als Text oder ganze Zahl, mindestens einer
mcp-param-remove-split-split = Nummer der Gabelung oder Schleife, ab 1 wie list_courses sie zeigt
cli-help-course-exchange = Einen Kartenwechsel einer Einzelbahn hinzufügen, markieren oder entfernen
cli-help-course-issue = Die Kartenausgabe einer Bahn hinzufügen oder entfernen, vor dem Start oder direkt danach
cli-arg-course-exchange-from-start = Der Kartenwechsel kommt auf die Strecke vom Start zum ersten Posten
cli-arg-course-exchange-after = Der Kartenwechsel kommt auf die Strecke nach dieser Position, oder dieser Punkt wird markiert, entmarkiert oder entfernt; gezählt ab 1 wie auf der Karte, Querungsstellen zählen als Positionen
cli-arg-course-exchange-at = Einen neuen Kartenwechsel bei X,Y in Kartenmillimetern anlegen. Ohne diese Angabe wird der Punkt bei --after zum Kartenwechsel (ein normaler Posten) oder bekommt die Kartenwende (ein Wechselpunkt)
cli-arg-course-exchange-flip = Der Kartenwechsel dreht die Karte um
cli-arg-course-exchange-unmark = Die Kartenwechsel-Marke und die Kartenwende vom Punkt bei --after nehmen
cli-arg-course-exchange-remove = Den Kartenwechsel bei --after entfernen und die beiden Strecken verbinden
cli-arg-course-exchange-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-course-issue-before-start = Die Karte wird vor dem Start ausgegeben, wie in Purple Pen
cli-arg-course-issue-after-start = Die Karte wird auf dem Weg vom Start zum ersten Posten ausgegeben (Einzelbahnen)
cli-arg-course-issue-after = Eine weiter hinten stehende Kartenausgabe entfernen, wie sie eine ältere Projektdatei enthalten kann: ihre Position, gezählt ab 1 wie auf der Karte
cli-arg-course-issue-at = Eine neue Kartenausgabe bei X,Y in Kartenmillimetern anlegen
cli-arg-course-issue-remove = Die Kartenausgabe an der genannten Stelle entfernen
cli-arg-course-issue-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-edit-course-stop = { $action ->
    [added] Bahn { $name }: { $code } nach Position { $place } angelegt{ $flip ->
        [yes] , mit Kartenwende
       *[no] {""}
    }
    [marked] Bahn { $name }: Position { $place } ist ein Kartenwechsel{ $flip ->
        [yes] , mit Kartenwende
       *[no] {""}
    }
    [unmarked] Bahn { $name }: Position { $place } ist kein Kartenwechsel mehr
   *[removed] Bahn { $name }: den Punkt an Position { $place } entfernt
}
cli-edit-course-issue = Bahn { $name }: { $code } { $place ->
        [before_start] vor dem Start
        [after_start] nach dem Start
       *[after] an Position { $after }
    } { $action ->
        [added] angelegt
       *[removed] entfernt
    }
mcp-error-exchange-mode = höchstens eines von at, unmark und remove angeben
mcp-error-exchange-place = unmark und remove sowie eine Markierung ohne at brauchen after: die Position des Punkts
mcp-error-issue-mode = entweder at (Kartenausgabe anlegen) oder remove angeben, nicht beides und nicht keines
mcp-error-issue-place = genau eines von before_start, after_start und after angeben
mcp-tool-set-map-exchange = Einen Kartenwechsel einer Einzelbahn hinzufügen, markieren oder entfernen. Mit at (eine Position in Kartenmillimetern) kommt ein neuer Wechselpunkt, ein eigener Posten mit dem Code XCHG1, XCHG2 und so weiter, auf die Strecke vom Start (from_start) oder nach einer Position (after, gezählt ab 1 wie auf der Karte, Querungsstellen eingeschlossen); die Knickpunkte dieser Strecke gehen auf die Seite des Punkts, auf der sie liegen, und die Lücken der Strecke entfallen. Ohne at nennt after den Punkt: er wird zum Kartenwechsel (ein normaler Posten) oder bekommt die Kartenwende (ein Wechselpunkt). unmark nimmt Marke und Kartenwende weg, remove löscht einen Wechselpunkt und verbindet seine beiden Strecken. flip dreht die Karte am Wechsel um. Die Strecke in einen Kartenwechsel ist eine Pflichtstrecke. Gibt action (added, marked, unmarked oder removed), code für einen angelegten Punkt, flip und, wenn Lücken entfielen, gaps_dropped zurück.
mcp-tool-set-map-issue = Die Kartenausgabe einer Bahn hinzufügen oder entfernen. Eine Bahn hat höchstens eine, und sie gehört zum Start: davor (before_start, wie in Purple Pen; Einzel- und Score-Bahnen) oder direkt danach (after_start; Einzelbahnen). Mit at (eine Position in Kartenmillimetern) kommt eine neue Kartenausgabe, ein eigener Posten mit dem Code ISSUE1, ISSUE2 und so weiter. Vor dem Start ist die Strecke von der Ausgabe zum Start eine Pflichtstrecke und zählt nicht zur Bahnlänge. Nach dem Start teilt die Ausgabe die Strecke zum ersten Posten; die Knickpunkte gehen auf die Seite der Ausgabe, auf der sie liegen, und die Lücken der Strecke entfallen. Mit remove wird die Kartenausgabe bei before_start oder after_start entfernt. after (eine Position ab 1) entfernt nur eine weiter hinten stehende Kartenausgabe, wie sie eine ältere Projektdatei enthalten kann. Der Purple-Pen-Export schreibt eine Kartenausgabe vor dem Start in jede Datei; eine Ausgabe nach dem Start kommt nur in eine Datei, die sie schon hat, jeder andere Export lässt sie weg und sagt es. Gibt place (before_start, after_start oder after), action (added oder removed), code und, nach dem Start, gaps_dropped zurück.
mcp-param-set-map-exchange-from-start = Der Kartenwechsel kommt auf die Strecke vom Start zum ersten Posten [Standard: false]
mcp-param-set-map-exchange-after = Der Kartenwechsel kommt auf die Strecke nach dieser Position, oder dieser Punkt wird markiert, entmarkiert oder entfernt; gezählt ab 1 wie auf der Karte, Querungsstellen zählen als Positionen
mcp-param-set-map-exchange-at = Position eines neuen Wechselpunkts in Kartenmillimetern, y zeigt nach unten [Standard: keine, dann wird der Punkt bei after markiert]
mcp-param-set-map-exchange-flip = Der Kartenwechsel dreht die Karte um [Standard: false]
mcp-param-set-map-exchange-unmark = Marke und Kartenwende vom Punkt bei after nehmen [Standard: false]
mcp-param-set-map-exchange-remove = Den Wechselpunkt bei after entfernen und seine beiden Strecken verbinden [Standard: false]
mcp-param-set-map-issue-before-start = Die Kartenausgabe liegt vor dem Start [Standard: false]
mcp-param-set-map-issue-after-start = Die Kartenausgabe liegt direkt nach dem Start, vor dem ersten Posten [Standard: false]
mcp-param-set-map-issue-after = Position einer weiter hinten stehenden Kartenausgabe, die entfernt wird, gezählt ab 1 wie auf der Karte, Querungsstellen zählen als Positionen [Standard: keine]
mcp-param-set-map-issue-at = Position einer neuen Kartenausgabe in Kartenmillimetern, y zeigt nach unten [Standard: keine]
mcp-param-set-map-issue-remove = Die Kartenausgabe an der genannten Stelle entfernen [Standard: false]
editor-op-set-map-exchange = Kartenwechsel ändern
editor-op-set-map-issue = Kartenausgabe ändern
editor-kind-map-exchange = Kartenwechsel
editor-kind-map-issue = Kartenausgabe
editor-prop-exchange-add = Kartenwechsel auf dieser Strecke
editor-prop-issue-before = Kartenausgabe vor dem Start
editor-prop-issue-after = Kartenausgabe nach dem Start
editor-prop-exchange-mark = Kartenwechsel hier
editor-prop-exchange-flip = Die Karte wird gewendet
editor-prop-exchange-remove = Kartenwechsel entfernen
editor-prop-issue-remove = Kartenausgabe entfernen
editor-status-passage-changed = Kartenwechsel oder Kartenausgabe geändert.

# Layer order of special objects (ADR 0130)
cli-edit-special-ordered = Sonderobjekt { $id } liegt jetzt auf Ebene { $position } von { $count }
cli-help-special-order = Ein Sonderobjekt in der Ebenenfolge verschieben: nach vorn, nach hinten oder auf eine Ebene
cli-arg-special-order-id = ID des Sonderobjekts; kein Start und kein Ziel
cli-arg-special-order-front = Das Objekt über alle anderen legen
cli-arg-special-order-back = Das Objekt unter alle anderen legen
cli-arg-special-order-to = Ebene von hinten gezählt, 1 ist die unterste
cli-arg-special-order-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
mcp-error-order-special-args = Gib genau eines von front mit true, back mit true oder to mit einer Ebene an
mcp-tool-order-special = Ein Sonderobjekt in der Ebenenfolge verschieben, die in Purple Pen bestimmt, was oben liegt: nach vorn, nach hinten oder auf eine Ebene ab 1, von hinten gezählt. Start und Ziel haben keine Ebene. Antwortet mit id, position und count.
mcp-param-order-special-id = ID des Sonderobjekts; kein Start und kein Ziel
mcp-param-order-special-front = Das Objekt über alle anderen legen; genau eines von front, back, to angeben
mcp-param-order-special-back = Das Objekt unter alle anderen legen
mcp-param-order-special-to = Ebene von hinten gezählt, ab 1
editor-op-order-special = Ebenenfolge ändern
editor-op-move-specials = Auswahl verschieben
editor-op-remove-specials = Auswahl löschen
editor-prop-selection = Gewählte Objekte
editor-prop-bring-front = Nach vorn
editor-prop-send-back = Nach hinten
editor-prop-order-one = Die Reihenfolge ändert sich für ein Objekt nach dem anderen. Wähle ein einzelnes Objekt.
editor-prop-delete-selection = Gewählte Objekte löschen
editor-status-order-changed = Ebenenfolge geändert.
editor-status-selection-moved = Gewählte Objekte verschoben.
editor-status-selection-deleted = Gewählte Objekte gelöscht.
editor-key-multi-select = Ein Sonderobjekt zur Auswahl hinzufügen oder aus ihr nehmen

mcp-error-both-given = Gib nur eines von {$first} und {$second} an
mcp-tool-set-control-text = Die Texte eines Postens im Beschreibungsblatt setzen oder löschen: seinen eigenen Text (er ersetzt den Text seiner Symbole) sowie die Zeile über und die Zeile unter seiner Reihe. Ein leerer String löscht einen Text, clear entfernt alle drei. Gib mindestens einen an. Ein Zeilenumbruch ist erlaubt.
mcp-tool-set-special-text-lines = Die Texte eines Starts oder Ziels im Beschreibungsblatt setzen oder löschen: seinen eigenen Text sowie die Zeile über und die Zeile unter seiner Reihe. Ein leerer String löscht einen Text, clear entfernt alle drei. Gib mindestens einen an.
mcp-tool-set-visit-text = Die Zeile über und die Zeile unter der Reihe eines Besuchs eines Postens in einer Einzelbahn setzen oder löschen. Der eigene Text eines Postens gehört zum Posten; setze ihn mit set_control_text. Ein leerer String löscht eine Zeile, clear entfernt beide. Gib mindestens eine an.
mcp-tool-set-description-settings = Den Beschreibungsstandard (2004 oder 2018) und die Beschreibungssprache der Veranstaltung setzen oder löschen. Eine neue Purple-Pen-Datei wird in diesem Standard und dieser Sprache geschrieben. Gib mindestens eines von standard, language, no_standard und no_language an, und nie einen Wert zusammen mit seinem no_-Schalter.
mcp-tool-set-symbol-text = Den eigenen Beschreibungstext eines Symbols setzen oder entfernen. Mit lang und text kommt der Text hinzu oder ersetzt den mit gleicher Sprache, Mehrzahl, Geschlecht und Fällen; mit show_key allein legt es fest, ob der Schlüssel des Blatts das Symbol aufführt; mit remove entfällt der Text der Sprache lang, ohne lang alle Texte des Symbols.
mcp-param-set-control-text-text = Der eigene Text des Postens im Blatt, höchstens 200 Zeichen; ein leerer String löscht ihn [Standard: unverändert]
mcp-param-set-control-text-line-before = Die Zeile über der Reihe des Postens, höchstens 200 Zeichen; ein leerer String löscht sie [Standard: unverändert]
mcp-param-set-control-text-line-after = Die Zeile unter der Reihe des Postens, höchstens 200 Zeichen; ein leerer String löscht sie [Standard: unverändert]
mcp-param-set-control-text-clear = Alle drei Texte entfernen [Standard: false]
mcp-param-set-special-text-lines-text = Der eigene Text des Starts oder Ziels im Blatt, höchstens 200 Zeichen; ein leerer String löscht ihn [Standard: unverändert]
mcp-param-set-special-text-lines-line-before = Die Zeile über der Reihe, höchstens 200 Zeichen; ein leerer String löscht sie [Standard: unverändert]
mcp-param-set-special-text-lines-line-after = Die Zeile unter der Reihe, höchstens 200 Zeichen; ein leerer String löscht sie [Standard: unverändert]
mcp-param-set-special-text-lines-clear = Alle drei Texte entfernen [Standard: false]
mcp-param-set-visit-text-line-before = Die Zeile über der Reihe dieses Besuchs, höchstens 200 Zeichen; ein leerer String löscht sie [Standard: unverändert]
mcp-param-set-visit-text-line-after = Die Zeile unter der Reihe dieses Besuchs, höchstens 200 Zeichen; ein leerer String löscht sie [Standard: unverändert]
mcp-param-set-visit-text-clear = Beide Zeilen entfernen [Standard: false]
mcp-param-set-description-settings-standard = Der Beschreibungsstandard, 2004 oder 2018 [Standard: unverändert]
mcp-param-set-description-settings-language = Die Sprache der Beschreibungen als Sprachkürzel, etwa en oder de [Standard: unverändert]
mcp-param-set-description-settings-no-standard = Den Standard entfernen [Standard: false]
mcp-param-set-description-settings-no-language = Die Sprache entfernen [Standard: false]
mcp-param-set-symbol-text-symbol = Die Symbolnummer, etwa 6.2
mcp-param-set-symbol-text-lang = Das Sprachkürzel des Textes, etwa de
mcp-param-set-symbol-text-text = Der Text des Symbols, höchstens 200 Zeichen
mcp-param-set-symbol-text-plural = Der Text ist die Mehrzahlform [Standard: false]
mcp-param-set-symbol-text-gender = Das grammatische Geschlecht des Textes, ein Kennwort [Standard: keines]
mcp-param-set-symbol-text-case = Der grammatische Fall des Textes, ein Kennwort [Standard: keiner]
mcp-param-set-symbol-text-modified-case = Der Fall nach einem Zusatz, ein Kennwort [Standard: keiner]
mcp-param-set-symbol-text-show-key = Ob der Schlüssel des Blatts das Symbol aufführt [Standard: unverändert]
mcp-param-set-symbol-text-remove = Den Text von lang entfernen, ohne lang alle Texte des Symbols. Mit plural, gender, case oder modified_case entfällt nur der Text genau dieser Form [Standard: false]
editor-op-set-control-text = Beschreibungstexte eines Postens ändern
editor-op-set-special-text-lines = Beschreibungstexte von Start oder Ziel ändern
editor-op-set-visit-text = Beschreibungszeilen eines Besuchs ändern
editor-op-set-description-settings = Beschreibungseinstellungen ändern
editor-op-set-symbol-text = Symboltext ändern
cli-edit-control-text-set = Posten { $code }: Beschreibungstexte geändert
cli-edit-special-text-lines-set = { $id }: Beschreibungstexte geändert
cli-edit-visit-text-set = Bahn { $name }, Stelle { $index }: Beschreibungszeilen geändert
cli-event-descriptions-set = Beschreibungsstandard { $standard }, Sprache { $language }
cli-event-symbol-text-set = Symbol { $symbol }: eigener Text geändert
cli-event-symbol-text-removed = Symbol { $symbol }: eigener Text entfernt
editor-sheet-heading = Texte im Beschreibungsblatt
editor-sheet-text = Eigener Text (ersetzt die Symbole)
editor-sheet-before = Zeile darüber
editor-sheet-after = Zeile darunter
editor-sheet-visit-heading = Zeilen dieses Besuchs in der Bahn
editor-descriptions-heading = Beschreibungen
editor-descriptions-standard = Standard
editor-descriptions-standard-none = Wie in der Datei
editor-descriptions-language = Sprache
editor-symbol-texts-heading = Eigene Texte von Symbolen
editor-symbol-text-symbol = Symbolnummer
editor-symbol-text-lang = Sprache
editor-symbol-text-text = Text
editor-symbol-text-plural = Mehrzahlform
editor-symbol-text-remove = Entfernen
editor-status-sheet-text-changed = Beschreibungstexte geändert.
editor-status-descriptions-changed = Beschreibungseinstellungen geändert.
editor-status-symbol-text-changed = Symboltext geändert.
cli-help-control-text = Die Texte eines Postens im Beschreibungsblatt setzen oder löschen: seinen eigenen Text sowie die Zeile über und die Zeile unter seiner Reihe
cli-help-special-text-lines = Die Texte eines Starts oder Ziels im Beschreibungsblatt setzen oder löschen: seinen eigenen Text sowie die Zeile über und die Zeile unter seiner Reihe
cli-help-course-text = Die Zeile über und die Zeile unter der Reihe eines Besuchs eines Postens in einer Bahn setzen oder löschen
cli-help-event-descriptions = Den Beschreibungsstandard und die Beschreibungssprache der Veranstaltung setzen oder entfernen. Eine neue Purple-Pen-Datei wird in ihnen geschrieben
cli-help-event-symbol-text = Den eigenen Beschreibungstext eines Symbols in einer Sprache setzen oder entfernen, oder festlegen, ob der Schlüssel des Blatts es aufführt
cli-arg-control-text-text = Der eigene Text des Postens, höchstens 200 Zeichen; ein leerer Text löscht ihn
cli-arg-control-text-line-before = Die Zeile über der Reihe des Postens; ein leerer Text löscht sie
cli-arg-control-text-line-after = Die Zeile unter der Reihe des Postens; ein leerer Text löscht sie
cli-arg-control-text-clear = Alle drei Texte entfernen
cli-arg-control-text-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-special-text-lines-id = ID des Starts oder Ziels
cli-arg-special-text-lines-text = Der eigene Text des Starts oder Ziels, höchstens 200 Zeichen; ein leerer Text löscht ihn
cli-arg-special-text-lines-line-before = Die Zeile über der Reihe; ein leerer Text löscht sie
cli-arg-special-text-lines-line-after = Die Zeile unter der Reihe; ein leerer Text löscht sie
cli-arg-special-text-lines-clear = Alle drei Texte entfernen
cli-arg-special-text-lines-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-course-text-after = Stelle des Besuchs in der Bahn, ab 1 gezählt wie auf der Karte; Kreuzungspunkte zählen als Stellen
cli-arg-course-text-line-before = Die Zeile über der Reihe dieses Besuchs; ein leerer Text löscht sie
cli-arg-course-text-line-after = Die Zeile unter der Reihe dieses Besuchs; ein leerer Text löscht sie
cli-arg-course-text-clear = Beide Zeilen entfernen
cli-arg-course-text-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-event-descriptions-standard = Der Beschreibungsstandard, 2004 oder 2018
cli-arg-event-descriptions-language = Die Sprache der Beschreibungen als Sprachkürzel, etwa en oder de
cli-arg-event-descriptions-no-standard = Den Standard entfernen
cli-arg-event-descriptions-no-language = Die Sprache entfernen
cli-arg-event-descriptions-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-event-symbol-text-symbol = Die Symbolnummer, etwa 6.2
cli-arg-event-symbol-text-lang = Das Sprachkürzel des Textes, etwa de; mit --remove entfällt nur der Text dieser Sprache
cli-arg-event-symbol-text-text = Der Text des Symbols, höchstens 200 Zeichen; braucht --lang
cli-arg-event-symbol-text-plural = Der Text ist die Mehrzahlform
cli-arg-event-symbol-text-gender = Das grammatische Geschlecht des Textes, ein Kennwort
cli-arg-event-symbol-text-grammatical-case = Der grammatische Fall des Textes, ein Kennwort
cli-arg-event-symbol-text-modified-case = Der Fall nach einem Zusatz, ein Kennwort
cli-arg-event-symbol-text-key = Der Schlüssel des Blatts führt das Symbol auf
cli-arg-event-symbol-text-no-key = Der Schlüssel des Blatts führt das Symbol nicht auf
cli-arg-event-symbol-text-remove = Den Text in --lang entfernen, ohne --lang alle Texte des Symbols
cli-arg-event-symbol-text-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben

error-model-bad-punch = die Lochzange des Postens { $code } ist ungültig: { $reason }
error-model-bad-punch-card = die Kontrollkarte hat { $value } { $what }; erlaubt sind 1 bis 16
word-punch-card-rows = Zeilen
word-punch-card-columns = Spalten
import-ppen-note-punch-pattern-dropped = die Lochzange des Postens { $code } wird weggelassen: das Projekt hält quadratische Lochzangen von 1 bis 32 Punkten
import-ppen-note-punch-card-value-dropped = die Anzahl der { $what } der Kontrollkarte wird weggelassen: das Projekt hält 1 bis 16
word-adopted-punch-pattern = die Lochzange
word-adopted-punch-card = die Kontrollkarte
error-edit-punch-needs-control = { $code } ist kein normaler Posten, daher hat er keine Lochzange
error-edit-bad-punch-card = die Kontrollkarte hat { $value } { $what }; erlaubt sind 1 bis 16
error-edit-bad-punch = { $reason }
error-punch-empty = die Lochzange hat keine Zeilen
error-punch-too-big = die Lochzange ist größer als { $max } mal { $max } Punkte
error-punch-not-square = die Lochzange ist nicht quadratisch: jede Zeile braucht so viele Punkte, wie es Zeilen gibt
error-punch-bad-character = eine Zeile der Lochzange darf nur 0 und 1 enthalten
mcp-tool-set-punch-pattern = Die Lochzange eines normalen Postens setzen oder löschen. rows ist ein quadratisches Raster aus 1 bis 32 Zeilen mit 0 (kein Punkt) und 1 (ein Punkt), oberste Zeile zuerst, etwa ["0100010", "0000000", ...]. clear entfernt die Lochzange. Gib rows oder clear an. Der Purple-Pen-Export schreibt sie.
mcp-tool-set-punch-card = Die Kontrollkarte des Events setzen oder entfernen, das Layout der Karte auf dem Blatt. Gib mindestens eines von rows, columns, left_to_right und top_to_bottom an; es ändert nur die genannten Werte. none entfernt die Karte. Ein nie gesetzter Wert bleibt leer, Purple Pen behält dann seinen Standard.
mcp-param-set-punch-pattern-rows = Die Zeilen der Lochzange als Strings aus 0 und 1; so viele Zeilen wie Punkte je Zeile, höchstens 32
mcp-param-set-punch-pattern-clear = Die Lochzange entfernen [Standard: false]
mcp-param-set-punch-card-rows = Die Zeilen der Karte, 1 bis 16 [Standard: unverändert]
mcp-param-set-punch-card-columns = Die Spalten der Karte, 1 bis 16 [Standard: unverändert]
mcp-param-set-punch-card-left-to-right = Die Felder werden von links nach rechts nummeriert [Standard: unverändert]
mcp-param-set-punch-card-top-to-bottom = Die Felder werden von oben nach unten nummeriert [Standard: unverändert]
mcp-param-set-punch-card-none = Die Karte entfernen [Standard: false]
editor-op-set-punch-pattern = Lochzange ändern
editor-op-set-punch-card = Kontrollkarte ändern
cli-edit-control-punch-set = Posten { $code }: Lochzange gesetzt
cli-edit-control-punch-cleared = Posten { $code }: Lochzange entfernt
cli-event-punch-card-set = Kontrollkarte: { $rows } Zeilen, { $columns } Spalten
cli-event-punch-card-none = Kontrollkarte entfernt
cli-help-control-punch = Die Lochzange eines Postens setzen oder löschen, ein quadratisches Punktraster aus Zeilen mit 0 und 1
cli-help-event-punch-card = Die Kontrollkarte des Events setzen oder entfernen, das Layout der Karte auf dem Blatt
cli-arg-control-punch-rows = Die Zeilen der Lochzange, durch Kommas getrennt, jede aus 0 und 1, etwa 0100010,0000000,...; so viele Zeilen wie Punkte je Zeile, höchstens 32
cli-arg-control-punch-clear = Die Lochzange entfernen
cli-arg-control-punch-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
cli-arg-event-punch-card-rows = Die Zeilen der Karte, 1 bis 16
cli-arg-event-punch-card-columns = Die Spalten der Karte, 1 bis 16
cli-arg-event-punch-card-left-to-right = Die Felder von links nach rechts nummerieren (true oder false)
cli-arg-event-punch-card-top-to-bottom = Die Felder von oben nach unten nummerieren (true oder false)
cli-arg-event-punch-card-none = Die Karte entfernen
cli-arg-event-punch-card-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
editor-punch-heading = Lochzange
editor-punch-size = Punkte je Zeile
editor-punch-clear = Lochzange entfernen
editor-punch-card-heading = Kontrollkarte
editor-punch-card-rows = Zeilen
editor-punch-card-columns = Spalten
editor-punch-card-ltr = Von links nach rechts nummeriert
editor-punch-card-ttb = Von oben nach unten nummeriert
editor-punch-card-unset = Wie in der Datei
editor-punch-card-yes = Ja
editor-punch-card-no = Nein
editor-punch-card-none = Karte entfernen
editor-status-punch-changed = Lochzange geändert.
editor-status-punch-card-changed = Kontrollkarte geändert.
error-model-bad-appearance = das Erscheinungsbild ist ungültig: { $reason }
error-edit-bad-appearance = { $reason }
error-appearance-ratio = { $what } ist { $value }; erlaubt sind 0,1 bis 10
error-appearance-length = { $what } ist { $value } mm; erlaubt sind 0 bis 20
error-appearance-cmyk = der Purpurton hat den Wert { $value }; Cyan, Magenta, Gelb und Schwarz müssen je 0 bis 1 sein
error-appearance-layer = die Kartenebene ist { $value }; erlaubt sind 0 bis 1000
error-appearance-font = die Schrift „{ $value }“ für die Nummern gibt es nicht; erlaubt sind Roboto und Arial
word-appearance-circle_size_ratio = das Größenverhältnis der Kreise
word-appearance-line_width_ratio = das Breitenverhältnis der Linien
word-appearance-number_size_ratio = das Größenverhältnis der Nummern
word-appearance-center_dot_mm = der Durchmesser des Mittelpunkts
word-appearance-number_outline_mm = die Breite der Nummernumrandung
word-appearance-auto_leg_gap_mm = die Größe der automatischen Streckenlücke
word-appearance-number_font = die Schrift der Nummern
word-appearance-blend = die Mischung des Purpurs mit der Karte
word-appearance-purple_cmyk = der Purpurton des Aufdrucks
import-ppen-note-appearance-value-dropped = { $what } der Datei wird weggelassen: der Wert liegt außerhalb dessen, was das Projekt hält
word-adopted-appearance = das Erscheinungsbild
error-edit-bad-appearance-choice = { $value } ist kein Wert von { $what }
error-edit-blend-needs-layer = die Mischart layer braucht die Nummer der Kartenebene
error-edit-layer-needs-blend = eine Nummer der Kartenebene gehört nur zur Mischart layer
error-edit-unset-and-set = { $what } wird gesetzt und zugleich zurückgenommen; gib nur eines an
error-edit-purple-both-ways = gib entweder einen Purpurton oder den Standardpurpur an, nicht beides
mcp-tool-set-appearance = Das Erscheinungsbild des Events setzen oder zurücksetzen, die Einstellungen, mit denen Purple Pen die Bahnen und das Blatt zeichnet. Gib mindestens einen Wert an; es ändert nur die genannten Werte. reset entfernt das Erscheinungsbild. Verhältnisse sind 0,1 bis 10, Längen 0 bis 20 mm, jeder Purpurwert 0 bis 1, number_font Roboto oder Arial. scale_sizes ist none, relative_to_map oder relative_to_15000. blend ist off, blend oder layer, und layer braucht layer, die Nummer der Kartenebene, 0 bis 1000. purple_cmyk sind vier Zahlen; default_purple entfernt die Farbe; unset nimmt einzelne Werte auf „nicht gesetzt“ zurück. Ein nie gesetzter Wert bleibt leer, Purple Pen behält dann seinen Standard. Purple Pen wendet die Werte an; weder die Editor-Vorschau noch freemapper-print zeichnen sie.
mcp-error-purple-needs-four = purple_cmyk braucht vier Zahlen (Cyan, Magenta, Gelb, Schwarz), nicht { $count }
mcp-param-set-appearance-circle-size-ratio = Die Größe der Postenkreise im Verhältnis zum Standard, 0,1 bis 10 [Standard: unverändert]
mcp-param-set-appearance-line-width-ratio = Die Breite der Bahnlinien im Verhältnis zum Standard, 0,1 bis 10 [Standard: unverändert]
mcp-param-set-appearance-center-dot-mm = Der Durchmesser des Mittelpunkts in Millimetern, 0 bis 20 [Standard: unverändert]
mcp-param-set-appearance-number-size-ratio = Die Größe der Postennummern im Verhältnis zum Standard, 0,1 bis 10 [Standard: unverändert]
mcp-param-set-appearance-number-bold = Die Postennummern fett drucken [Standard: unverändert]
mcp-param-set-appearance-number-font = Die Schrift der Postennummern, Roboto oder Arial [Standard: unverändert]
mcp-param-set-appearance-number-outline-mm = Die Breite der Umrandung der Postennummern in Millimetern, 0 bis 20 [Standard: unverändert]
mcp-param-set-appearance-auto-leg-gap-mm = Die Größe der Lücken, die Purple Pen selbst in Strecken schneidet, in Millimetern, 0 bis 20 [Standard: unverändert]
mcp-param-set-appearance-scale-sizes = Wie die Symbolgrößen skalieren: none, relative_to_map oder relative_to_15000. Der Wert bestimmt auch, unter welchem Maßstab Purple Pen die Kreislücken ablegt [Standard: unverändert]
mcp-param-set-appearance-blend = Wie das Purpur auf die Karte trifft: off, blend oder layer [Standard: unverändert]
mcp-param-set-appearance-layer = Die Nummer der Kartenebene, unter der das Purpur liegt, 0 bis 1000; nur mit blend layer [Standard: keine]
mcp-param-set-appearance-purple-cmyk = Der Purpurton als Cyan, Magenta, Gelb und Schwarz, je 0 bis 1 [Standard: unverändert]
mcp-param-set-appearance-default-purple = Den Purpurton entfernen, damit der von Purple Pen bleibt [Standard: false]
mcp-param-set-appearance-descriptions-purple = Das Beschreibungsblatt in Purpur drucken [Standard: unverändert]
mcp-param-set-appearance-ocad-overprint = Die OCAD-Überdruckfarben benutzen [Standard: unverändert]
mcp-param-set-appearance-unset = Namen von Werten, die auf „nicht gesetzt“ zurückgehen, etwa number_bold oder blend; nicht zugleich mit einem Wert desselben Felds [Standard: keine]
mcp-param-set-appearance-reset = Das Erscheinungsbild des Events entfernen; Werte, die die verknüpfte Purple-Pen-Datei hat, bleiben in der Datei [Standard: false]
editor-op-set-appearance = Erscheinungsbild ändern
cli-event-appearance-set = Erscheinungsbild: { $count } Angaben geändert
cli-event-appearance-reset = Erscheinungsbild entfernt
cli-help-event-appearance = Das Erscheinungsbild des Events setzen oder zurücksetzen, die Einstellungen, mit denen Purple Pen die Bahnen und das Blatt zeichnet
cli-arg-event-appearance-circle-size = Die Größe der Postenkreise im Verhältnis zum Standard, 0,1 bis 10
cli-arg-event-appearance-line-width = Die Breite der Bahnlinien im Verhältnis zum Standard, 0,1 bis 10
cli-arg-event-appearance-center-dot = Der Durchmesser des Mittelpunkts in Millimetern, 0 bis 20
cli-arg-event-appearance-number-size = Die Größe der Postennummern im Verhältnis zum Standard, 0,1 bis 10
cli-arg-event-appearance-number-bold = Die Postennummern fett drucken (true oder false)
cli-arg-event-appearance-number-font = Die Schrift der Postennummern, Roboto oder Arial
cli-arg-event-appearance-number-outline = Die Breite der Umrandung der Postennummern in Millimetern, 0 bis 20
cli-arg-event-appearance-leg-gap = Die Größe der Lücken, die Purple Pen selbst in Strecken schneidet, in Millimetern, 0 bis 20
cli-arg-event-appearance-scale-sizes = Wie die Symbolgrößen skalieren: none, relative_to_map oder relative_to_15000
cli-arg-event-appearance-blend = Wie das Purpur auf die Karte trifft: off, blend oder layer
cli-arg-event-appearance-layer = Die Nummer der Kartenebene, unter der das Purpur liegt, 0 bis 1000, mit --blend layer
cli-arg-event-appearance-purple = Der Purpurton als Cyan, Magenta, Gelb und Schwarz, je 0 bis 1, etwa 0.1,0.9,0.2,0
cli-arg-event-appearance-default-purple = Den Purpurton entfernen, damit der von Purple Pen bleibt
cli-arg-event-appearance-descriptions-purple = Das Beschreibungsblatt in Purpur drucken (true oder false)
cli-arg-event-appearance-ocad-overprint = Die OCAD-Überdruckfarben benutzen (true oder false)
cli-arg-event-appearance-unset = Einen Wert auf „nicht gesetzt“ zurücknehmen, mit seinem Namen, etwa number_bold; mehrfach möglich
cli-arg-event-appearance-reset = Das Erscheinungsbild des Events entfernen
cli-arg-event-appearance-json = Die Antwort des MCP-Werkzeugs als JSON ausgeben
editor-appearance-heading = Erscheinungsbild
editor-appearance-note = Purple Pen wendet diese Werte an. Die Vorschau hier und freemapper-print zeichnen sie nicht.
editor-appearance-unset = Nicht gesetzt
editor-appearance-yes = Ja
editor-appearance-no = Nein
editor-appearance-circle-size = Kreisgröße (Verhältnis)
editor-appearance-line-width = Linienbreite (Verhältnis)
editor-appearance-center-dot = Mittelpunkt (mm)
editor-appearance-number-size = Nummerngröße (Verhältnis)
editor-appearance-number-outline = Nummernumrandung (mm)
editor-appearance-leg-gap = Automatische Streckenlücke (mm)
editor-appearance-number-bold = Nummern fett
editor-appearance-descriptions-purple = Beschreibungsblatt in Purpur
editor-appearance-ocad-overprint = OCAD-Überdruckfarben
editor-appearance-number-font = Schrift der Nummern
editor-appearance-scale-sizes = Symbolgrößen skalieren
editor-appearance-scale-none = Gar nicht
editor-appearance-scale-relative-to-map = Mit der Karte
editor-appearance-scale-relative-to-15000 = Für 1:15000
editor-appearance-blend = Purpur auf der Karte
editor-appearance-blend-off = Deckt die Karte ab
editor-appearance-blend-blend = Mischt sich mit der Karte
editor-appearance-blend-layer = Unter einer Kartenebene
editor-appearance-layer = Kartenebene
editor-appearance-purple-c = Purpur, Cyan (0 bis 1)
editor-appearance-purple-m = Purpur, Magenta (0 bis 1)
editor-appearance-purple-y = Purpur, Gelb (0 bis 1)
editor-appearance-purple-k = Purpur, Schwarz (0 bis 1)
editor-appearance-purple-incomplete = Der Purpurton braucht alle vier Werte oder keinen.
editor-appearance-nothing = Nichts zu ändern: kein Wert weicht vom Event ab.
editor-appearance-default-purple = Purpur von Purple Pen nehmen
editor-appearance-reset = Erscheinungsbild entfernen
editor-status-appearance-changed = Erscheinungsbild geändert.
