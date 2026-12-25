# Program texts of freemapper-courseplan, English (reference language, ADR 0022).
# Variable names are the same in every language. Values from other programs (parser
# messages of the toml crate, operating system errors) arrive in $source and $message
# and stay in English.

## Words used inside other messages

word-kind-individual = individual
word-kind-team = team
word-kind-relay = relay
word-kind-forked = forked
word-kind-score = score
word-what-control = control
word-what-course = course
word-what-special-object = special object
word-what-class = class
word-what-control-or-special-object = control or special object
word-what-length-override = length override
word-what-first-control-number = first control number
word-name-control-code = control code
word-name-special-object-id = special object id
word-name-course-name = course name
word-name-class-name = class name
word-name-organizer = organizer
word-name-accepted-finding-note = note of an accepted finding
word-name-sheet-text = text of the description sheet
word-name-custom-symbol-texts = number of custom symbol texts
word-name-texts-of-a-symbol = number of texts of one symbol
word-name-symbol-text = symbol text
word-name-symbol-text-language = language of a symbol text
word-name-symbol-text-gender = gender of a symbol text
word-name-symbol-text-case = case of a symbol text
word-name-symbol-text-modified-case = modified case of a symbol text
word-name-description-standard = description standard
word-name-description-language = description language
word-name-symbol-number = symbol number
word-map-sprint = sprint
word-map-schoolyard = schoolyard
word-map-forest = forest
word-symbol-set-unnamed = (no name)

## Inconsistencies inside an event (ModelError)

error-model-duplicate-control = control { $code } is defined more than once
error-model-duplicate-course = course { $name } is defined more than once
error-model-duplicate-class = class { $name } is defined more than once
error-model-duplicate-special-id = special object id { $id } is used more than once
error-model-unknown-course-in-special = special object { $id } belongs to course { $course }, which is not defined
error-model-unknown-control = course { $course } uses control { $code }, which is not defined
error-model-fork-graph-index = course { $course } has a graph of forks and loops that points to a missing course-control ({ $index })
error-model-unknown-start = course { $course } has start { $id }, which is not defined
error-model-unknown-finish = course { $course } has finish { $id }, which is not defined
error-model-team-too-small = course { $course } has team size { $team_size }, at least 2 is needed
error-model-free-control-is-mandatory = course { $course } lists control { $code } as free and as mandatory
error-model-blank-name = { $what } "{ $value }" is empty or starts or ends with a space
error-model-invalid-character = { $what } contains the control or invisible character { $point }
error-model-too-long = { $what } is { $len } characters long, at most { $limit } are allowed
error-model-blank-note = the note of accepted finding { $name } is empty
error-model-bad-description-setting = { $what } "{ $value }" is not valid
error-model-duplicate-symbol-text = the custom symbol texts list symbol { $symbol } twice
error-model-code-clashes-with-special = control code { $code } is also the id of a special object
error-model-duplicate-course-in-special = special object { $id } lists course { $course } more than once
error-model-too-few-points = { $kind } { $id } needs at least { $needed ->
    [one] { $needed } point
   *[other] { $needed } points
}
error-model-too-many-points = { $kind } { $id } has more than { $limit } points
error-model-bad-special = special object { $id } is not valid: { $reason }
error-special-text-blank = the text is empty or blank
error-special-text-too-long = the text is longer than { $max } characters
error-special-text-control-character = the text contains a control character; only line breaks are allowed
error-special-text-size-out-of-range = the text size is outside 1 to 50 mm
error-model-date-not-a-date = event date { $date } is not a date; write it as YYYY-MM-DD, without time or offset
error-model-bad-course-data = course { $course } has invalid course data: { $reason }
error-course-data-title-too-long = the secondary title is longer than { $max } characters
error-course-data-title-control-character = the secondary title contains a control character
error-course-data-title-too-many-lines = the secondary title has more than { $max } lines
error-course-data-length-out-of-range = the length override is not between 1 and 200000 m
error-course-data-load-too-large = the load is more than { $max }
error-course-data-first-number-out-of-range = the first control number is not between 1 and 9999
error-model-bad-flag-part = course { $course } has invalid flagging on the leg after position { $after }: { $reason }
error-model-bad-issue-lead = course { $course }: { $code } before the start is not a map issue point
error-model-bad-issue-at = control { $code } has a place in a leg but is not a map issue point
error-model-bad-exchange = course { $course } has an invalid map exchange at { $code }: { $flip ->
    [flip] a flip needs a map exchange
   *[mark] only a normal control can carry the exchange mark
}
error-flag-part-no-such-bend = its bend is not a bend of the leg
error-flag-part-with-taped = the leg is a marked route as a whole
error-model-bad-gap = course { $course } has an invalid gap at { $site }: { $reason }
error-gap-empty = a gap has no extent
error-gap-not-finite = a gap holds a number that is not finite
error-gap-out-of-range = a gap lies outside the allowed range
error-gap-too-many = more than { $limit } gaps in one place
error-gap-beyond-leg = a gap ends at { $to } mm, beyond the leg of { $length } mm
error-model-unsupported-format = project file format { $format } is newer than this program supports
error-model-unknown-key-top = unknown key { $key } at the top level
error-model-unknown-key-in = unknown key { $key } in { $table }

## Project files (ProjectError)

error-project-read = cannot read { $path }: { $source }
error-project-write = cannot write { $path }: { $source }
error-project-changed = { $path } changed since it was read; nothing was written
error-project-already-exists = { $path } already exists; choose another project file or remove it
error-project-parse = cannot parse { $path }: { $message }
error-project-serialise = cannot serialise { $path }: { $message }
error-project-invalid = { $path } is not a consistent event:{ $list }

## Starting an event (InitError)

error-init-map = cannot read map { $path }: { $source }
error-init-forest = This forest map uses the symbol set { $found }, but only ISOM 2017-2 is supported for forest maps (ADR 0092).
error-score-forest = Score suggest, draft and length do not work on forest maps: the route search knows neither elevation nor vegetation speed, so its times would mislead (ADR 0092). Setting a score course by hand works; check leaves its length bands untested.
error-init-io = cannot create folder { $path }: { $source }

## Measuring courses (CourseError)

error-course-not-supported = course { $course } is a { $kind } course; only individual courses are supported yet
error-course-unknown-course = course { $course } does not exist
error-course-unknown-reference = course { $course } refers to { $id }, which the event does not define

## Rule profiles (RulesError)

error-rules-unknown-profile = unknown rule profile { $id }; available: { $list }
error-rules-not-a-base = rule profile { $id } is an overlay, not a base profile
error-rules-not-an-overlay = rule profile { $id } is a base profile, not an overlay
error-rules-overlay-for-another-base = overlay { $id } extends { $other }, not { $name }
error-rules-malformed = rule profile { $id } is malformed: { $message }
error-rules-unknown-key = rule { $name } in profile { $id } has the unknown key { $key }
error-rules-unknown-rule = overlay { $id } switches off rule { $name }, which the base profile does not have
error-rules-ambiguous = more than one active rule gives { $key } { $value }: { $list }

## Editing (EditError)

error-edit-invalid = the change would make the event inconsistent: { $errors }
error-edit-not-found = there is no { $what } { $id }
error-edit-code-taken = control { $code } already exists
error-edit-code-taken-swap = control { $code } already exists; pass swap to exchange the codes of the two controls
error-edit-bad-code = the control code "{ $code }" must not contain white space or control characters
error-edit-not-visited = course { $course } does not visit control { $code }
error-edit-id-taken = special object { $id } already exists
error-edit-name-taken = course { $name } already exists
error-edit-outside-map = point ({ $x }, { $y }) is outside the map, which spans ({ $min_x }, { $min_y }) to ({ $max_x }, { $max_y })
error-edit-in-use = { $id } is still used by { $courses }; change those first
error-edit-not-supported = course { $course } is not an individual course; only individual and score courses can be edited yet
error-edit-bad-index = course { $course } has no control at position { $index }
error-edit-special-would-cover-all-courses = { $count ->
    [one] course { $course } is the only course of { $specials }; without it, { $specials } would apply to all courses. Assign { $specials } to another course first or remove it
   *[other] course { $course } is the only course of { $specials }; without it, they would apply to all courses. Assign them to another course first or remove them
}
error-edit-start-or-finish-has-no-courses = special object { $id } is a start or finish; each course names its start and finish itself
error-edit-no-layer = special object { $id } is a start or finish and has no layer
error-edit-order-out-of-range = layer position { $to } is outside 1 to { $count }
error-edit-bad-selection = the selection is empty or names a special object twice
error-edit-unknown-rule = rule { $name } is not an active rule of rule profile { $id }
error-edit-finding-needs-place = findings of rule { $name } sit at { $places }; name that place
error-edit-finding-has-one-place = a finding of rule { $name } has one place: give a course, controls or legs of one course
error-edit-finding-wrong-place = findings of rule { $name } sit at { $places }, never at { $place }
error-edit-accepted-not-found = there is no accepted finding of rule { $name } at this place
error-edit-start-window-zero = the start window must be at least 1 minute
error-edit-too-many-bends = a leg of course { $course } may have at most { $limit } bends
error-edit-blank-rule-category = the rule category of class { $name } is empty; give a category or clear it
error-gap = course { $course } cannot take these gaps: { $reason }
error-edit-fork = the forks and loops of course { $course } are not valid: { $source }
error-edit-fork-too-few-branches = a fork needs at least two branches
error-edit-fork-empty-branch = a branch or loop body needs at least one control
error-edit-not-forked = course { $course } has no forks or loops
error-edit-no-such-split = course { $course } has no fork or loop number { $split }
error-edit-no-such-branch = fork or loop { $split } of course { $course } has no branch number { $branch }
error-edit-fork-nested = a branch of course { $course } holds another fork or loop; change or remove that one first
error-edit-fork-issue-point = course { $course } has a map issue point; remove it before adding forks
error-edit-map-issue-twice = course { $course } already has a map issue point
error-edit-map-issue-not-at-start = a map issue point belongs to the start of course { $course }: before it or directly after it
error-edit-no-map-issue-before-start = course { $course } has no map issue point before its start
error-edit-bad-stop-kind = { $which ->
    [add] only a map exchange or a map issue point can be added
   *[stop] the stop { $code } is not of a kind this change works on
}
error-no-circle-gaps = { $code } is a crossing point and has no circle gaps
error-edit-blank-organizer = the organizer is empty; give a name or clear it
error-edit-bad-symbol = symbol { $id } cannot be used in column { $column } of a control description; pick a symbol that column offers
error-edit-no-description = { $id } is not a start or finish, so it has no description
error-edit-bad-sheet-text = the { $what } of the description sheet is refused: { $reason }
error-sheet-empty = the text is empty
error-sheet-too-long = the text is longer than { $max } characters
error-sheet-control-character = the text contains a control or invisible character; only line breaks are allowed
word-sheet-text = text
word-sheet-line-before = line before
word-sheet-line-after = line after
word-sheet-symbol-text = symbol text
error-edit-visit-has-no-own-text = a visit of a course has no text of its own; give the text to the control
error-edit-map-issue-has-no-text = { $code } is a map issue point and takes no description sheet text
error-edit-bad-description-setting = the description setting { $what } "{ $value }" is not valid
error-edit-no-symbol-text = there is no custom text of symbol { $symbol } to remove
error-edit-bad-column-text = the text of column F of { $code } must be at most 200 characters, without line breaks or tabs; a crossing point and a finish take no text
error-edit-not-a-text = special object { $id } is not a text
error-edit-image-format = the file is not a PNG, JPEG, GIF or BMP image
error-edit-image-too-large = the image file has { $bytes } bytes; the limit is 6291456 bytes
error-edit-not-rotatable = special object { $id } ({ $kind }) is an axis-aligned box and cannot be rotated; move or stretch it instead
error-edit-not-stretchable = special object { $id } ({ $kind }) has no extent and cannot be stretched; move it instead
error-edit-wrong-kind = special object { $id } is a { $kind }; this change works on { $expected } only
error-edit-flat-box = descriptions box { $id } lies on one line and has no height; stretch it with a vertical factor of 1
error-edit-nothing-to-change = nothing to change; give at least one value
error-course-data = course { $course }: invalid course data: { $reason }
error-flag-bend-out-of-range = course { $course }: the flagging names bend { $bend }, but the number of bends on the leg is { $bends }
error-not-for-score-course = course { $course } is a score course; it takes no { $what }
error-edit-map-scale-differs = the new map is drawn for 1:{ $new }, the event for 1:{ $old }; a map of another scale cannot take the event over
error-edit-outside-new-map = { $id } at ({ $x }, { $y }) lies outside the new map, which spans ({ $min_x }, { $min_y }) to ({ $max_x }, { $max_y })
error-edit-nothing-to-transform = the event has no control and no special object, so there is nothing to transform
error-edit-no-extent = special object { $id } has no extent; give a pivot to rotate or stretch it
error-transform-out-of-range = a position would lie more than 100000 mm from the origin
error-transform-not-finite = a number is not finite
error-transform-factor-out-of-range = a stretch factor must be between 0.01 and 100
error-transform-no-change = both stretch factors are 1, so nothing would change
error-transform-angle-out-of-range = the angle must be between -360 and 360 degrees
error-transform-text-size-out-of-range = the text would get a size outside 1 to 50 mm

## Reading OOM maps (OmapError)

error-omap-xml = invalid OOM XML: { $message }
error-omap-missing-element = element <{ $name }> not found
error-omap-io = { $message }
error-omap-binary-format = This file is in the old binary format of OpenOrienteering Mapper, which this program cannot read. Open it in Mapper and save it again as a current .omap or .xmap file.
error-omap-unsupported = { $message }

## Checking (check)

check-severity-error = error
check-severity-warning = warning
check-severity-hint = hint
check-location-event = event
check-location-course = course { $course }
check-location-control = control { $code }
check-location-controls = controls { $codes }
check-location-start = start { $id }
check-location-finish = finish { $id }
check-location-leg = course { $course }, leg { $leg }
check-location-legs = course { $course }, legs { $legs }
check-leg-end-start = start
check-leg-end-finish = finish
check-skip-training = not checked at a training
check-skip-discipline = the rule is not for { $discipline ->
        [sprint] sprint
        [middle] middle distance
        [long] long distance
        [ultralong] ultralong distance
       *[other] { $discipline }
    } events
check-skip-map-kind = the rule is not for { $kind ->
        [sprint] sprint maps
        [schoolyard] schoolyard maps
        [forest] forest maps
       *[other] { $kind } maps
    }
check-note-non-standard-scale = 1:{ $scale } is not a standard scale for { $kind ->
        [sprint] sprint maps
        [schoolyard] schoolyard maps
        [forest] forest maps
       *[other] { $kind } maps
    }. The course symbols keep their 1:{ $base_scale } size. Use this course for training only.
check-skip-print-scale = no rule of this kind for print scale 1:{ $scale }
check-skip-course-kind = { $kind ->
        [team] team courses
        [relay] relay courses
       *[other] { $kind } courses
    } are not checked yet
check-skip-course-unresolved = the course refers to { $id }, which the event does not define; it is not checked
check-skip-class-not-mapped = class { $name } has no rule category; class set --rule-category assigns one
check-skip-climb-missing = the course has no climb
check-skip-needs-route-analysis = the rule is about the running route, and the route analysis is missing; a straight line between controls is not checked
check-skip-value-missing = the rule has no value { $name }
check-skip-no-map-extent = the map has no objects, so it has no edge
check-skip-score-no-map = the map has no objects, so no route times can be computed
check-skip-score-forest = route times are not computed on a forest map: the route search knows neither elevation nor vegetation speed
check-skip-score-travel = route times cannot be computed. The error text is English: { $error }
check-skip-start-window-missing = the event has no start window; event start-window sets it
check-skip-starters-missing = classes without an expected number of starters: { $classes }; class set --starters sets it
check-skip-length-no-reference = no course carries category { $category }, so the length table has no reference
check-skip-length-reference-empty = the reference course { $course } has length 0
check-skip-category-not-in-table = categories in no row of the table: { $categories }
check-skip-switched-off = rule profile { $overlay } switches the rule off
check-distance-min = { $first_kind ->
        [start] start
        [finish] finish
        [crossing] crossing point
        [exchange] map exchange
        [issue] map issue point
       *[control] control
    } { $first } and { $second_kind ->
        [start] start
        [finish] finish
        [crossing] crossing point
        [exchange] map exchange
        [issue] map issue point
       *[control] control
    } { $second } are { $metres } m apart, at least { $limit } m required
check-distance-similar = controls { $first } and { $second } stand at similar features ({ $first_symbol }, { $second_symbol }) and are { $metres } m apart, at least { $limit } m required
check-map-edge = { $kind ->
        [start] start
        [finish] finish
        [crossing] crossing point
        [exchange] map exchange
        [issue] map issue point
       *[control] control
    } { $id } is { $metres } m from the map edge, at least { $limit } m required
check-inside-map = { $kind ->
        [start] start
        [finish] finish
        [crossing] crossing point
        [exchange] map exchange
        [issue] map issue point
       *[control] control
    } { $id } at { $x }, { $y } mm on the map is outside the mapped area: the nearest map object, symbol { $symbol }, is { $metres } m away, at most { $limit } m allowed
check-map-margin = { $kind ->
        [start] start
        [finish] finish
        [crossing] crossing point
        [exchange] map exchange
        [issue] map issue point
       *[control] control
    } { $id } at { $x }, { $y } mm is { $metres } m from the edge of the mapped area, at least { $limit } m required
check-control-dead-end = Control { $id } is { $bound ->
        [atleast] at least { $metres } m
       *[exact] { $metres } m
    } deep in a dead end, more than the { $limit } m allowed. A runner has no route choice there and runs one long leg in and out.
check-start-finish-distance = Start { $start } and finish { $finish } of course { $course } are { $metres } m apart. Sprint events usually keep them within { $limit } m (setting start_finish_max_m).
check-leg-through-control = { $metres ->
        [0] the leg runs over { $stop_kind ->
            [start] start
            [finish] finish
            [crossing] crossing point
            [exchange] map exchange
            [issue] map issue point
           *[control] control
        } { $stop }
       *[other] the leg passes { $metres } m from { $stop_kind ->
            [start] start
            [finish] finish
            [crossing] crossing point
            [exchange] map exchange
            [issue] map issue point
           *[control] control
        } { $stop }, inside its circle radius of { $limit } m
    }
check-control-in-forbidden-special = control { $code } stands inside the out-of-bounds area { $id }, at { $x }, { $y } mm on the map
check-control-in-forbidden-map = control { $code } stands inside a map area with the out-of-bounds symbol { $symbol }, at { $x }, { $y } mm on the map
check-acute-angle = the legs at { $stop_kind ->
        [crossing] crossing point
        [exchange] map exchange
        [issue] map issue point
       *[control] control
    } { $stop } form an angle of { $degrees }°, at least { $limit }° required
check-straight-angle = the legs at control { $stop } form an angle of { $degrees }°, at most { $limit }° wanted
check-number-gap-small = the number of control { $stop } is { $gap } mm from the circle, at least { $limit } mm wanted
check-number-gap-large = the number of control { $stop } is { $gap } mm from the circle, at most { $limit } mm wanted
check-opposing-legs = the two legs run in opposite directions for { $metres } m at most { $limit } m apart, less than { $min_length } m allowed
check-code-range = code { $code } is outside the allowed range { $min } to { $max }
check-code-not-numeric = code { $code } is not a number
check-code-pair = codes { $first } and { $second } must not both be used in one event
check-code-confusable-rotated = codes { $first } and { $second } look alike when turned upside down and follow each other
check-code-confusable-six-nine = codes { $first } and { $second } differ only by 6 and 9 and follow each other
check-same-objects-in-circle = control { $code } stands at symbol { $symbol }, which occurs again within its circle, and column C of the description is empty
check-start-capacity = { $needed } different first controls are needed for the starters per minute, but only { $available } in use
check-start-capacity-shared = { $needed } different first controls are needed for the starters per minute, but only { $available } in use; first controls shared by several courses: { $shared }
check-first-leg-angle = the first legs from start { $start } to controls { $first } and { $second } differ in direction by only { $degrees }°, at least { $limit }° required
check-length-table = the course length is outside the table: { $rows }
check-length-table-row = { $categories }: { $percent } % of the { $reference } course, allowed { $min } to { $max } %
check-length-table-reference-twice = courses { $courses } all carry category { $category }; course { $first } serves as the reference for the length table
check-difficulty-mix = the course mixes easy categories ({ $easy }) with hard ones ({ $hard })
check-nor-lkm = the course has { $actual } Lkm ({ $length } km length, { $climb } m climb), outside the recommendation: { $rows }
check-nor-lkm-row = { $categories }: target { $target } Lkm, allowed { $min } to { $max } Lkm
check-score-value-mismatch = control { $code } carries the value { $expected } in its code, but score course { $course } gives it { $value } points
check-score-value-no-code = the code { $code } carries no value, because a score code has two or more digits and does not end in 0, but score course { $course } gives the control { $value } points
check-score-code-alike = codes { $first } and { $second } in score course { $course } look alike when turned upside down or differ only by 6 and 9
check-score-ring = the { $count } controls of score course { $course } stand in a ring round start and finish. The largest gap is { $gap } degrees and the distances vary by { $variation } percent, so the order is obvious
check-score-obvious-order = the controls of score course { $course } have an obvious order. { $hull } percent lie on the outer hull, and running to the nearest control each time is only { $excess } percent longer than the shortest order found
check-score-length-good-below = in score course { $course } the good runner scores { $percent } percent of all points, below the band of { $low } to { $high } percent. The course is too long
check-score-length-good-above = in score course { $course } the good runner scores { $percent } percent of all points, above the band of { $low } to { $high } percent. The course is too short
check-score-length-very-good-misses = in score course { $course } the very good runner cannot take every control within the limit. { $missing } points stay out of reach
check-score-length-very-good-over = in score course { $course } the very good runner needs { $percent } percent of the limit for every control
check-score-length-very-good-early = in score course { $course } the very good runner takes every control and finishes after { $percent } percent of the limit, before the band of { $low } to { $high } percent
check-score-limit-range = score course { $course } has a time limit of { $limit } minutes. { $min } to { $max } minutes is usual
check-score-penalty-pays = score course { $course } deducts { $penalty } points per minute over the limit, less than its highest control value of { $highest }. Running over can pay off
check-score-link-self = score course { $course } links control { $code } to itself
check-score-link-not-in-course = the link { $first }–{ $second } of score course { $course } names control { $missing }, which the course does not have
check-score-link-duplicate = the link { $first }–{ $second } appears more than once in score course { $course }
check-score-link-out-of-bounds = the straight line of the link { $first }–{ $second } in score course { $course } crosses the out-of-bounds area { $id }
check-score-link-forbidden-route = the straight line of the link { $first }–{ $second } in score course { $course } crosses the forbidden route { $id }
check-score-link-no-choice = the link { $first }–{ $second } in score course { $course } has no second route of similar length. Accept the finding with a note if that is intended
check-score-mix = in score course { $course } { $hard } of { $count } controls are hard, { $actual } percent. The setting asks for { $wanted } percent, with a tolerance of { $tolerance } points
check-score-min-gap = controls { $first } and { $second } of score course { $course } stand { $distance } m apart; the score settings ask for at least { $gap } m
check-score-high-gap = the high-valued controls { $first } and { $second } of score course { $course } stand { $distance } m apart; the score settings ask for at least { $gap } m
check-audit-repeated-control = course { $course } visits control { $code } twice in a row
check-audit-score-repeated-control = score course { $course } lists these codes more than once: { $codes }
check-audit-reversed-leg = course { $there } runs from control { $first } to control { $second }, and course { $back } runs the other way
check-audit-unused-control = { $kind ->
    [crossing] crossing point
    [exchange] map exchange
    [issue] map issue point
   *[control] control
} { $code } is on no course
check-audit-empty-column-d = column D of the description of control { $code } is empty
check-audit-empty-column-e = column E of the description of control { $code } is empty, but column F or G needs a second feature
check-audit-missing-climb = course { $course } has no climb
check-audit-missing-punch-pattern = control { $code } has no punch pattern
check-audit-closeness = controls { $first } and { $second } have the same feature in column D ({ $symbol }) and are { $metres } m apart, within { $limit } m
check-source-claude = proposal of freemapper-courseplan
check-source-user = decision of the project owner

## Command line

cli-error-prefix = error
cli-error-unknown-lang = unknown language { $value }; available: { $available }

cli-info-title = title: { $value }
cli-info-date = date: { $value }
cli-info-organizer = organizer: { $value }
cli-info-map = map: { $value }
cli-info-map-kind = map kind: { $value }
cli-info-controls = controls: { $count }, crossing points: { $crossings }
cli-info-courses = courses: { $total } (individual { $individual }, team { $team }, relay { $relay }, score { $score })
cli-info-classes = classes: { $count }

cli-about = Set orienteering courses on an OOM map
cli-help-init = Start an event from a map and write its project file
cli-help-info = Print the title, map, controls, courses and classes of a project file
cli-arg-init-map = The OOM map (sprint or schoolyard)
cli-arg-init-project = Where to write the project file [default: <map folder>/<map name>.courseplan.toml]
cli-arg-init-title = Event title [default: `title` in freemapper.toml next to the map, else the map name]
cli-arg-info-project = The project file
cli-arg-info-json = Print the answer as JSON, the same as the MCP tool event_info gives
cli-arg-check-json = Print the answer as JSON, the same as the MCP tool check gives; the exit code stays 1 when a finding is an error
cli-arg-init-json = Print the answer as JSON, the same as the MCP tool init_event gives; with --ppen it also has the controls, courses and notes of the import
cli-arg-import-json = Print the answer as JSON, the same as the MCP tool import_ppen gives
cli-arg-export-json = Print the answer as JSON, the same as the MCP tool of the format gives; takes one format at a time
cli-arg-print-json = Print the answer as JSON, the same as the MCP tool print_courses gives
cli-arg-update-json = With --check, print the result as JSON: message with the text of the MCP tool check_update, and update_available
cli-arg-lang = Language of messages and help, for example de or en [default: FREEMAPPER_LANG, else the system locale, else en]
cli-arg-help = Print help
cli-arg-version = Print version

cli-heading-usage = Usage:
cli-heading-commands = Commands:
cli-heading-options = Options:
cli-heading-arguments = Arguments:
cli-help-help = Show the help of a command
cli-arg-help-command = The command to show the help of, with its subcommands, for example control add
cli-parse-hint = For more information, try '--help'.
cli-parse-unknown-argument = unexpected argument { $arg }
cli-parse-missing-required = missing required argument: { $args }
cli-parse-invalid-value = invalid value { $value } for { $arg }
cli-parse-invalid-value-choices = invalid value { $value } for { $arg }; possible values: { $values }
cli-help-possible-values = possible values
cli-parse-invalid-subcommand = unknown command { $value }
cli-parse-missing-subcommand = a command is required
cli-parse-too-many-values = unexpected value { $value } for { $arg }
cli-parse-argument-conflict = { $arg } cannot be used together with { $other }

## Edit commands

cli-edit-control-added = added control { $code } at { $x },{ $y }
cli-edit-crossing-point-added = added crossing point { $code } at { $x },{ $y }
cli-edit-control-moved = moved control { $code } to { $x },{ $y }
cli-edit-control-moved-split = course { $name }: control { $from } stays where it was for the other courses; this course now visits the new control { $code } at { $x },{ $y }
cli-edit-control-code-changed = changed the code of control { $from } to { $to }
cli-edit-control-code-swapped = swapped the codes of control { $from } and control { $to }
cli-edit-code-warning-too-long = warning: the code { $code } has more than 3 characters
cli-edit-code-warning-leading-zero = warning: the code { $code } starts with 0
cli-edit-code-warning-invertible = warning: the code { $code } reads as another number when the flag is turned upside down
cli-arg-control-code-swap = Exchange the codes when another control has the new code
cli-arg-control-code-json = Print the answer of the MCP tool as JSON
cli-arg-control-add-json = Print the answer of the MCP tool as JSON
cli-edit-control-code-unchanged = the code of control { $from } stays { $to }; nothing changed
cli-edit-control-removed = removed control { $code }
cli-edit-prune-none = No control is unused; nothing removed
cli-edit-pruned = removed the unused controls { $codes }
cli-edit-prune-would = would remove the unused controls { $codes }
cli-edit-renumber-none = The controls already have these codes; nothing changed
cli-edit-renumbered = renumbered the controls:
cli-edit-renumber-would = would renumber the controls:
cli-edit-renumber-change = { $from } becomes { $to }
cli-edit-control-removed-from = removed control { $code } and its visits in { $courses }
cli-edit-control-described = description of control { $code }: { $columns }
cli-edit-number-set = control { $code } number: direction { $direction } degrees, gap { $gap } mm
cli-edit-number-cleared = control { $code } number placement cleared
cli-edit-special-added-at = added { $kind } { $id } at { $x },{ $y }
cli-edit-special-added-points = { $count ->
    [one] added { $kind } { $id } with 1 point
   *[other] added { $kind } { $id } with { $count } points
}
cli-edit-special-removed = removed special object { $id }
cli-edit-special-courses = special object { $id } now belongs to { $courses }
cli-edit-special-all-courses = special object { $id } now applies to all courses
cli-edit-no-course-names = give at least one course name, or --all for all courses
cli-edit-class-added = added class { $name }
cli-edit-class-removed = removed class { $name }
cli-edit-class-set = changed class { $name }
cli-edit-bad-point = { $value } is not a point; write X,Y in map millimetres with a dot as decimal separator, for example 12.5,-30
cli-edit-bad-number = { $value } is not a number; use a dot as decimal separator, for example 0.5
cli-edit-bad-count = { $value } is not a whole number
cli-edit-bad-gap = { $value } is not a usable gap; give more than 0 and at most { $max } print millimetres
cli-edit-kind-needs-at = a { $kind } is a single point; give --at X,Y and no --point
cli-edit-kind-needs-points = a { $kind } is drawn through points; give --point X,Y (once per point) and no --at
cli-edit-no-courses-for-kind = a { $kind } applies to every course; leave out --courses
cli-edit-text-needs-text = a { $kind } needs its text; give --text TEXT
cli-edit-text-only-for-text = --text and --size-mm belong to the kind text only, not to a { $kind }
cli-edit-special-text-set = special object { $id }: text "{ $text }", size { $size } mm

word-empty = none
word-f-text = F text
word-special-start = start
word-special-finish = finish
word-special-marked-route = marked route
word-special-out-of-bounds = out-of-bounds area
word-special-forbidden-route = forbidden route
word-special-dangerous-area = dangerous area
word-special-first-aid = first aid post
word-special-water = water point
word-special-boundary = boundary
word-special-line = line
word-special-white-out = white-out
word-special-text = text
word-special-registration-mark = registration mark
word-special-optional-crossing = optional crossing point
word-special-temporary-construction = temporary construction
word-special-image = image
word-special-rectangle = rectangle
word-special-ellipse = ellipse
word-special-descriptions = description box
cli-edit-special-text-style-set = special object { $id }: look of the text changed
cli-edit-special-line-style-set = special object { $id }: look of the line changed
cli-edit-kind-needs-corners = a { $kind } sits in a box; give --from X,Y and --to X,Y and no --at or --point
cli-edit-corners-only-for-boxes = --from and --to belong to the kinds image, descriptions, rectangle and ellipse, not to { $kind }
cli-edit-image-needs-file = an { $kind } needs its file; give --file FILE
cli-edit-file-only-for-image = --file belongs to the kind image, not to { $kind }
cli-edit-turn-only-for-optional-crossing = --orientation and --stretch belong to the kind optional-crossing, not to { $kind }
cli-edit-columns-only-for-descriptions = --columns belongs to the kind descriptions, not to { $kind }
cli-edit-corner-radius-only-for-rectangle = --corner-radius belongs to the kind rectangle, not to { $kind }

cli-help-control = Add, move, describe, number and remove controls
cli-help-special = Add, assign, style and remove special objects (start, finish, marked routes, areas, first aid, water, texts, lines, images)
cli-help-class = Add, change and remove classes
cli-help-control-add = Add a control
cli-help-control-move = Move a control
cli-help-control-code = Change the code of a control
cli-help-control-remove = Remove a control and its visits in individual courses
cli-help-control-prune = Remove the controls that no course uses
cli-help-control-renumber = Number the controls automatically, in the order the individual courses visit them
cli-help-control-describe = Set the description symbols of a control
cli-help-control-number = Set or clear where the number of a control is drawn
cli-help-special-add = Add a special object
cli-help-special-remove = Remove a special object
cli-help-special-courses = Set the courses a special object belongs to
cli-help-class-add = Add a class
cli-help-class-remove = Remove a class and its name from every course
cli-help-class-set = Change the rule category or the expected number of starters of a class. Give at least one option

cli-arg-edit-code = Code of the control
cli-arg-control-add-at = Where the control goes: X,Y in map millimetres
cli-arg-control-add-code = Code of the new control [default: the lowest free number from 31]
cli-arg-control-add-crossing-point = Add a crossing point, which gets no number
cli-arg-control-move-at = The new place: X,Y in map millimetres
cli-arg-control-move-course = Move the control only for this individual course; other courses that visit it keep it where it was
cli-arg-control-move-new-code = Code of the new control when the move splits one [default: the lowest free number from 31 up]
cli-arg-control-move-json = Print the answer of the MCP tool as JSON
cli-arg-control-prune-dry-run = List the controls that would be removed and change nothing
cli-arg-control-prune-json = Print the answer of the MCP tool as JSON
cli-arg-control-renumber-first = The first code [default: 31]
cli-arg-control-renumber-keep-invertible = Also use codes that read as another number when turned (6, 9, 68 and so on); without this they are skipped
cli-arg-control-renumber-dry-run = List the changes and change nothing
cli-arg-control-renumber-json = Print the answer of the MCP tool as JSON
cli-arg-control-code-from = The current code
cli-arg-control-code-to = The new code; a control that has it is refused unless --swap
cli-arg-course-rename-from = The current name
cli-arg-course-rename-to = The new name, which no other course has
cli-arg-course-duplicate-from = The course to copy
cli-arg-course-duplicate-to = The name of the copy, which no other course has
cli-arg-course-duplicate-json = Print the answer of the MCP tool as JSON
cli-arg-course-controls-json = Print the answer of the MCP tool as JSON
cli-arg-course-rename-json = Print the answer of the MCP tool as JSON
cli-arg-course-remove-json = Print the answer of the MCP tool as JSON
cli-arg-course-leg-json = Print the answer of the MCP tool as JSON
cli-arg-course-gap-json = Print the answer of the MCP tool as JSON
cli-arg-course-number-json = Print the answer of the MCP tool as JSON
cli-arg-course-numbers-json = Print the answer of the MCP tool as JSON
cli-arg-finding-accept-json = Print the answer of the MCP tool as JSON
cli-arg-finding-remove-json = Print the answer of the MCP tool as JSON
cli-arg-event-profile-json = Print the answer of the MCP tool as JSON
cli-arg-event-start-window-json = Print the answer of the MCP tool as JSON
cli-arg-event-set-json = Print the answer of the MCP tool as JSON
cli-arg-control-describe-c = Column C symbol (IOF symbol id)
cli-arg-control-describe-d = Column D symbol (IOF symbol id)
cli-arg-control-describe-e = Column E symbol (IOF symbol id)
cli-arg-control-describe-f = Column F symbol (IOF symbol id)
cli-arg-control-describe-g = Column G symbol (IOF symbol id)
cli-arg-control-describe-h = Column H symbol (IOF symbol id)
cli-arg-control-describe-f-text = Text for column F, after the symbol of that column (at most 200 characters, no line breaks)
cli-arg-control-describe-clear-f-text = Remove the text of column F
cli-arg-control-describe-clear = Empty all columns first; columns given in the same call are set afterwards
cli-arg-control-number-direction = Degrees, 0 = east, counter-clockwise; any value is brought into 0 to 360
cli-arg-control-number-gap = Gap between circle line and number in print millimetres, more than 0 and at most 10
cli-arg-control-number-clear = Go back to the default placement
cli-arg-special-add-kind = What the object is
cli-arg-special-add-id = Id of the object, unique among special objects [default: the next free one of its kind]
cli-arg-special-add-at = Place of a single-point kind (start, finish, first aid, water, text, registration mark, optional crossing): X,Y in map millimetres
cli-arg-special-add-point = A point of a line or area kind: X,Y in map millimetres; repeat the option for each point, in order
cli-arg-special-add-courses = Limit the object to these courses, separated by commas [default: all courses]
cli-arg-special-add-text = The text of a text object; required for the kind text, not allowed for the others
cli-arg-special-add-size-mm = Font height of a text object on the printed page, 1 to 50 millimetres [default: 3]
cli-arg-special-add-from = One corner of an image, a description box, a rectangle or an ellipse: X,Y in map millimetres
cli-arg-special-add-to = The opposite corner of an image, a description box, a rectangle or an ellipse: X,Y in map millimetres
cli-arg-special-add-file = The image file of an image: PNG, JPEG, GIF or BMP, at most 6 MiB; its data goes into the project file
cli-arg-special-add-orientation = Angle of an optional crossing point in degrees, added to its drawing direction [default: 0]
cli-arg-special-add-stretch = Stretch of an optional crossing point [default: 1]
cli-arg-special-add-columns = Number of columns of a description box [default: Purple Pen's own]
cli-arg-special-add-corner-radius = Radius of the rounded corners of a rectangle, 0 to 50 millimetres [default: 0, square corners]
cli-help-special-text-style = Change the look of a text special object: font, weight, box and colour. Give at least one option
cli-arg-special-text-style-id = Id of the text object
cli-arg-special-text-style-font = Font name, for example Arial
cli-arg-special-text-style-bold = Bold, true or false
cli-arg-special-text-style-italic = Italic, true or false
cli-arg-special-text-style-auto-size = The size is the height of the box, not of the font, true or false
cli-arg-special-text-style-box-width-mm = Width of the box in map millimetres at print scale; needs a height too
cli-arg-special-text-style-box-height-mm = Height of the box in map millimetres at print scale; needs a width too
cli-arg-special-text-style-no-box = Remove the box
cli-arg-special-text-style-color = Colour: black, purple, lower_purple or cmyk:C,M,Y,K with four numbers from 0 to 1
cli-arg-special-text-style-no-color = Back to the colour Purple Pen picks
cli-help-special-line-style = Change the look of a line, rectangle or ellipse special object: kind, colour and width. Give at least one option
cli-arg-special-line-style-id = Id of the line, rectangle or ellipse
cli-arg-special-line-style-kind = How the line is drawn
cli-arg-special-line-style-color = Colour: black, purple, lower_purple or cmyk:C,M,Y,K with four numbers from 0 to 1
cli-arg-special-line-style-width-mm = Line width in millimetres at print scale
cli-arg-special-line-style-gap-mm = Gap between the two lines of a double line or between the dashes, in millimetres
cli-arg-special-line-style-dash-mm = Length of a dash in millimetres
cli-arg-special-line-style-corner-radius = Radius of the rounded corners of a rectangle in millimetres, 0 to 50
cli-arg-special-line-style-no-appearance = Remove the look of its own; Purple Pen draws its default
cli-help-special-text = Change the text or the size of a text special object
cli-arg-special-text-id = Id of the text object
cli-arg-special-text-text = The new text, at most 200 characters; a line break is allowed
cli-arg-special-text-size-mm = The new font height on the printed page, 1 to 50 millimetres
cli-arg-special-remove-id = Id of the special object
cli-arg-special-courses-id = Id of the special object; not a start or finish
cli-arg-special-courses-courses = The courses, separated by commas
cli-arg-special-courses-all = Let the object apply to all courses
cli-arg-class-add-name = Name of the class
cli-arg-class-add-rule-category = Rule category of the class
cli-arg-class-add-starters = Expected number of starters
cli-arg-class-remove-name = Name of the class
cli-arg-class-set-name = Name of the class
cli-arg-class-set-rule-category = The rule category, such as H21 or D-14; the table checks use it
cli-arg-class-set-no-rule-category = Remove the rule category
cli-arg-class-set-starters = Expected number of starters; the start capacity check uses it
cli-arg-class-set-no-starters = Remove the expected number of starters

## Course commands

cli-info-course = course { $name }: { $controls ->
    [one] 1 control
   *[other] { $controls } controls
}, { $km } km, climb { $climb } m
cli-info-course-override = course { $name }: { $controls ->
    [one] 1 control
   *[other] { $controls } controls
}, { $km } km (measured { $measured } km), climb { $climb } m
cli-info-course-title = secondary title: { $title }
cli-info-course-first-number = first control number: { $first }
cli-info-course-load = load: { $load }
cli-info-course-hidden = hidden from reports
cli-info-course-score = score course { $name }: { $controls ->
    [one] 1 control
   *[other] { $controls } controls
}, { $points } points, time limit { $limit } minutes
cli-info-course-unmeasured = course { $name }: { $kind }, length not supported yet
word-decimal-point = .
word-taped = taped
word-not-taped = not taped
word-yes = yes
word-place-event = the event as a whole
word-place-course = a course
word-place-control = one control
word-place-controls = two or more controls
word-place-leg = a leg
word-place-legs = two or more legs of one course
word-or = or
word-and = and
cli-edit-course-added = added course { $name }
cli-edit-course-removed = removed course { $name }
cli-edit-course-renamed = renamed course { $from } to { $to }
cli-edit-course-duplicated = copied course { $from } to { $to }
cli-edit-course-unchanged = course { $from } keeps its name; nothing changed
cli-edit-course-controls = course { $name } now visits { $codes }
cli-edit-course-set = changed course { $name }
cli-edit-course-numbers = { $count ->
    [one] placed 1 control number on course { $name }
   *[other] placed { $count } control numbers on course { $name }
}
cli-edit-course-numbers-none = placed no control numbers on course { $name }, because every control has its number already; --overwrite places the course numbers again
cli-edit-course-leg-start = set the leg from the start of course { $name }: bends { $bends }, { $taped }
cli-edit-course-leg-after = set the leg after position { $index } of course { $name }: bends { $bends }, { $taped }
cli-edit-leg-flagged = { $kind ->
    [beginning] flagged from the start of the leg to bend { $bend }
    [end] flagged from bend { $bend } to the end of the leg
   *[middle] flagged in the middle, at bend { $bend }
}
cli-edit-leg-flag-removed = course { $name }: removed the partial flagging, because its bend is not among the new bends
cli-edit-course-number-set = course { $name }, position { $index }: number at direction { $direction } degrees, gap { $gap } mm
cli-edit-course-number-cleared = course { $name }, position { $index }: number placement cleared
cli-edit-leg-cleared = course { $name }: cleared the bends, flagging and gaps of the leg after position { $index }, which now runs to another stop
cli-edit-acceptance-dropped = course { $name }: dropped the accepted finding on the leg { $from } to { $to }, which no longer exists
cli-edit-start-leg-cleared = course { $name }: cleared the bends, flagging and gaps of the leg from the start, which now runs to another stop

cli-help-course = Add, change, number and remove individual and score courses
cli-help-course-add = Add an individual or a score course
cli-help-course-controls = Replace the controls of a course
cli-help-course-remove = Remove a course and its name from the special objects
cli-help-course-rename = Rename a course
cli-help-course-duplicate = Copy a course under a new name
cli-help-course-leg = Set the bends and the flagging of one leg
cli-help-course-set = Change classes, climb, print scale and course data of a course
cli-help-course-number = Set or clear the number placement of one control in a course; it wins over the central and the automatic placement
cli-help-course-numbers = Place the control numbers of a course behind the circle as seen from the incoming leg, clear of legs, circles and point and line symbols of the map. Runs only when called, so call it again after changing legs; central and course numbers stay. The number moves outward up to the maximum gap of the rule profile before it turns away from the preferred direction

cli-arg-edit-course = Name of the course
cli-arg-course-add-start = Id of the start special object
cli-arg-course-add-finish = Id of the finish special object
cli-arg-course-add-controls = Codes of the controls in running order, separated by commas; a crossing point counts as a position [default: none]
cli-arg-course-add-classes = Classes that run the course, separated by commas
cli-arg-course-add-climb = Climb in metres
cli-arg-course-add-print-scale = Planned print scale, for example 3000 for 1:3000
cli-arg-course-controls-codes = Codes in running order, separated by commas. The n-th visit of a code keeps the number placement of the n-th visit before; its leg keeps bends, flagging and gaps only if it still runs to the same next stop
cli-arg-course-leg-from-start = Edit the leg from the start to the first control
cli-arg-course-leg-after = Edit the leg after this position, counted from 1 as on the map; crossing points count as positions
cli-arg-course-leg-bend = A bend of the leg: X,Y in map millimetres; repeat the option for each bend, in order. Without any --bend the leg loses its bends
cli-arg-course-leg-taped = Mark the whole leg as a marked route. Without --taped a whole-leg mark is cleared; a partial flagging stays while its bend is still given (--no-flag removes it too)
cli-arg-course-leg-flag = Flag only part of the leg: beginning (from its start to the bend), end (from the bend to its end) or middle (at the bend). Needs --flag-bend
cli-arg-course-leg-flag-bend = The bend that --flag refers to, counted from 1 among the --bend options
cli-arg-course-leg-no-flag = Remove every flagging of the leg, a partial one too
cli-arg-course-set-classes = Classes that run the course, separated by commas
cli-arg-course-set-climb = Climb in metres
cli-arg-course-set-no-climb = Remove the climb
cli-arg-course-set-print-scale = Planned print scale, for example 3000 for 1:3000
cli-arg-course-set-no-print-scale = Remove the planned print scale
cli-arg-course-set-secondary-title = Second title line of the control description, at most 200 characters; | starts a new line (at most 4 lines)
cli-arg-course-set-no-secondary-title = Remove the secondary title
cli-arg-course-set-length = Length to announce in metres, 1 to 200000, instead of the measured one; check keeps using the measured length. Not for score courses
cli-arg-course-set-no-length = Remove the length override, so the measured length is announced again
cli-arg-course-set-load = Number of runners expected on the course, 0 to 100000
cli-arg-course-set-no-load = Remove the load
cli-arg-course-set-hide-from-reports = Leave the course out of reports; it is still checked, exported and printed
cli-arg-course-set-show-in-reports = Show the course in reports again
cli-arg-course-set-first-number = Number of the first control, 1 to 9999; the others count up from it. Not for score courses
cli-arg-course-set-json = Print the answer as JSON, the same as the MCP tool gives
cli-arg-course-number-after = Position of the control in the course, counted from 1 as on the map; crossing points count as positions
cli-arg-course-number-direction = Degrees, 0 = east, counter-clockwise; any value is brought into 0 to 360
cli-arg-course-number-gap = Gap between circle line and number in print millimetres, more than 0 and at most 10
cli-arg-course-number-clear = Remove the placement of the course, so the central or the automatic placement applies again
cli-arg-course-numbers-overwrite = Also replace course numbers placed before; controls with a central number keep it [default: keep them]

## Check commands

cli-help-check = Check the individual courses against the rule profile and its overlays
cli-help-check-exit-codes =
    Exit code 0: no finding of severity error; accepted findings do not count.
    Exit code 1: at least one error finding, or the check was refused, for example because the project file or the map cannot be read.
    Exit code 2: wrong call, for example an unknown option.
cli-arg-check-all = Also list the accepted findings with their notes, the acceptances that match no finding, the skipped rules with the reason, and under each finding the note of its rule
cli-check-group-event = event:
cli-check-group-course = course { $course }:
cli-check-group-print = print:
check-print-layout-scale = { $course } prints at 1:{ $scale }, but the layout of freemapper-print has no sheet for that scale; print --reset-layout --yes builds the layout anew
cli-check-heading-accepted = accepted:
cli-check-heading-skipped = skipped:
cli-check-heading-unmatched = not matched:
cli-check-unmatched-hint = these acceptances match no finding; finding remove removes one that is no longer needed
cli-check-note = note: { $note }
cli-check-rule-note = about the rule: { $note }
cli-check-summary = { $errors ->
        [one] 1 error
       *[other] { $errors } errors
    }, { $warnings ->
        [one] 1 warning
       *[other] { $warnings } warnings
    }, { $hints ->
        [one] 1 hint
       *[other] { $hints } hints
    }; { $accepted } accepted, { $unmatched ->
        [0] {""}
       *[other] { $unmatched } not matched,{" "}
    }{ $skipped } skipped
cli-check-show-all = check --all also lists the accepted findings, the acceptances that match no finding and the skipped rules
cli-info-rule-profile = rule profile: { $value }
cli-info-rule-profile-overlays = rule profile: { $value }, { $count ->
        [one] overlay
       *[other] overlays
    }: { $list }

cli-help-finding = Accept findings as intended exceptions, or let check report them again
cli-help-finding-accept = Accept a finding as an intended exception, with a note. Name its place as check shows it: --controls, --leg or --course, or none of them for a finding of the whole event. Accepting the same finding again replaces the note
cli-help-finding-remove = Remove an accepted finding, so check reports it again. Name it as when it was accepted
cli-arg-finding-accept-rule = Id of the rule as check shows it, for example wkb2026.distance.min
cli-arg-finding-accept-controls = The controls of the finding, separated by commas
cli-arg-finding-accept-leg = The leg of the finding as COURSE:N, the leg that leaves position N of the course: positions count the controls of the course from 1, crossing points included, and 0 is the start. N is not the control number on the map; check names the leg by its ends, for example 36–37. Repeat it for a finding at two legs: --leg A:2 --leg A:5
cli-arg-finding-accept-course = The course of a finding about a whole course
cli-arg-finding-accept-note = Why the exception is intended
cli-arg-finding-remove-rule = Id of the rule as check shows it, for example wkb2026.distance.min
cli-arg-finding-remove-controls = The controls of the finding, separated by commas
cli-arg-finding-remove-leg = The leg of the finding as COURSE:N, the leg that leaves position N of the course: positions count the controls of the course from 1, crossing points included, and 0 is the start. N is not the control number on the map; check names the leg by its ends, for example 36–37. Repeat it for a finding at two legs: --leg A:2 --leg A:5. The exception for the leg as it runs now is removed first; without one, those at this position whose leg has changed since
cli-arg-finding-remove-course = The course of a finding about a whole course
cli-finding-bad-leg = { $value } is not a leg; write COURSE:N, for example A:3, where N is a position in the course and 0 is the start
cli-finding-at = at { $location }
cli-finding-at-event = at the event
cli-finding-accepted = accepted finding { $rule } { $location }
cli-finding-note-replaced = replaced the note of accepted finding { $rule } { $location }
cli-finding-removed = removed accepted finding { $rule } { $location }

cli-help-event = Settings of the whole event: rule profile, start window, date and organizer
cli-help-event-profile = Set the base rule profile and its overlays. The profiles are loaded first, and an unknown one is refused with the list of available profiles. Without --overlay the event has no overlays
cli-arg-event-profile-base = The base rule profile, for example wkb-2026
cli-arg-event-profile-overlay = An overlay on the base profile, for example nor-bb-2021; repeat it for more, they apply in this order
cli-help-event-start-window = Set the start window, the minutes from the first to the last start, or remove it with --none. The start capacity check divides the expected starters by it
cli-help-event-set = Set or remove the date and the organizer of the event. Both go into the IOF XML export and are written only when set
cli-arg-event-set-date = Date of the event as YYYY-MM-DD
cli-arg-event-set-organizer = Name of the organizer
cli-arg-event-set-no-date = Remove the date
cli-arg-event-set-no-organizer = Remove the organizer
cli-arg-event-start-window-minutes = Minutes from the first to the last start, at least 1
cli-event-profile-set = set rule profile { $value }
cli-event-start-window-set = set the start window to { $minutes ->
        [one] 1 minute
       *[other] { $minutes } minutes
    }
cli-event-profile-set-overlays = set rule profile { $value } with { $count ->
        [one] overlay
       *[other] overlays
    } { $list }

## Export commands

cli-help-export = Write the courses to a file for other programs
cli-arg-export-project = The project file
cli-arg-export-iof-xml = Write the individual and score courses as IOF XML 3.0 CourseData for result software such as OE; an existing file is replaced
export-iof-xml-written = { $count ->
    [one] wrote 1 course to { $path }
   *[other] wrote { $count } courses to { $path }
}
export-iof-xml-skipped = left out { $course }: { $kind } courses are not exported to IOF XML
export-iof-xml-no-geo = the map has no usable georeferencing, so the controls carry no latitude and longitude, only map positions
export-nothing-to-do = nothing to export; name a format, for example --iof-xml FILE, --ppen FILE or --csv FILE with --course NAME
export-json-one-target = --json takes one format at a time; run export once for each file
error-export-iof-xml-character = cannot export: a text of the event holds the character { $point }, which XML does not allow
error-export-iof-xml-course = cannot export course { $course }: { $source }
error-export-overwrites-input = { $path } is the project file or its map, and the export would overwrite it; name another file
cli-arg-export-ppen = Write the individual and score courses into a Purple Pen event. The export changes an existing file in place and keeps everything the project did not change. It creates a missing file and, if the project has no sources.ppen yet, links the project to it. The project's Purple Pen ids count only for the linked file
cli-arg-export-new = With --ppen, write the file from scratch and replace the existing one; a project without sources.ppen is linked to it
export-ppen-written = { $count ->
    [one] wrote 1 course to the new Purple Pen event { $path }
   *[other] wrote { $count } courses to the new Purple Pen event { $path }
}
export-ppen-patched = { $count ->
    [one] wrote 1 course into the Purple Pen event { $path }
   *[other] wrote { $count } courses into the Purple Pen event { $path }
}
export-ppen-note-line = note: { $note }
export-ppen-ids-stored = { $count ->
    [one] stored a Purple Pen id for 1 object of the project that had none
   *[other] stored a Purple Pen id for { $count } objects of the project that had none
}
export-ppen-note-course-skipped = left out { $course }: { $kind } courses are not exported to Purple Pen
export-ppen-note-score-details-not-stored = { $course }: Purple Pen has no place for the time limit, penalty and mandatory links of a score course; they stay in the project only
export-ppen-note-text-box-estimated = text { $id } is new and has no box yet; the box is estimated from its text and size, and Purple Pen may fit it again
export-ppen-note-special-skipped = special object { $id } is left out: { $why }
export-ppen-note-symbol-without-id = control { $control }, column { $column }: symbol { $id } has no Purple Pen counterpart and is left out
export-ppen-note-symbol-not-in-standard = control { $control }, column { $column }: symbol { $id } is not in the file's { $standard } description standard and is left out
export-ppen-note-symbol-wrong-column = control { $control }, column { $column }: Purple Pen does not offer symbol { $id } in this column, so it is left out
export-ppen-note-symbol-variant-chosen = control { $control }, column { $column }: Purple Pen has several symbols for { $id }; the file gets { $written }
export-ppen-note-column-text-dropped = control { $control }: Purple Pen has no field for the text of column F on a crossing point or a finish, so the text is left out
export-ppen-note-sheet-text-adopted = { $owner }: the { $what } was taken over from the Purple Pen file, which has it, so that writing the project does not delete it
word-adopted-text = text
word-adopted-line-before = line before
word-adopted-line-after = line after
word-adopted-standard = description standard
word-adopted-language = description language
word-adopted-symbol-text = custom symbol text
export-ppen-note-code-not-stored = the code "{ $code }" has blanks at an end, and reading the event again drops them, so the control comes back under another code
export-ppen-note-flagging-implied = course { $course }, leg { $from } to { $to }: Purple Pen flags this leg by itself, although the project does not mark it
export-ppen-note-partial-flagging-dropped = course { $course }, leg { $from } to { $to }: the bends changed and the flagging no longer starts or stops at a bend, so the partial flagging is dropped
export-ppen-kept-control = control { $code } (Purple Pen id { $id }) is in the file but not in the project; the export keeps it, because it never deletes
export-ppen-kept-course = course { $name } (Purple Pen id { $id }) is in the file but not in the project; the export keeps it, because it never deletes
export-ppen-kept-special = special object of kind { $kind } (Purple Pen id { $id }) is in the file but not in the project; the export keeps it, because it never deletes
error-export-ppen-base = the existing Purple Pen event { $path } cannot be patched: { $source }
error-export-ppen-unknown-version = the Purple Pen event comes from a version this program does not know ({ $version }); nothing was written
error-export-ppen-unsupported = the courses cannot be written to a Purple Pen event: { $what }
error-export-ppen-invalid = the courses give an invalid Purple Pen event: { $what }
error-export-ppen-shared-leg = courses { $first } and { $second } draw the leg { $from } to { $to } differently, and Purple Pen keeps one leg per pair of controls
error-export-ppen-shared-circle-gaps = courses { $first } and { $second } give control { $control } different circle gaps at 1:{ $scale }
error-export-ppen-limit = too large for a Purple Pen event: { $what }
error-export-ppen-circle-gap-limit = too large for a Purple Pen event: the courses would copy more than { $limit } circle gaps from the existing file
error-export-ppen-fork = the forks and loops of course { $course } cannot be written: { $source }
error-fork-broken = the branches do not form forks and loops that Purple Pen can walk: every branch must run from its start to the join, and no stop may be used twice
error-fork-too-many-branches = the course has more than { $max } branches
error-fork-too-deep = forks and loops are nested deeper than { $max } levels
error-fork-unverified = { $shape } is refused, because no Purple Pen sample confirms its letters
error-fork-score = a score course cannot have forks or loops
error-fork-too-large = the course is too large to write together with the others
error-fork-control = a control of the course is not defined or has no position
fork-shape-loop-in-loop-body = a loop inside the body of a loop
fork-shape-two-forks-in-loop-body = two forks one after the other in one loop body
fork-shape-split-in-fork-in-loop-body = a fork or loop inside a fork inside a loop body
fork-shape-deep-nesting = nesting deeper than the Purple Pen samples show
fork-shape-loop-at-end = a loop at the end of the course
fork-shape-loop-at-start = a loop at the start of the course
fork-shape-other = this shape
error-export-ppen-ids-not-stored = wrote { $path }, but the project could not be saved, so it lacks the Purple Pen ids of that file: { $source }
error-export-same-target = --iof-xml and --ppen name the same file { $path }; name two different files
export-ppen-linked = sources.ppen now names { $path }
word-export-why-marked-route = Purple Pen has no marked route object; the flagging belongs to the legs
word-export-why-forbidden-route-with-several-points = Purple Pen draws a forbidden route only as a single cross
word-export-why-no-course-left = it belongs only to courses that were left out

## Purple Pen import (init --ppen, import --ppen)

cli-help-import = Take over the controls and courses of a Purple Pen event (.ppen)
cli-arg-import-project = The project file
cli-arg-import-ppen = The Purple Pen event to import; it must be drawn for the project's map
cli-arg-import-replace = Replace the controls, courses and special objects the project already has; classes and accepted findings stay
cli-arg-init-ppen = Start from a Purple Pen event (.ppen) drawn for this map
import-ppen-done = { $controls ->
    [one] imported 1 control
   *[other] imported { $controls } controls
} and { $courses ->
    [one] 1 course
   *[other] { $courses } courses
} from { $path }
import-ppen-note-line = note: { $note }
import-ppen-needs-replace = { $path } already has controls, courses or special objects; run again with --replace to swap them for the content of the Purple Pen event
error-import-ppen-read = cannot read { $path }: { $source }
error-ppen-not-a-file = { $path } is not a file
error-ppen-too-large = { $path } is larger than { $limit } MB, the limit for a Purple Pen event
error-import-ppen-scale-mismatch = the Purple Pen event is drawn for 1:{ $file } and the map is 1:{ $map }; export the courses for the map's scale
error-import-ppen-map-scale-unknown = the Purple Pen event is drawn for 1:{ $file }, and the map states no scale; set the scale in the map file
error-import-ppen-outside-map = only { $inside } of { $total } controls lie on the map; the event belongs to another map
error-import-ppen-invalid = the Purple Pen event cannot be read: { $source }
error-import-ppen-fit = the Purple Pen event does not fit the map: { $source }
mcp-error-not-ppen = { $path } is not a Purple Pen event; these files end in .ppen
mcp-error-ppen-symlink = The link sources.ppen of the project names { $path }, which is a symbolic link. The server does not follow symbolic links.
mcp-error-sync-ppen-invalid = The Purple Pen file { $path } cannot be synced. It is not a readable Purple Pen event, or it does not fit the project's map. Open it in Purple Pen to check it.
mcp-error-sync-invalid = The merged project would not be valid, so nothing was written. Run the sync on the command line to see the details.
import-ppen-note-unknown-element = not known and left out: { $what }
import-ppen-note-skipped = course { $course } is left out: { $why }
import-ppen-note-gaps-limited = course { $course }: a circle or a leg had more than { $limit } gaps; the rest are left out
import-ppen-note-unmapped-symbol = control { $control }, column { $column }: symbol { $id } does not exist in the 2024 standard and is left out
import-ppen-note-number-into-circle = control { $control }: the number touches the circle or reaches into it; the editors want a gap above 0, so the placement is kept as the file has it
import-ppen-note-fit-scale-unchecked = the event states no map scale, so it was not compared with the map's
import-ppen-note-fit-orientation-assumed = the positions fit the map with y up and with y down; y up was used, so check the positions
import-ppen-note-fit-axis-against-format = the y axis in the project goes against the file format; the sheet may print mirrored
import-ppen-note-fit-other = the fit to the map reported something that has no text in this program
export-ppen-note-course-data-adopted = course { $course }: taken over from the Purple Pen file into the project: { $field }
export-ppen-note-description-adopted = control, start or finish { $control }: taken over from the Purple Pen file into the project: { $field }
export-ppen-note-description-removed = control, start or finish { $control }: the project lacks what the Purple Pen file has there ({ $field }), so writing the file removes it
export-ppen-note-map-issue-not-written = course { $course }: map issue point { $control } is not written, because only a Purple Pen file that already has the point can hold it; the leg runs past it
export-ppen-note-leg-gaps-dropped = course { $course }, leg { $from } to { $to }: the bends differ from the Purple Pen file, so the gaps the file has on this leg are dropped
export-ppen-note-circle-gaps-removed = course { $course }: the project does not have the circle gaps the Purple Pen file has at { $control }, so writing the file removes them
export-ppen-note-leg-gaps-removed = course { $course }, leg { $from } to { $to }: the project does not have the gaps the Purple Pen file has on this leg, so writing the file removes them
export-ppen-note-linked-file-not-read = the linked Purple Pen file could not be read, so the new file replaces it and nothing was taken over from it
import-ppen-note-course-value-dropped = course { $course }: the { $field } in the event is outside what a project can hold and is left out
import-ppen-note-score-details-assumed = score course { $course }: a Purple Pen event holds no time limit, penalty or mandatory links, so the course gets a time limit of { $minutes } minutes; set the real one
import-ppen-note-score-points-ignored = score course { $course }, control { $control }: the points differ from the value the code carries and are left out; change the code to change the value
import-ppen-note-flag-part-dropped = course { $course }: the partial flagging of the leg { $from ->
    [start] from the start
   *[control] after control { $control }
} is left out, because its point is no bend of that leg or the leg was joined across a map exchange
import-ppen-note-map-issue-as-start = map issue point { $id } was imported as a start
import-ppen-note-special-without-course = a special object of kind { $kind } applies only to courses that were left out and is left out too
import-ppen-note-course-renamed = course "{ $from }" is called "{ $to }" in the project; course names are unique and have no white space at the ends
import-ppen-note-control-without-position = control { $control } has no position and no course uses it; it is left out
import-ppen-note-special-without-box = a special object of kind { $kind } has only one corner, but it needs two for its box, and is left out
import-ppen-note-image-format = an image is marked as { $format }, but its data is in another format or none; the image is left out
import-ppen-note-special-off-map = a special object of kind { $kind } has a point outside the map and is left out
import-ppen-note-number-gap-clamped = control { $control }: the number lies far from the circle; the gap is cut to { $max } mm
import-ppen-note-special-course-ambiguous = a special object of kind { $kind } names the course { $name }, but several courses have that name; it applies to all of them
import-ppen-note-forked = courses { $variants } are the variants of the fork { $family }
import-ppen-note-notes-truncated = the event has more notes than the importer can hold; the rest is left out
import-ppen-note-sheet-text-dropped = the { $what } of { $owner } is left out: the project holds texts of 1 to 200 characters without control characters
import-ppen-note-description-setting-dropped = the description { $what } of the file is left out: the project cannot hold its value
word-description-setting-language = language
word-description-setting-symbol = custom symbol text
word-import-why-variations = it has variations
word-import-why-alternative-controls = it has alternative controls
word-import-why-score-course = score courses are not imported
word-import-why-no-start = it does not begin at a start
word-import-why-no-finish = it does not end at a finish
word-import-why-start-or-finish-inside-the-course = a start or finish lies inside the course
word-import-why-no-name = it has no name
word-import-field-secondary-title = secondary title
word-import-field-length = course length
word-import-field-load = load
word-import-field-first-control-number = first control number
word-import-field-hide-from-reports = hiding from reports
word-import-field-partial-flagging = partial flagging
word-import-field-circle-gaps = circle gaps
word-import-field-leg-gaps = leg gaps
word-import-field-column-text = the text of column F
word-import-field-description = the description
word-import-special-out-of-bounds = out-of-bounds area
word-import-special-dangerous-area = dangerous area
word-import-special-forbidden-route = forbidden route
word-import-special-boundary = boundary
word-import-special-marked-route = marked route
word-import-special-first-aid = first aid
word-import-special-water = water
word-import-special-text = text
word-import-special-line = line
word-import-special-white-out = white-out
word-import-special-registration-mark = registration mark
word-import-special-optional-crossing-point = optional crossing point
word-import-special-temporary-construction = temporary construction
word-import-special-image = image
word-import-special-rectangle = rectangle
word-import-special-ellipse = ellipse
word-import-special-descriptions = descriptions box
mcp-tool-import-ppen = Take over the controls, courses and special objects of a Purple Pen event (.ppen) drawn for the project's map. Takes project, path, the .ppen file, and replace; without replace the project must hold no controls, courses or special objects yet, and with it they are swapped for the event's, while classes and accepted findings stay. Returns controls, courses and notes, the texts on what was left out or changed.
mcp-param-import-ppen-path = The Purple Pen event, an absolute path or one starting with ~, ending in .ppen
mcp-param-import-ppen-replace = Replace what the project already has [default: false]

## Sync with the linked Purple Pen file (sync)

cli-cmd-sync = Merge the project with its linked Purple Pen file
cli-cmd-sync-exit-codes =
    Exit code 0: synced, or nothing to do.
    Exit code 1: conflicts remain, or the sync was refused. Then nothing is synced; only decisions given as KEY=SIDE are stored in the project file.
    Exit code 2: wrong call, for example an unknown option.
cli-arg-sync-project = The project file
cli-arg-sync-dry-run = Show what the sync would do and write nothing, not even decisions
cli-arg-sync-take = Pick a side for conflicts. ours is the project, theirs is the Purple Pen file. A bare side decides every open conflict. KEY=SIDE decides one conflict and stays stored in the project file while other conflicts remain. Can be given more than once
cli-arg-sync-json = Print the result as JSON
sync-summary =
    Sync with { $path }.
    Changes to Purple Pen: { $ours }
    Changes into the project: { $theirs }
    Changed the same way on both sides: { $both }
sync-change-line = { $side ->
    [ours] { $key } goes to Purple Pen: { $value }
    [theirs] { $key } comes from Purple Pen: { $value }
   *[both] { $key } changed the same way on both sides: { $value }
}
sync-conflict-line =
    { $key } differs.
      Base: { $base }
      Project: { $ours }
      Purple Pen: { $theirs }
sync-conflicts-remain = { $count ->
    [one] 1 conflict is still open.
   *[other] { $count } conflicts are still open.
} Nothing was synced. Pick a side for all of them with --take ours or --take theirs, or for one conflict with --take KEY=ours or --take KEY=theirs.
sync-decisions-stored = { $count ->
    [one] Stored 1 decision in { $path }.
   *[other] Stored { $count } decisions in { $path }.
} They apply as long as the conflicts stay the same.
sync-stale-decision = The stored decision for { $key } no longer fits, because one of its values changed. It is ignored.
sync-nothing-to-do = The project and { $path } already agree. Nothing to do.
sync-dry-run = Dry run. Nothing was written.
sync-note-deletion-kept = control { $control } stays in the Purple Pen file, although the project deleted it, because course { $course } still visits it
sync-note-leg-change-dropped = the changed bends or marking of the leg { $from } to { $to } are dropped, because no course runs that leg any more
sync-note-new-name-taken = the new object { $from } from Purple Pen is called { $to } in the project, because the project already uses { $from }
sync-note-base-ignored = { $why }. Without a base copy, the sync deletes nothing and treats every difference as a conflict
error-sync-internal = internal error in sync ({ $what }). Please report this
error-sync-take-parse = Expected ours, theirs, KEY=ours or KEY=theirs after --take, got `{ $value }`.
error-sync-take-twice-all = --take names ours and theirs for all conflicts. Give one side.
error-sync-take-twice-key = --take names two different sides for { $key }. Give one side.
error-sync-base-unusable = The base copy { $path } cannot be read as a Purple Pen event. Delete that file and run sync again: the sync then works without a base, deletes nothing and asks about every difference.
sync-note-first-sync = first sync of this project with this file. There is no base copy yet, so the sync deletes nothing and treats every difference as a conflict; it writes the base copy when it has finished without open conflicts
sync-note-base-repaired = an earlier sync did not write the base copy. It matches the linked file again now
sync-note-not-written = not written to Purple Pen: { $note }
word-sync-why-missing = there is no usable base copy
word-sync-why-other-link = the base copy belongs to another Purple Pen file
word-sync-why-hash = the base copy does not match the hash in the project file
word-sync-value-deleted = deleted
word-sync-value-none = none
word-sync-value-empty = empty
word-sync-value-yes = yes
word-sync-value-no = no
word-sync-kind-control = control
word-sync-kind-crossing-point = crossing point
word-sync-kind-map-exchange = map exchange
word-sync-kind-map-issue-point = map issue point
word-sync-kind-start = start
word-sync-kind-finish = finish
error-sync-no-link = { $path } has no link to a Purple Pen file. Link it first with export --ppen FILE or import --ppen FILE
error-sync-link-missing = the linked Purple Pen file { $path } does not exist
error-sync-changed-meanwhile = { $path } changed while the sync ran, probably because Purple Pen saved it. Nothing was written. Run sync again
error-sync-partial = the sync wrote { $written } and then failed: { $source }. Run sync again to finish the job
error-sync-take-unknown-key = no open conflict has the key { $key }
error-sync-base = the base copy for { $path } cannot be imported: { $source }
error-sync-theirs = the linked Purple Pen file { $path } cannot be imported: { $source }
error-sync-export = the project cannot be written as a Purple Pen event for { $path }: { $source }
error-sync-unknown-version = { $path } comes from a Purple Pen version this program does not know ({ $version }). Nothing was written
error-sync-unmatched = { $count ->
    [one] the writer could not match 1 object of { $path }: { $list }. Nothing was written
   *[other] the writer could not match { $count } objects of { $path }: { $list }. Nothing was written
}
error-sync-invalid = the merged event is not valid, so nothing was written: { $errors }
error-sync-verify = the Purple Pen file would not read back as the merged project ({ $list }). Nothing was written

## MCP server (tool names, parameter names and JSON fields stay English)

cli-help-mcp = Serve course setting to AI assistants over MCP on stdin and stdout

mcp-instructions =
    freemapper-courseplan sets orienteering courses on an OOM map: controls, start and finish, classes, courses and
    the control numbers. Every tool takes project, the project file of the event, as an absolute path or one
    starting with ~. init_event makes a project file from a map. Positions are in map millimetres at map scale,
    with y pointing down, written as objects with the numbers x and y. Workflow: event_info, then map_extent and
    map_features_near to find positions, then add_special for the start and the finish, add_control for each
    control, add_course, place_numbers and event_info again to read the length. Each call saves its change. A
    refused change leaves the file as it was. Individual and score courses can be edited and checked, but only
    individual courses have a measured length. A score course is made by add_score_course; set_score_controls and
    set_control_value set its controls, add_score_link and remove_score_link its mandatory links,
    set_score_course_details the time limit and the penalty, and set_score_settings the point range and the paces
    of the event. score_suggest lists control sites, reject_site leaves one out from then on (unreject_site takes it back), score_draft drafts a score course and writes only with apply
    true, score_length analyses an existing one. All three take seconds. Team and relay courses cannot be edited yet.
    check tests the courses against the rule profile of the event, which set_rule_profile changes. Some checks
    need the start window (set_start_window) or the rule category and expected starters of a class (set_class);
    without them check lists the rule as skipped. A finding the course setter wants as it is gets accept_finding
    with a note; remove_accepted_finding takes that back. check_update tells whether a newer freemapper-courseplan
    exists; install_update installs it, only with confirm: true after the person agreed, and the assistant then
    restarts the freemapper-courseplan server.
mcp-error-relative-path = { $path } is a relative path; use an absolute path or one starting with ~
mcp-error-not-toml = { $path } is not a project file; project files end in .toml
error-import-not-map = { $path } is not an OOM map; maps end in .omap or .xmap
mcp-error-not-map = { $path } is not an OOM map; maps end in .omap or .xmap
mcp-error-not-image = { $path } is not an image file; image files end in .png, .jpg, .jpeg, .gif or .bmp
mcp-error-image-unreadable = cannot read the image file { $path }
mcp-error-kind-needs-corners = a { $kind } sits in a box; give from and to and leave out at and points
mcp-error-corners-only-for-boxes = from and to belong to the kinds image, descriptions, rectangle and ellipse, not to { $kind }
mcp-error-image-needs-file = an { $kind } needs its file; give file
mcp-error-file-only-for-image = file belongs to the kind image, not to { $kind }
mcp-error-turn-only-for-optional-crossing = orientation_deg and stretch belong to the kind optional_crossing, not to { $kind }
mcp-error-columns-only-for-descriptions = columns belongs to the kind descriptions, not to { $kind }
mcp-error-corner-radius-only-for-rectangle = corner_radius_mm belongs to the kind rectangle, not to { $kind }
mcp-error-bad-color = the colour "{ $value }" is none of black, purple, lower_purple or cmyk:C,M,Y,K with four numbers from 0 to 1
mcp-error-color-and-no-color = give color or no_color, not both
mcp-error-bad-line-kind = the line kind "{ $value }" is none of single, double or dashed
mcp-error-not-xml = { $path } is not an XML file; the export file ends in .xml
mcp-error-project-parse = { $path } is not a valid project file; the first problem is at line { $line }, column { $column }
mcp-error-project-parse-nopos = { $path } is not a valid project file
mcp-error-project-changed = { $path } changed on disk after it was read, so nothing was written. Read the project again and repeat the change
mcp-error-map-invalid = { $path } is not a valid OOM map
mcp-error-no-home = this system has no home folder; use an absolute path
mcp-error-kind-needs-at = a { $kind } is a single point; give at and leave out points
mcp-error-kind-needs-points = a { $kind } is drawn through points; give points and leave out at
mcp-error-text-needs-text = a { $kind } needs its text; give text
mcp-error-text-only-for-text = text and size_mm belong to the kind text only, not to a { $kind }
mcp-error-no-courses-for-kind = a { $kind } applies to every course; leave out courses
mcp-error-leg-target = give either from_start or after, not both and not neither
mcp-error-no-change = nothing to change; give at least one of classes, climb_m, no_climb, print_scale, no_print_scale, secondary_title, no_secondary_title, length_override_m, no_length_override, load, no_load, hide_from_reports and first_control_number
mcp-error-value-and-clear = give either { $value } or { $clear }, not both
mcp-error-flag-and-taped = give either taped or flag, not both
mcp-error-flag-pair = flag and flag_bend belong together; give both or neither
mcp-error-start-window-choice = give either minutes or no_start_window: minutes sets the start window, no_start_window removes it
mcp-error-event-details-choice = give at least one of date, no_date, organizer and no_organizer, and never both date and no_date or both organizer and no_organizer
mcp-error-no-class-change = nothing to change; give at least one of rule_category, no_rule_category, expected_starters and no_expected_starters
mcp-error-number-args = give direction and gap_mm together, or clear
mcp-error-bad-gap = gap_mm { $value } is out of range; give more than 0 and at most { $max } print millimetres
mcp-error-special-courses-args = give either courses with at least one course name, or all as true

mcp-tool-event-info = Summary of the event: title, map and map kind, map extent, the numbers of controls, special objects, classes and courses, and per course the controls, the climb, how many control numbers are placed and the course data (secondary_title, length_override_m, load, hide_from_reports, first_control_number). map_issue (code, bends, gaps) is the map issue point before the start, when the course has one. length_m and length_km are the reported length: length_override_m when set, else the measured length, which measured_length_m always gives. legs lists the legs of an individual course with after (0 is the leg from the start), taped, flag and flag_bend.
mcp-tool-list-controls = List the controls with code, kind, position in map mm, description symbols and number placement.
mcp-tool-list-courses = List the courses with name, kind, start, finish, controls in running order, classes, climb, planned print scale and the course data (secondary_title, length_override_m, load, hide_from_reports, first_control_number). length_m and length_km are the reported length: length_override_m when set, else the measured length, which measured_length_m always gives. legs lists the legs of an individual course with after (0 is the leg from the start), taped, flag and flag_bend.
mcp-tool-list-specials = List the special objects (start, finish, marked routes, out-of-bounds areas, forbidden routes, dangerous areas, first aid posts, water points, boundaries, lines, white-outs, texts, registration marks, optional crossing points, temporary constructions, images, description boxes, rectangles and ellipses) with their geometry, courses and look: style of a text, appearance of a line, rectangle or ellipse, corner_radius_mm of a rectangle, orientation_deg and stretch of an optional crossing point, columns of a description box. An image carries format, bytes and a hash, never its data.
mcp-tool-list-classes = List the classes with rule category and expected starters.
mcp-tool-report-courses = Summarize the individual and score courses: name, score (true for a score course), controls (visits, crossing points not counted), length_m in whole metres (the length override when set; null for a score course and for a course that cannot be built), climb_m, load and classes. Courses hidden from reports are left out, as are team and relay courses.
mcp-tool-report-cross-reference = Which course visits which control. courses names the columns; each row has a control code and visits, one list per course: the control numbers of the visits, empty when the course does not visit it, and [0] when a score course lists it (a score course has no order). Courses hidden from reports are left out.
mcp-tool-report-leg-lengths = The measured legs of the individual courses with from, to and length_m, and per course min_m, max_m and mean_m, all in whole metres. A crossing point does not end a leg. Courses hidden from reports are left out.
mcp-tool-report-load = The expected runners per control and per leg: courses, load (the sum of the loads of these courses) and courses_without_load. A leg has a direction, and a crossing point does not end it. A score course counts for each of its controls, so such a load is an upper bound. Courses hidden from reports are left out.
mcp-tool-add-control = Add a control at a position in map mm. Without code the lowest free code from 31 up is used. The position must lie on the map. A code with white space or a control character inside is refused. A code that is longer than 3 characters, starts with 0 or reads as another number when turned is accepted. Returns the code and warnings, a list of code and rule pairs with the rule too_long, leading_zero or invertible.
mcp-tool-move-control = Move a control to a new position in map mm. The position must lie on the map. Without course the control moves for every course that visits it. With course (an individual course) only that course goes to the new position: when other courses visit the control too, a new control is made at the position, with the next free code or new_code, a copy of the description and number placement of the original, and it replaces every visit of the original in that course; the other courses keep the original. A control that only that course visits is moved as it is. A score, team or relay course that visits the control refuses course. Returns code (the new code after a split), split, cleared_legs (the legs that lost their bends, flagging and gaps because they now run to or from another stop) and dropped_acceptances.
mcp-tool-set-control-code = Change the code of a control. The courses, the accepted findings and every other place that names the control follow. In a score course the control takes the value its new code carries; a code that carries none keeps the old value. The new code must not be empty, must not have white space inside and is at most 64 characters long. If another control has it, the call is refused unless swap is true; then the two controls exchange their codes everywhere, and swapped_with names the other code. Returns from, code and warnings (as add_control gives them).
mcp-tool-remove-control = Remove a control and its visits in individual courses. The result lists the courses it left, and in cleared_legs the legs that lost their bends, flagging and gaps because they now run to another stop.
mcp-tool-remove-unused-controls = Remove every control that no course uses, crossing points included. A control that a score, team or relay course uses counts as used. Start and finish stay. With dry_run the call lists the controls and removes nothing. Returns dry_run and removed, the list of codes.
mcp-tool-renumber-controls = Give the controls new codes in the order the individual courses visit them: start (default 31), then the next number, and so on. Controls that no individual course visits follow in their current order. A crossing point keeps its code and no control gets that code. Codes that read as another number when turned (6, 9, 68 and so on) are skipped unless keep_invertible is true. The call is refused when a score, team or relay course uses a control, because the code of a score control carries its value. With dry_run the call lists the changes and writes nothing. Returns dry_run and changes, a list of from and to pairs without the controls that keep their code.
mcp-tool-describe-control = Set the description symbols of a control, column C to H, as IOF symbol ids. Columns you leave out keep their symbol. f_text sets the free text of column F (at most 200 characters, no line breaks; an empty string clears it); it is separate from the symbol of column F. clear empties all columns and the text first.
mcp-tool-set-control-number = Set where the number of a control is drawn, as direction in degrees (0 = east, counter-clockwise) and gap between circle line and number in print mm. clear goes back to the default placement.
mcp-tool-add-special = Add a special object. A start, finish, first aid post, water point, text, registration mark or optional crossing point is a single point (at). A marked route, forbidden route, out-of-bounds area, dangerous area, boundary, line, white-out or temporary construction is drawn through points (a boundary and a line need 2, a white-out and a temporary construction 3). An image, a descriptions box, a rectangle and an ellipse sit between two corners (from and to); an image also needs file, a descriptions box takes columns, a rectangle takes corner_radius_mm (0 to 50). A rectangle and an ellipse have no fill and do not turn; give their look with set_line_appearance. An optional crossing point takes orientation_deg and stretch. A text also needs text and takes size_mm. Its id is optional; without it the next free one of the kind is taken (T1, RM1, IMG1, RECT1, ELLIPSE1 and so on). Returns the id.
mcp-tool-remove-special = Remove a special object by id. A start or finish that a course uses cannot be removed.
mcp-tool-set-special-courses = Set the courses a special object belongs to: a list of course names, or all as true for all courses. Not for start and finish. remove_course refuses to remove the only course of a special object, so widen or reassign it here first.
mcp-tool-set-special-text = Change the text, the font height or both of a text special object. Give at least one of text and size_mm. Only for objects of kind text.
mcp-tool-set-text-style = Change the look of a text special object: font, bold, italic, auto_size, the box (box_width_mm and box_height_mm together, or no_box) and the colour (color, or no_color). Give at least one field; fields left out stay. Only for objects of kind text. Returns id and the style now stored.
mcp-tool-set-line-appearance = Change the look of a line, rectangle or ellipse special object: kind (single, double or dashed), color, width_mm, gap_mm and dash_mm, corner_radius_mm (rectangle only), or no_appearance to drop its own look. An object without a look starts from Purple Pen's default (single, purple, 0.35 mm). Give at least one field. Only for objects of kind line, rectangle or ellipse. Returns id and the appearance now stored, null when none; a rectangle also returns corner_radius_mm.
mcp-tool-add-class = Add a class.
mcp-tool-remove-class = Remove a class and its name in all courses.
mcp-tool-set-class = Change the rule category or the expected number of starters of a class. Parameters you leave out stay as they are; no_rule_category and no_expected_starters remove the value. The table checks read the rule category, the start capacity check the expected starters.
mcp-tool-add-course = Add an individual course from a start, a finish and the control codes in running order. The start and finish are ids of special objects.
mcp-tool-remove-course = Remove a course and its name from the special objects.
mcp-tool-rename-course = Rename a course. The course lists of special objects and the accepted findings follow. The new name must be free, not empty, without white space at its ends and at most 200 characters long.
mcp-tool-duplicate-course = Copy an individual or score course under a new name. The copy has the same controls, legs with their bends, flagging and gaps, climb, print scale, course data and number placements. It has no classes, because a class belongs to one course, and it takes no accepted findings. It joins every special object that lists the original, and an object for all courses stays so. The new name must be free, not empty, without white space at its ends and at most 200 characters long. Team and relay courses are refused. Returns from and name.
mcp-tool-set-course-controls = Replace the controls of a course. The n-th visit of a code keeps the number placement of the n-th visit before. A leg keeps its bends, flagging and gaps only while it runs to the same next stop; the result lists the cleared legs in cleared_legs as course and after (0 is the leg from the start).
mcp-tool-set-leg = Set the bends and the flagging of one leg of an individual course: the leg from the start (from_start) or the leg after a position (after, counted from 1 as on the map, crossing points included). Without bends the leg loses its bends. taped flags the whole leg; flag with flag_bend flags a part of it. With neither, a whole-leg mark is cleared, and a partial flagging stays if its bend point is among the new bends; otherwise it is removed and flag_removed is true.
mcp-tool-set-course-details = Change the course data of an individual or score course: classes, climb, planned print scale, secondary title, length override, load, hide from reports and first control number. Score courses take no length override and no first control number. Parameters you leave out stay as they are. The answer gives the stored values.
mcp-tool-place-numbers = Place the control numbers of a course behind the circle as seen from the incoming leg, clear of legs, circles, other numbers and point and line symbols of the map. Returns how many numbers it placed. It runs only when called, so call it again after changing legs. A control with a central number (set_control_number) keeps it, and course numbers (set_course_number) stay unless overwrite is true. The number moves outward up to the maximum gap of the rule profile before it turns away from the preferred direction.
mcp-tool-set-course-number = Set or clear the number placement of one control in an individual course, at a position counted from 1 as on the map (crossing points included). It wins over the central placement of set_control_number and over place_numbers. Direction in degrees (0 = east, counter-clockwise), gap between circle line and number in print mm, more than 0 and at most 10. clear removes it, so the central or automatic placement applies again.
mcp-tool-map-features-near = Map objects within radius_mm of a position, nearest first: symbol code, geometry kind (point, line, area), distance in mm and the part of the map.
mcp-tool-map-extent = Smallest and largest corner of the map objects in map mm, the map scale and the map kind.
mcp-tool-init-event = Start an event from an OOM map (sprint or schoolyard) and write its project file. Returns the path of the project file.
mcp-tool-check = Check the individual and score courses against the rule profile and overlays of the event. Takes project and, optionally, all. Returns counts in summary; findings with rule, profile, severity (error, warning or hint), location as an object with kind, message_id, args, source with doc, section and title, rule_note, and text. With all true it also returns accepted, the accepted findings with the note of the course setter; unmatched, the accepted findings that match no finding any more, for example because a control or course is gone (remove them with remove_accepted_finding if they are no longer needed; they never count as errors); and skipped with the reason of every skipped rule, including rules an overlay switched off. Without all, those three lists hold only what the command check shows without --all: no accepted findings, no unmatched ones, and only the courses that are not checked at all; their counts stay in summary. A leg location carries course, after and the ids of its ends in from and to. Team and relay courses are not checked yet. The answer also has print, a list of entries with course, scale, text and source for courses whose print scale the layout file of freemapper-print has no sheet for (empty without a layout file). These are no findings and not counted in summary.
mcp-tool-accept-finding = Accept a finding as an intended exception, with a note. Name it as check reports it: the rule and its place, given as controls, legs or the course. A start or finish id may stand in controls, as check reports it. A leg is given by course and after; the server stores the ids of its ends from the course as it is now, so the finding comes back when the leg later runs between other stops. Leave out all three for a finding of the whole event. Accepting the same finding again replaces the note. check then lists it under accepted.
mcp-tool-remove-accepted-finding = Remove an accepted finding, so check reports it again. Name it with the rule and the same place as when it was accepted. A leg is given by course and after. The entry for the leg as it runs now is removed first; if there is none, every entry at that position goes, so an entry from unmatched can be removed after its leg or course changed. Returns the removed entries.
mcp-tool-set-rule-profile = Set the base rule profile of the event and its overlays. Both are loaded first; an unknown profile, or an overlay given as base, is refused with the list of available profiles. Without overlays the event has none.
mcp-tool-set-start-window = Set the start window of the event, the minutes from the first to the last start, at least 1, or remove it with no_start_window. The start capacity check divides the expected starters by it.
mcp-tool-set-event-details = Set or remove the date and the organizer of the event. The date is YYYY-MM-DD; both go into the IOF XML export as Event/StartTime/Date and Event/Organiser/Name and are written only when set. Give date or no_date, organizer or no_organizer, at least one.
mcp-tool-export-iof-xml = Write the individual and score courses of the event as IOF XML 3.0 CourseData for result software such as OE. Takes project and path, the file to write, which ends in .xml; an existing file is replaced. Returns path, courses, the number of courses written, and skipped, the team and relay courses left out, each with name and kind. Controls, start and finish get latitude and longitude when the map is georeferenced; geo_positions says whether they did.
mcp-tool-export-ppen = Write the individual and score courses of the event into a Purple Pen event (.ppen). Takes project, path (the .ppen file) and new. The export changes an existing file in place and keeps everything the project did not change. It creates a missing file, and with new it writes the file from scratch; either way a project without sources.ppen is linked to the file. The export never deletes: objects in the file that the project lacks stay and are reported. The project's Purple Pen ids count only for the file that sources.ppen names, and only for that file does the export store the ids it assigns in the project. Returns path, courses (the number of courses written), skipped (the team and relay courses left out, each with name and kind), notes (the texts on what was left out, changed or kept), patched (true when an existing file was changed in place) and ids_stored (how many objects of the project got a Purple Pen id for the first time).

mcp-param-project = Project file of the event, an absolute path or one starting with ~, for example ~/maps/hall.courseplan.toml
mcp-param-export-iof-xml-path = The file to write, an absolute path or one starting with ~, ending in .xml
mcp-param-export-ppen-path = The Purple Pen event to write, an absolute path or one starting with ~, ending in .ppen; it is created when missing
mcp-param-export-ppen-new = Write the file from scratch and replace an existing one [default: false]
mcp-tool-sync-ppen = Merge the project with the Purple Pen file that sources.ppen names. The merge compares both with the base copy the last sync left, so a change on one side lands on the other and a change on both sides to the same field is a conflict. Takes project, dry_run and take. With dry_run nothing is written. take (ours or theirs) settles every open conflict for this call only and stores nothing. While conflicts are open, the sync writes nothing; use resolve_sync_conflict to settle them one by one. A sync with a clean outcome writes the Purple Pen file, the project and the base copy next to the project file. Returns written (true when the sync changed files), dry_run, ppen_changed (the Purple Pen file changed), base (use, repair, first or ignore), changes (key, side and value of each change), conflicts (key, base, ours and theirs of each open conflict), notes (texts on the base copy and on what was kept or not written) and stale (stored decisions that no longer fit).
mcp-tool-resolve-sync-conflict = Store the answer to one open sync conflict in the project file, without syncing. Takes project, key (as sync_ppen lists it under conflicts) and take (ours keeps the project's value, theirs the Purple Pen file's). The answer counts only while both values stay as they are, and the next completed sync clears it. A key that is no open conflict is refused. Returns the same fields as a dry run of sync_ppen, so conflicts holds what is still open; when it is empty, call sync_ppen to finish.
mcp-param-sync-ppen-dry-run = Report what the sync would do and write nothing [default: false]
mcp-param-sync-ppen-take = Settle every open conflict for this call with the project's value (ours) or the Purple Pen file's (theirs); nothing is stored [default: leave conflicts open]
mcp-param-resolve-sync-conflict-key = The key of the conflict, as sync_ppen lists it under conflicts
mcp-param-resolve-sync-conflict-take = Which value to keep, the project's (ours) or the Purple Pen file's (theirs)
mcp-param-init-event-project = Where to write the project file, an absolute path or one starting with ~ [default: next to the map, named after it with .courseplan.toml]
mcp-param-map = The OOM map (sprint or schoolyard), an absolute path or one starting with ~
mcp-param-title = Event title [default: the title in freemapper.toml next to the map, else the map name]
mcp-param-code = Code of the control, a string or a whole number
mcp-param-set-control-code-from = Current code of the control, a string or a whole number
mcp-param-set-control-code-to = New code, a string or a whole number
mcp-param-swap = Exchange the codes of the two controls when another control already has the new code [default: false, a taken code is refused]
mcp-param-remove-unused-controls-dry-run = List the controls that would be removed and remove nothing [default: false]
mcp-param-renumber-controls-start = The first code, a whole number [default: 31]
mcp-param-renumber-controls-keep-invertible = Also use codes that read as another number when turned [default: false, such codes are skipped]
mcp-param-renumber-controls-dry-run = List the changes and write nothing [default: false]
mcp-param-move-control-course = Move the control only for this individual course [default: every course that visits it]
mcp-param-move-control-new-code = Code of the new control when the move splits one, a string or a whole number [default: the lowest free number from 31 up]; only with course
mcp-param-rename-course-from = Current name of the course
mcp-param-rename-course-to = New name of the course, which no other course has
mcp-param-duplicate-course-from = Name of the course to copy
mcp-param-duplicate-course-to = Name of the copy, which no other course has
mcp-param-add-control-code = Code of the new control, a string or a whole number [default: the lowest free number from 31 up]
mcp-param-at = Position in map millimetres, y pointing down
mcp-param-add-special-at = Position of a single-point kind (start, finish, first_aid, water, text, registration_mark, optional_crossing)
mcp-param-add-special-text = The text of a text object; required for kind text, not allowed for the others
mcp-param-add-special-size-mm = Font height of a text object on the printed page, 1 to 50 millimetres [default: 3]
mcp-param-add-special-from = One corner of an image, a descriptions box, a rectangle or an ellipse, in map millimetres
mcp-param-add-special-to = The opposite corner of an image, a descriptions box, a rectangle or an ellipse, in map millimetres
mcp-param-add-special-file = The image file of an image: an absolute path or one starting with ~, ending in .png, .jpg, .jpeg, .gif or .bmp, at most 6 MiB
mcp-param-add-special-orientation-deg = Angle of an optional crossing point in degrees [default: 0]
mcp-param-add-special-stretch = Stretch of an optional crossing point [default: 1]
mcp-param-add-special-columns = Number of columns of a descriptions box [default: Purple Pen's own]
mcp-param-add-special-corner-radius-mm = Radius of the rounded corners of a rectangle, 0 to 50 millimetres [default: 0, square corners]
mcp-param-set-text-style-id = Id of the text object
mcp-param-set-text-style-font = Font name, for example Arial [default: unchanged]
mcp-param-set-text-style-bold = Bold [default: unchanged]
mcp-param-set-text-style-italic = Italic [default: unchanged]
mcp-param-set-text-style-auto-size = The size is the height of the box, not of the font [default: unchanged]
mcp-param-set-text-style-box-width-mm = Width of the box in millimetres at print scale; give box_height_mm too [default: unchanged]
mcp-param-set-text-style-box-height-mm = Height of the box in millimetres at print scale; give box_width_mm too [default: unchanged]
mcp-param-set-text-style-no-box = Remove the box [default: false]
mcp-param-set-text-style-color = Colour: black, purple, lower_purple or cmyk:C,M,Y,K with four numbers from 0 to 1 [default: unchanged]
mcp-param-set-text-style-no-color = Back to the colour Purple Pen picks [default: false]
mcp-param-set-line-appearance-id = Id of the line, rectangle or ellipse
mcp-param-set-line-appearance-kind = single, double or dashed [default: unchanged]
mcp-param-set-line-appearance-color = Colour: black, purple, lower_purple or cmyk:C,M,Y,K with four numbers from 0 to 1 [default: unchanged]
mcp-param-set-line-appearance-width-mm = Line width in millimetres at print scale [default: unchanged]
mcp-param-set-line-appearance-gap-mm = Gap between the two lines of a double line or between the dashes, in millimetres [default: unchanged]
mcp-param-set-line-appearance-dash-mm = Length of a dash in millimetres [default: unchanged]
mcp-param-set-line-appearance-corner-radius-mm = Radius of the rounded corners of a rectangle in millimetres, 0 to 50; only for a rectangle [default: unchanged]
mcp-param-set-line-appearance-no-appearance = Remove the look of its own [default: false]
mcp-param-set-special-text-id = Id of the text object
mcp-param-set-special-text-text = The new text, at most 200 characters; a line break is allowed [default: unchanged]
mcp-param-set-special-text-size-mm = The new font height on the printed page, 1 to 50 millimetres [default: unchanged]
mcp-param-x = X in map millimetres
mcp-param-y = Y in map millimetres, pointing down
mcp-param-crossing-point = Add a crossing point, which gets no number [default: false]
mcp-param-c = Symbol for column C (IOF symbol id)
mcp-param-d = Symbol for column D (IOF symbol id)
mcp-param-e = Symbol for column E (IOF symbol id)
mcp-param-f = Symbol for column F (IOF symbol id)
mcp-param-g = Symbol for column G (IOF symbol id)
mcp-param-h = Symbol for column H (IOF symbol id)
mcp-param-describe-control-f-text = The text of column F, for example 5x5|3 [default: keep the text; an empty string clears it]
mcp-param-set-control-number-clear = Go back to the default placement; then leave out direction and gap_mm [default: false]
mcp-param-describe-control-clear = Empty all columns first; columns given in the same call are set afterwards [default: false]
mcp-param-direction = Degrees, 0 = east, counter-clockwise; any value is brought into 0 to 360
mcp-param-gap-mm = Gap between circle line and number in print millimetres, more than 0 and at most 10
mcp-param-kind = What the object is: start, finish, marked_route, out_of_bounds, forbidden_route, dangerous_area, first_aid, water, boundary, line, white_out, text, registration_mark, optional_crossing, temporary_construction, image or descriptions
mcp-param-id = Id of the object, unique among special objects [default for a new object: the next free one of its kind]
mcp-param-points = The points of a marked_route, forbidden_route, out_of_bounds, dangerous_area, boundary, line, white_out or temporary_construction, in order; each is an object with x and y in map millimetres
mcp-param-courses = Limit the object to these courses [default: all courses]; not for start and finish
mcp-param-set-special-courses-courses = The courses the object belongs to, at least one name; leave out when all is true
mcp-param-all = Let the object apply to all courses; leave out courses then [default: false]
mcp-param-set-special-courses-id = Id of the special object; not a start or finish
mcp-param-name = Name of the course
mcp-param-add-class-name = Name of the class
mcp-param-remove-class-name = Name of the class
mcp-param-rule-category = Rule category of the class
mcp-param-expected-starters = Expected number of starters
mcp-param-set-class-name = Name of the class
mcp-param-no-rule-category = Remove the rule category [default: false]
mcp-param-no-expected-starters = Remove the expected number of starters [default: false]
mcp-param-minutes = Minutes from the first to the last start, at least 1
mcp-param-start = Id of the start special object
mcp-param-finish = Id of the finish special object
mcp-param-controls = Codes of the controls in running order, strings or whole numbers; a crossing point counts as a position [default: none]
mcp-param-classes = Classes that run the course
mcp-param-climb-m = Climb in metres
mcp-param-print-scale = Planned print scale, for example 3000 for 1:3000
mcp-param-codes = Codes in running order, strings or whole numbers; an empty list removes all controls
mcp-param-from-start = Edit the leg from the start to the first control [default: false]
mcp-param-after = Edit the leg after this position, counted from 1 as on the map; crossing points count as positions
mcp-param-bends = The bends of the leg in order, each an object with x and y in map millimetres [default: none, the leg loses its bends]
mcp-param-taped = Mark the whole leg as a marked route [default: a whole-leg mark is cleared, a partial flagging stays while its bend point is among the new bends]
mcp-param-flag = Flag only part of the leg: beginning (from its start to the bend), end (from the bend to its end) or middle (at the bend). Needs flag_bend; not together with taped
mcp-param-flag-bend = The bend that flag refers to, counted from 1 in bends
mcp-param-secondary-title = Second title line of the control description, at most 200 characters; | starts a new line (at most 4 lines). A blank text removes it
mcp-param-no-secondary-title = Remove the secondary title [default: false]
mcp-param-length-override-m = Length to announce in metres, 1 to 200000, instead of the measured one; check keeps using the measured length. Not for score courses
mcp-param-no-length-override = Remove the length override [default: false]
mcp-param-load = Number of runners expected on the course, 0 to 100000
mcp-param-no-load = Remove the load [default: false]
mcp-param-hide-from-reports = true leaves the course out of reports, false shows it again; it is checked, exported and printed either way
mcp-param-first-control-number = Number of the first control, 1 to 9999; the others count up from it. Not for score courses
mcp-param-no-climb = Remove the climb [default: false]
mcp-param-no-print-scale = Remove the planned print scale [default: false]
mcp-param-no-start-window = Remove the start window [default: false]
mcp-param-date = Date of the event as YYYY-MM-DD, without time
mcp-param-organizer = Name of the organizer, not empty
mcp-param-no-date = Remove the date [default: false]
mcp-param-no-organizer = Remove the organizer [default: false]
mcp-param-overwrite = Also replace course numbers placed before; central numbers stay [default: false]
mcp-param-set-course-number-after = Position of the control in the course, counted from 1 as on the map; crossing points count as positions
mcp-param-set-course-number-clear = Remove the placement of the course, so the central or the automatic placement applies again; then leave out direction and gap_mm [default: false]
mcp-param-radius-mm = Search radius in map millimetres
mcp-param-limit = Most features to return [default: 20, at most 200]
mcp-param-rule = Id of the rule as check reports it, for example wkb2026.distance.min
mcp-param-note = Why the exception is intended
mcp-param-accept-finding-controls = The controls of the finding, strings or whole numbers, as in the location of check; start and finish ids are allowed [default: none]
mcp-param-remove-accepted-finding-controls = The controls of the finding, strings or whole numbers, as in the location of check [default: none]
mcp-param-accept-finding-legs = The legs of the finding, each an object with course and after as in the location of check: one leg, or two for a finding at two legs [default: none]
mcp-param-remove-accepted-finding-legs = The legs of the finding, each an object with course and after as in the location of check: one leg, or two for a finding at two legs [default: none]
mcp-param-accept-finding-course = Name of the course; for a finding about a whole course, and inside legs for the course of the leg
mcp-param-remove-accepted-finding-course = Name of the course; for a finding about a whole course, and inside legs for the course of the leg
mcp-param-accept-finding-after = Position the leg leaves in the stop list of the course: the controls of the course count from 1, crossing points included, and 0 is the leg from the start. It is not the control number on the map; the after of a leg location in check is the value to give
mcp-param-remove-accepted-finding-after = Position the leg leaves in the stop list of the course: the controls of the course count from 1, crossing points included, and 0 is the leg from the start. It is not the control number on the map; the after of a leg location in check is the value to give
mcp-param-base = The base rule profile, for example wkb-2026
mcp-param-overlays = Overlays on the base profile in the order they apply, for example nor-bb-2021 [default: none]

## Editor (edit command and the editor page; editor-* messages take no arguments)

cli-help-edit = Open the course editor in the browser
cli-arg-edit-project = The project file
cli-arg-edit-port = Port on 127.0.0.1 [default: a free port]
cli-arg-edit-no-browser = Print the address and leave the browser closed
cli-edit-stop-hint = The editor is running. Stop it with Ctrl+C or with "Close editor" in the page.
cli-edit-browser-failed = The browser did not open ({ $reason }). Open the address above by hand.
cli-edit-bind-failed = Cannot listen on port { $port } of 127.0.0.1 ({ $reason }). Choose another port with --port, or leave it out to take a free one.
cli-edit-runtime-failed = Cannot start the editor: { $reason }
cli-edit-server-failed = The editor stopped with an error: { $reason }

editor-page-title = Course editor
editor-menu-event = Event
editor-menu-export-xml = Export IOF XML (download)
editor-menu-export-ppen = Export to Purple Pen…
editor-menu-import = Import Purple Pen file…
editor-menu-sync = Sync with Purple Pen…
editor-menu-prune = Remove unused controls…
editor-menu-renumber = Number controls…
editor-menu-close = Close editor
editor-pane-tree = Contents of the event
editor-pane-map = Map
editor-pane-props = Properties and findings
editor-tree-courses = Courses
editor-tree-classes = Categories
editor-tree-controls = Controls
editor-tree-specials = Special objects
editor-props-heading = Properties
editor-props-empty = Select a course, a control or a special object to see its properties.
editor-findings-heading = Findings
editor-findings-empty = No findings for this selection.
editor-toolbar-label = Tools
editor-tool-select = Select
editor-tool-control = Place control
editor-tool-crossing = Place crossing point
editor-tool-special = Special object
editor-tool-course = Course mode
editor-tool-preview = Print preview
editor-tool-preview-hint = Shows the selected course the way the print draws it. Editing is off while it is on. Select a course first.
editor-status-label = Status
editor-status-ready = Ready
editor-status-closed = The editor has stopped. You can close this tab.
editor-status-busy = Another change is still running. Nothing was sent; try again.
editor-status-lost = The editor does not answer. Start it again with the edit command.
editor-map-bad-request = The requested map section is not valid.
editor-map-too-large = The map section is too large to draw at this zoom. The courses stay visible; zoom out or move to a smaller section.
editor-map-clipped = The map is larger than one A3 sheet at map scale. The editor draws only the middle part; courses outside it stay on the overlay.
editor-map-incomplete = The renderer left out or cut short some map objects because the map is very detailed. The map area is incomplete; the courses are not affected.
editor-tree-label = Event tree
editor-tree-all-controls = All controls
editor-none = none
editor-kind-course = Course
editor-kind-control = Control
editor-kind-crossing-point = Crossing point
editor-kind-start = Start
editor-kind-finish = Finish
editor-kind-marked-route = Marked route
editor-kind-out-of-bounds-area = Out-of-bounds area
editor-kind-forbidden-route = Forbidden route
editor-kind-dangerous-area = Dangerous area
editor-kind-first-aid = First aid post
editor-kind-water = Water point
editor-kind-boundary = Boundary
editor-kind-line = Line
editor-kind-white-out = White-out
editor-kind-text = Text
editor-prop-name = Name
editor-prop-code = Code
editor-prop-id = Id
editor-prop-kind = Kind
editor-prop-position = Position
editor-prop-description = Description
editor-prop-length = Length
editor-prop-climb = Climb
editor-prop-course-data = Course data
editor-prop-secondary-title = Secondary title
editor-prop-length-override = Length override (m)
editor-prop-length-measured = Measured length
editor-prop-load = Load (runners)
editor-prop-first-number = First control number
editor-prop-hide-from-reports = Hide from reports
editor-error-length = Enter a length in metres, for example 4100.
editor-prop-stops = Course stops
editor-prop-start = Start
editor-prop-finish = Finish
editor-prop-classes = Categories
editor-prop-used-in = Used in
editor-desc-column-c = Column C
editor-desc-column-d = Column D
editor-desc-column-e = Column E
editor-desc-column-f = Column F
editor-desc-column-g = Column G
editor-desc-column-h = Column H
editor-legend-auto-number = Dashed number boxes are placed automatically.
editor-zoom-in = Zoom in
editor-zoom-out = Zoom out
editor-zoom-fit = Fit the map to the window
editor-status-map = Map
editor-status-scale = Scale
editor-status-kind = Kind
editor-status-cursor = Cursor (mm)
editor-mapkind-sprint = sprint
editor-mapkind-schoolyard = schoolyard
editor-mapkind-forest = forest
editor-status-reloaded = The project file changed and was loaded again.
editor-status-ppen-changed = The Purple Pen file changed. Sync?
editor-status-state-failed = The project cannot be shown. The server console tells why.
editor-status-overlay-failed = The course symbols could not be loaded.
editor-status-course-unsupported = This kind of course (team or relay) cannot be shown in the editor yet.
editor-status-preview-on = Print preview on. The course comes from the print renderer, and nothing can be edited.
editor-status-preview-off = Print preview off.
editor-op-unknown = This operation does not exist.
editor-op-no-revision = The request does not say which project revision it is based on.
editor-op-bad-body = The request body is not a JSON object.
editor-op-stale = The project file changed outside the editor. The editor loaded the current state; nothing was changed.
editor-io-failed = The project file could not be read or written. Nothing was changed.
editor-undo-nothing = Nothing to undo.
editor-redo-nothing = Nothing to redo.
editor-undo-changed = The project file changed outside the editor, so undo and redo are no longer possible. Nothing was changed.
editor-undo-failed = The project file could not be written
editor-op-add-control = Place control
editor-op-move-control = Move control
editor-op-set-control-code = Change control code
editor-op-remove-control = Delete control
editor-op-remove-unused-controls = Remove unused controls
editor-op-renumber-controls = Number controls
editor-op-describe-control = Describe control
editor-op-set-control-number = Set control number
editor-kind-registration-mark = Registration mark
editor-kind-optional-crossing = Optional crossing point
editor-kind-temporary-construction = Temporary construction
editor-kind-image = Image
editor-kind-descriptions = Descriptions box
editor-kind-rectangle = Rectangle
editor-kind-ellipse = Ellipse
editor-special-file = Image file
editor-status-image-pick = Pick an image file in the toolbar first (PNG, JPEG, GIF or BMP, at most 6 MiB).
editor-status-image-picked = Image file picked. Click the two corners of the box.
editor-status-text-style = Text look changed.
editor-status-line-appearance = Line look changed.
editor-prop-orientation = Orientation
editor-prop-stretch = Stretch
editor-prop-image = Image
editor-prop-columns = Columns
editor-prop-transform-refused-kind = This kind does not take this change: an image, a descriptions box, a rectangle and an ellipse do not turn, a registration mark does not stretch.
editor-look-text = Look of the text
editor-look-line = Look of the line
editor-look-outline = Look of the outline
editor-look-font = Font
editor-look-bold = Bold
editor-look-italic = Italic
editor-look-box-width = Box width (mm)
editor-look-box-height = Box height (mm)
editor-look-no-box = No box
editor-look-color = Colour
editor-look-color-keep = As it is
editor-look-color-black = Black
editor-look-color-purple = Purple
editor-look-color-lower-purple = Lower purple
editor-look-kind = Kind
editor-look-kind-single = Single
editor-look-kind-double = Double
editor-look-kind-dashed = Dashed
editor-look-width = Width (mm)
editor-look-gap = Gap (mm)
editor-look-dash = Dash (mm)
editor-look-corner-radius = Corner radius (mm)
editor-op-add-special = Add special object
editor-op-remove-special = Remove special object
editor-op-set-special-courses = Set courses of special object
editor-op-set-special-text = Change text
editor-op-set-text-style = Change the look of a text object
editor-op-set-line-appearance = Change the look of a line object
editor-op-move-special = Move special object
editor-op-rotate-special = Rotate special object
editor-op-stretch-special = Stretch special object
editor-op-add-class = Add category
editor-op-set-class = Change category
editor-op-remove-class = Remove category
editor-op-add-course = Add course
editor-op-remove-course = Remove course
editor-op-rename-course = Rename course
editor-op-duplicate-course = Duplicate course
editor-op-set-course-controls = Change course controls
editor-op-set-leg = Change leg
editor-op-set-course-details = Change course details
editor-op-place-numbers = Place numbers
editor-op-set-course-number = Set course number
editor-op-accept-finding = Accept finding
editor-op-remove-accepted-finding = Withdraw accepted finding
editor-op-set-rule-profile = Change rule profile
editor-op-set-start-window = Change start window
editor-op-set-event-details = Change event details
editor-op-resolve-sync-conflict = Resolve sync conflict
editor-tool-undo = Undo
editor-tool-redo = Redo
editor-tool-help = Keyboard shortcuts
editor-banner-dismiss = Dismiss
editor-help-title = Keyboard shortcuts
editor-help-close = Close
editor-key-undo = Undo
editor-key-redo = Redo
editor-key-delete = Delete the selected control, bend or special object, or take back the last point of a drawing (focus on the map or the list; undo brings it back)
editor-key-cancel = Cancel the drag, the drawing or the chosen leg, or go back to the select tool
editor-key-select-tool = Select tool
editor-key-control-tool = Place-control tool
editor-key-nudge = Move the selected control by 0.1 mm
editor-key-nudge-big = Move the selected control by 1 mm
editor-key-zoom-in = Zoom in (Ctrl or Cmd with + still zooms the browser)
editor-key-zoom-out = Zoom out
editor-key-fit = Fit the map to the window
editor-key-help = Show this list
editor-confirm-title = Delete control
editor-confirm-used = These courses visit the control. Deleting it removes it from them.
editor-confirm-delete = Delete
editor-swap-title = Swap the codes?
editor-swap-question = Control %FROM% and control %TO% would exchange their codes everywhere, in the courses too.
editor-swap-yes = Swap
editor-move-title = Move the control for which courses?
editor-move-question = Control %CODE% is part of more than one course.
editor-move-all = All courses
editor-move-course = Only in %COURSE%
editor-status-moved-split = Control moved for this course only; it is now control %CODE%.
editor-status-code-swapped = Codes swapped.
editor-cleanup-prune-title = Remove unused controls
editor-cleanup-prune-intro = No course uses these controls. Start and finish stay.
editor-cleanup-prune-none = Every control is used by a course; there is nothing to remove.
editor-cleanup-prune-apply = Remove
editor-cleanup-renumber-title = Number controls
editor-cleanup-renumber-intro = The controls get the codes below, in the order the individual courses visit them. Crossing points keep their code.
editor-cleanup-renumber-none = The controls already have these codes; there is nothing to change.
editor-cleanup-renumber-apply = Renumber
editor-cleanup-start = First code
editor-cleanup-keep-invertible = Also use codes that read as another number when turned
editor-cleanup-change = %FROM% becomes %TO%
editor-status-pruned = Unused controls removed.
editor-status-renumbered = Controls renumbered.
editor-code-warning-too-long = The code has more than 3 characters.
editor-code-warning-leading-zero = The code starts with 0.
editor-code-warning-invertible = The code reads as another number when the flag is turned upside down.
editor-cancel = Cancel
editor-prop-x = X (mm)
editor-prop-y = Y (mm)
editor-prop-delete = Delete control
editor-prop-near-heading = Map objects within 3 mm
editor-prop-near-none = No map objects nearby.
editor-geometry-point = point
editor-geometry-line = line
editor-geometry-area = area
editor-error-number = Enter a number in millimetres, for example 12.5 or 12,5.
editor-error-code = Enter a code of 1 to 64 characters, without spaces.
editor-error-course-name = Enter a name of 1 to 200 characters, without spaces at its ends, that no other course has.
editor-status-code-changed = Code changed.
editor-status-course-renamed = Course renamed.
editor-status-course-duplicated = Course duplicated.
editor-status-placed-crossing = Crossing point placed.
editor-status-placed = Control placed.
editor-status-moved = Control moved.
editor-status-deleted = Control deleted
editor-status-undone = Undone
editor-status-redone = Redone
editor-tree-event = Event
editor-tree-event-settings = Event settings
editor-tree-new-course = New course...
editor-tree-new-class = New category...
editor-new-course-title = New course
editor-new-score-course-title = New score course
editor-new-course-label = Course name
editor-new-class-title = New category
editor-new-class-label = Category name
editor-create = Create
editor-error-class-name = Enter a name of 1 to 200 characters, without spaces at its ends, that no other category has.
editor-error-count = Enter a whole number, for example 120.
editor-prop-print-scale = Planned print scale (1:n)
editor-prop-rule-category = Rule category
editor-prop-starters = Expected starters
editor-prop-discipline = Discipline
editor-prop-date = Date (YYYY-MM-DD)
editor-prop-organizer = Organizer
editor-error-date = Enter a date as YYYY-MM-DD, for example 2026-11-14.
editor-prop-rule-profile = Rule profile
editor-prop-rule-overlays = Overlays (separated by commas)
editor-prop-start-window = Start window (minutes)
editor-prop-delete-course = Delete course
editor-prop-duplicate-course = Duplicate course
editor-duplicate-course-title = Duplicate course
editor-prop-delete-class = Delete category
editor-stop-up = Move up
editor-stop-down = Move down
editor-stop-remove = Remove
editor-stops-empty = The course has no controls yet. Use course mode and click controls on the map.
editor-stops-hint = Alt with the up or down arrow moves the focused stop.
editor-leg-from-start = from the start
editor-leg-after = after stop
editor-status-course-created = Course created.
editor-status-course-changed = Course changed.
editor-status-cleared = These legs lost their bends or tape
editor-status-course-deleted = Course deleted.
editor-status-details-changed = Course details changed.
editor-status-class-added = Category added.
editor-status-class-changed = Category changed.
editor-status-class-deleted = Category deleted.
editor-status-profile-changed = Rule profile changed.
editor-status-event-changed = Event details changed.
editor-status-window-changed = Start window changed.
editor-status-pick-course = Select a course in the tree first.
editor-status-need-start-finish = A new course needs exactly one start and one finish in the event. Place them first.
editor-status-course-mode = Course mode. Click a control to add it before the finish. Click a leg, then a control, to insert it there.
editor-status-leg-picked = Click a control to insert it there. Esc drops the choice.
editor-leg-word = Leg
editor-status-leg-cancelled = Choice of the leg dropped.
editor-key-move-stop = Move the focused stop of a course up or down
error-editor-map = cannot read the map { $file }: { $reason }
error-editor-project-too-large = { $file } is larger than { $limit } MiB. The editor does not open project files that big.
editor-prop-flagging = Flagging
editor-prop-flag-bend = Flagging at bend
editor-flag-none = None
editor-flag-all = Whole leg
editor-flag-beginning = Beginning (B)
editor-flag-end = End (E)
editor-flag-middle = Middle (M)
editor-prop-bends = Bends
editor-prop-bend = Bend
editor-status-leg-selected = Drag the line to add a bend. Drag a bend to move it. Delete removes the selected bend.
editor-status-bend-added = Bend added.
editor-status-bend-moved = Bend moved.
editor-status-bend-removed = Bend removed.
editor-status-flagging-changed = Flagging of the leg changed.
editor-status-flag-removed = Bend removed. Its partial flagging is gone with it.
editor-prop-gaps = Gaps
editor-gap-add = Add gap
editor-gap-same-scale = Same scale
editor-status-gap-added = Gap added. Drag an end to change it. Delete removes the chosen gap.
editor-status-gap-changed = Gap changed.
editor-status-gap-removed = Gap removed.
editor-number-bad-request = The question about the number position is not valid.
editor-number-not-found = The course or the number does not exist.
editor-numbers-heading = Control numbers
editor-numbers-hint = In course mode, drag a number box to place it. Dashed boxes are placed automatically.
editor-numbers-for-all = for all courses
editor-numbers-place = Place numbers
editor-numbers-overwrite = also replace placed numbers
editor-status-number-moved = Number moved.
editor-status-numbers-placed = Numbers placed:
editor-status-number-selected = Drag the number to move it.
editor-prop-source = Placement
editor-number-source-course = set for this course
editor-number-source-central = set for the control in all courses
editor-number-source-auto = automatic
editor-status-number-shadowed = Saved on the control. This course has its own placement for the number, so the box stays.
editor-status-number-clamped = The gap was set to the nearest allowed value, between 0.01 and 10 mm.
editor-special-kind = Kind
editor-special-id = Id
editor-special-text = Text
editor-special-size = Size (mm)
editor-key-special-tool = Special-object tool
editor-key-finish = Finish the line or area being drawn
editor-key-preview = Turn the print preview on or off
editor-prop-points = Points
editor-prop-courses = Courses
editor-prop-courses-all = No course ticked: the object belongs to all courses.
editor-prop-courses-some = The object belongs to the ticked courses only.
editor-prop-delete-special = Delete special object
editor-prop-text = Text
editor-prop-text-size = Size (mm)
editor-prop-text-apply = Apply
editor-prop-transform = Rotate and stretch
editor-prop-rotate = Rotate by (degrees, clockwise)
editor-prop-stretch-x = Stretch x
editor-prop-stretch-y = Stretch y
editor-prop-stretch-lock = Same factor for x and y
editor-prop-transform-no-extent = An object of one point has no centre to turn or stretch about.
editor-status-special-moved = Object moved.
editor-status-special-rotated = Object rotated.
editor-status-special-stretched = Object stretched.
editor-error-special-id = Enter an id of 1 to 200 characters, without spaces at its ends, that no other special object has.
editor-status-special-tool = Special object. Choose a kind, then click on the map.
editor-status-draft-points = points
editor-status-draft-hint = Click to add a point. Enter or a double click finishes, Esc cancels, Delete removes the last point.
editor-status-draft-cancelled = Drawing cancelled.
editor-status-draft-short = Too few points for this kind. Add more.
editor-status-special-added = Special object added.
editor-status-special-deleted = Special object deleted.
editor-status-special-courses = Courses of the special object changed.
editor-status-special-text-changed = Text changed.
editor-symbols-bad-request = The column must be one letter from C to H.
editor-desc-heading = Control description
editor-desc-heading-special = Start and finish description
editor-desc-hint = Arrow keys move, Enter picks a symbol, digits and dots jump to a number.
editor-description-f-text = Text for column F
editor-desc-none = No symbol
editor-desc-loading = Loading symbols.
editor-desc-failed = The symbols could not be loaded.
editor-desc-selected = selected
editor-desc-current = current value:
editor-status-described = Description changed.
editor-severity-error = Error
editor-severity-warning = Warning
editor-severity-hint = Hint
editor-findings-errors = Errors
editor-findings-warnings = Warnings
editor-findings-hints = Hints
editor-findings-open = Show all findings of the event
editor-findings-pending = Checking.
editor-findings-failed = The check could not run.
editor-findings-pick = Select a control, a leg or a course to see its findings. The status bar counts those of the whole event.
editor-findings-accepted = Accepted here
editor-findings-accept = Accept…
editor-findings-remove = Remove acceptance
editor-findings-note = Note
editor-accept-title = Accept finding
editor-accept-label = Why is this fine? The note is saved in the project file, up to 200 characters.
editor-accept-ok = Accept
editor-error-accept-note = Write a note of 1 to 200 characters.
editor-drawer-title = Findings of the event
editor-drawer-close = Close
editor-drawer-findings = Open findings
editor-drawer-accepted = Accepted
editor-drawer-unmatched = Acceptances that match nothing now
editor-drawer-skipped = Not checked
editor-drawer-none = No open findings.
editor-drawer-all-checked = Every rule ran.
editor-status-accepted = Finding accepted.
editor-status-acceptance-removed = Acceptance removed.
editor-status-located = Shown on the map.

editor-export-xml-title = IOF XML
editor-export-ppen-title = Export to Purple Pen
editor-export-ppen-intro = Choose where the Purple Pen file goes.
editor-export-ppen-linked = Linked file
editor-export-ppen-to-linked = Write to the linked file
editor-export-ppen-linked-note = The linked file is updated in place. Undo and redo are cleared afterwards.
editor-export-ppen-download = Download a new file
editor-export-ppen-download-note = A new file from the current project. Nothing is stored in the project.
editor-export-no-link = This event is not linked to a Purple Pen file. The command export --ppen FILE creates one and links it. Until then, download a new file.
editor-export-link-refused = The linked Purple Pen file must end in .ppen and must not be a symbolic link. Nothing was written.
editor-export-ppen-failed = The Purple Pen file could not be written. Either the project does not fit its map, or the existing file is not a readable Purple Pen event. Run the export on the command line to see the details. Nothing was changed.
editor-export-bad-request = The export request is not valid.
editor-import-title = Import a Purple Pen file
editor-import-file = Purple Pen file (.ppen)
editor-import-replace = Replace what the event has now
editor-import-replace-warning = The controls, courses and special objects of this event are replaced by those of the file. Undo and redo are cleared afterwards.
editor-import-has-content = This event already has controls, courses or special objects. Tick Replace to overwrite them.
editor-import-ok = Import
editor-import-no-file = Choose a file first.
editor-import-needs-replace = This event already has controls, courses or special objects. Tick Replace to overwrite them. Nothing was changed.
editor-import-invalid = The file is not a Purple Pen event the editor can read. Nothing was changed.
editor-import-too-large = The file is too large for the editor. Nothing was changed.
editor-import-bad-request = The import request is not valid.
editor-report-title-ppen = Purple Pen export
editor-report-title-import = Purple Pen import
editor-report-close = Close
editor-report-courses = Courses
editor-report-controls = Controls
editor-report-skipped = Courses left out
editor-report-ids = New Purple Pen ids stored
editor-report-patched = The linked file was updated in place.
editor-report-created = A new file was made.
editor-report-linked-now = The file is now linked to the event.
editor-report-notes = Notes
editor-report-no-notes = No notes.
editor-report-xml-no-geo = The map has no usable georeferencing, so the file carries no geographic positions.
editor-report-xml-skipped = Courses left out of the IOF XML (team, relay and score courses)
editor-status-iof-downloaded = IOF XML downloaded.
editor-status-ppen-downloaded = Purple Pen file downloaded.
editor-status-ppen-exported = Purple Pen file written.
editor-status-imported = Purple Pen file imported.
editor-status-exchange-failed = The request failed. Nothing was changed.

editor-sync-warn-title = Before you sync
editor-sync-warn-text = Close this event in Purple Pen before you sync. A later save from Purple Pen drops what the sync added.
editor-sync-warn-hide = Don't show again this session
editor-sync-warn-continue = Continue
editor-sync-title = Sync with Purple Pen
editor-sync-linked = Linked file
editor-sync-checking = Comparing the project with the Purple Pen file…
editor-sync-nothing = Nothing to sync. Both files agree.
editor-sync-changes = Changes
editor-sync-side-ours = courseplan
editor-sync-side-theirs = Purple Pen
editor-sync-side-both = both
editor-sync-conflicts = Conflicts
editor-sync-conflicts-open = open
editor-sync-col-base = Before
editor-sync-col-ours = Courseplan
editor-sync-col-theirs = Purple Pen
editor-sync-keep-ours = Keep courseplan
editor-sync-take-theirs = Take Purple Pen
editor-sync-all-ours = Everything from courseplan
editor-sync-all-theirs = Everything from Purple Pen
editor-sync-all-note = The two "All" buttons sync at once and take that side for every open conflict.
editor-sync-resolve-first = Choose a side for each conflict first. Then Sync is available.
editor-sync-history-note = Undo and redo are cleared after a sync.
editor-sync-run = Sync
editor-sync-run-first = Create the base copy
editor-sync-first-note = The two files agree, but no base copy exists yet. Without it, the next change on either side counts as a conflict. This step writes the base copy and changes nothing else.
editor-sync-close = Close
editor-sync-stale = A stored choice no longer fits because the values changed:
editor-sync-done = Synced.
editor-sync-written-ppen = The Purple Pen file was updated.
editor-sync-written-project = The project was updated.
editor-sync-conflicts-left = Conflicts remain. Nothing was written.
editor-sync-notes = Notes
editor-sync-no-link = This event is not linked to a Purple Pen file. The command export --ppen FILE creates one and links it. Nothing was changed.
editor-sync-link-missing = The linked Purple Pen file does not exist. Nothing was changed.
editor-sync-bad-request = The sync request is not valid.
editor-sync-ppen-invalid = The linked Purple Pen file cannot be synced. It is not a readable Purple Pen event, or it does not fit the map. Open it in Purple Pen to check it. Nothing was changed.
editor-sync-invalid = The merged event would not be valid. Run the sync on the command line to see the details. Nothing was changed.
editor-status-synced = Synced with Purple Pen.
editor-status-conflict-chosen = Choice stored.
editor-status-sync-failed = The sync failed. Nothing was changed.

## List and map commands

cli-help-list = List the controls, courses, special objects or classes of a project, as a table or as JSON
cli-help-list-controls = List the controls with code, kind, position in map millimetres and number placement. With --json the answer is the one of the MCP tool list_controls
cli-help-list-courses = List the courses with kind, start, finish, number of controls, length in kilometres, climb and classes. With --json the answer is the one of the MCP tool list_courses
cli-help-list-specials = List the special objects with id, kind, position and courses. With --json the answer is the one of the MCP tool list_specials
cli-help-list-classes = List the classes with rule category and expected starters. With --json the answer is the one of the MCP tool list_classes
cli-arg-list-controls-json = Print the answer as JSON, the same as the MCP tool gives
cli-arg-list-courses-json = Print the answer as JSON, the same as the MCP tool gives
cli-arg-list-specials-json = Print the answer as JSON, the same as the MCP tool gives
cli-arg-list-classes-json = Print the answer as JSON, the same as the MCP tool gives
cli-help-report = Report on the courses: summary, cross-reference of the controls, leg lengths and load
cli-help-report-courses = Summarize each course: kind, controls, length in kilometres, climb, load and classes. With --json the answer is the one of the MCP tool report_courses
cli-help-report-cross-reference = Show which course visits which control, with the control numbers; x means that a score course lists the control. With --json the answer is the one of the MCP tool report_cross_reference
cli-help-report-leg-lengths = List the legs of the individual courses with their measured length, and the shortest, longest and mean leg of each course. With --json the answer is the one of the MCP tool report_leg_lengths
cli-help-report-load = Add up the expected runners per control and per leg. With --json the answer is the one of the MCP tool report_load
cli-arg-report-courses-json = Print the answer as JSON, the same as the MCP tool gives
cli-arg-report-cross-reference-json = Print the answer as JSON, the same as the MCP tool gives
cli-arg-report-leg-lengths-json = Print the answer as JSON, the same as the MCP tool gives
cli-arg-report-load-json = Print the answer as JSON, the same as the MCP tool gives
cli-help-map = Show the extent of the map and the map objects near a point
cli-help-map-extent = Show the extent of the map content in map millimetres, the scale and the map kind. With --json the answer is the one of the MCP tool map_extent
cli-help-map-near = List the map objects within a radius of a point, nearest first. Points and the radius are in map millimetres of the .omap frame. With --json the answer is the one of the MCP tool map_features_near
cli-arg-map-extent-json = Print the answer as JSON, the same as the MCP tool gives
cli-arg-map-near-at = The point: X,Y in map millimetres
cli-arg-map-near-radius = Search radius in map millimetres, more than 0
cli-arg-map-near-limit = Most objects to list, 1 to 200 [default: 20]
cli-arg-map-near-json = Print the answer as JSON, the same as the MCP tool gives
cli-col-code = code
cli-col-kind = kind
cli-col-position = position
cli-col-number = number
cli-col-name = name
cli-col-start = start
cli-col-finish = finish
cli-col-controls = controls
cli-col-length = km
cli-col-climb = climb m
cli-col-classes = classes
cli-col-first = first number
cli-col-id = id
cli-col-courses = courses
cli-col-category = category
cli-col-starters = starters
cli-col-distance = mm
cli-col-symbol = symbol
cli-col-geometry = geometry
cli-col-part = part
cli-col-title = secondary title
cli-col-load = load
cli-col-hidden = hidden
cli-col-course = course
cli-col-from = from
cli-col-to = to
cli-col-min = min km
cli-col-max = max km
cli-col-mean = mean km
cli-col-without-load = without load
cli-list-empty = nothing to list
cli-list-points = { $count } points
cli-map-kind-point = point
cli-map-kind-line = line
cli-map-kind-area = area
cli-map-extent = extent: { $min } to { $max } mm
cli-map-extent-none = extent: the map has no content
cli-map-scale = scale: 1:{ $scale }
cli-map-near-total = { $count } of { $total } objects shown
cli-map-bad-radius = { $value } is not a radius; give a number of map millimetres above 0, with a dot as decimal separator
cli-arg-event-start-window-none = Remove the start window instead of setting it
cli-event-start-window-removed = removed the start window
cli-event-date-set = set the date to { $value }
cli-event-date-removed = removed the date
cli-event-organizer-set = set the organizer to { $value }
cli-event-organizer-removed = removed the organizer
error-model-link-to-unknown-control = course { $course } has a link between { $a } and { $b }, but { $code } is not one of its controls
error-model-link-to-itself = course { $course } links control { $code } to itself
error-model-duplicate-link = course { $course } links { $a } and { $b } more than once
error-model-link-branches = course { $course } links control { $code } to more than two controls; links must form chains
error-model-score-setting-out-of-range = score setting { $what } is out of range: { $reason }
word-score-problem-must-be-1-to-9 = must be 1 to 9
word-score-problem-must-be-more-than-0 = must be more than 0
word-score-problem-low-is-above-high = low is above high
word-score-problem-must-not-exceed-100 = must not exceed 100
error-model-link-cycle = course { $course } links { $a } and { $b }, which closes a loop; links must form chains
word-score-problem-must-be-below-the-good-pace = must be below the good pace
word-score-problem-must-be-0-to-10 = must be 0 to 10
word-score-problem-must-be-20-to-300 = must be 20 to 300
word-score-problem-must-be-50-to-2000 = must be 50 to 2000
word-score-problem-must-be-0-to-200 = must be 0 to 200
word-score-problem-must-not-start-below-the-good-band = must not start below the good band

## Score courses (ADR 0067)

word-what-link = link
error-edit-score-course = course { $course } is a score course; this change works on individual courses only
error-edit-not-score-course = course { $course } is not a score course
error-edit-value-disagrees = control { $code } carries the value { $expected } in its code, not { $value }; change the code instead, and the value follows
error-edit-code-carries-no-value = the code of control { $code } carries no value; give one
error-edit-duplicate-score-control = control { $code } appears twice in the score course
error-edit-bad-time-limit = the time limit must be at least 1 minute
error-edit-value-max-below-control = The highest value cannot be { $value_max }: control { $code } is worth { $value }. Recode or remove that control first.
error-score-unreachable = no route from ({ $from_x }, { $from_y }) to ({ $to_x }, { $to_y }) on this map
error-score-start-unreachable = the start at ({ $x }, { $y }) cannot be reached: it lies in a blocked area
error-score-finish-unreachable = the finish at ({ $x }, { $y }) cannot be reached: it lies in a blocked area
error-score-start-finish-too-far = The start at ({ $start_x }, { $start_y }) and the finish at ({ $finish_x }, { $finish_y }) are { $metres } m apart. A generated course allows at most { $limit } m. Move one of them or raise the setting start_finish_max_m (score settings --start-finish-max).
error-score-end-too-close-to-map-edge = The { $kind ->
        [start] start
       *[finish] finish
    } at ({ $x }, { $y }) is { $metres } m from the edge of the mapped area. A generated course needs at least { $limit } m. Move it inward or lower the setting map_margin_m (score settings --map-margin).
error-score-map-empty = the map has no objects, so there is nothing to search routes on
error-score-bad-route-setting = route setting { $name } is out of range: { $value }
error-score-grid-too-large = the map would need { $cells } raster cells, more than the limit of { $limit }
error-score-code-space-exhausted = only { $limit } free codes are left for the controls asked for
error-score-value-space-exhausted = only { $limit } free codes carry the value { $value }; more controls of that value were asked for
error-score-bad-value = a point value must lie from 1 to { $value_max }, not { $value }
error-score-positions-mismatch = { $values } values but { $coords } positions were given
error-score-link-does-not-fit = the link between controls { $a } and { $b } does not fit the time limit
error-score-bad-link = the link between controls { $a } and { $b } names a control that does not exist or the same control twice
error-score-link-end-not-candidate = an end of the requested link { $link } lies on no candidate
error-score-links-not-a-chain = the links at control { $control } do not form a chain: a control may have at most two links and they may not close a ring
error-score-link-tour-not-found = no tour was found that holds every link within the time limit; the link between controls { $a } and { $b } fits worst. The search is not exhaustive for larger courses, so this is no proof
mcp-error-no-score-settings-change = nothing to change; give at least one of value_max, good_pace_s_per_km, very_good_pace_s_per_km, good_band_percent, very_good_band_percent, band_tolerance_percent, mix_hard_percent, seed, value1_min_m, min_gap_m, max_reach_m, auto_reach, high_value_gap_m, dead_end_max_m, start_finish_max_m and map_margin_m
mcp-error-no-score-course-change = nothing to change; give time_limit_min, penalty_per_min, no_penalty or score_column
mcp-error-bad-score-column = the description column "{ $value }" is not known; use a, b, h or none
mcp-error-score-code-empty = a control of a score course needs a code
mcp-tool-add-score-course = Add a score course without controls, from a start, a finish and a time limit in minutes. Without a penalty the course has no stored penalty and uses the default: the highest control value of the course, at least value_max, so a minute over never pays off. Returns name, time_limit_min, penalty_per_min and penalty_is_default. Add the controls with set_score_controls.
mcp-tool-set-score-controls = Replace the controls of a score course, in any order. Each entry has a code and may have a value. Without a value the code gives it: the second digit of a two-digit code, the last digit of a longer one. A value that differs from the code is refused, and so is a value outside 1 to value_max. A control needs a code and may appear once, and a control that a link names cannot be dropped. A default penalty follows the controls on its own. Returns name, controls with code and value, penalty_per_min and penalty_is_default.
mcp-tool-set-control-value = Set the value of one control of a score course. The code carries the value, so only the value of the code is accepted; to give a control another value, change its code with set_control_code, and the value follows. The call repairs a stored value that no longer matches its code. Returns name, code and value.
mcp-tool-add-score-link = Require two controls of a score course to be run directly one after the other, in either direction. A runner who does not is disqualified. Both controls must be in the course, a control takes at most two links, and links may not close a ring. Returns name, a, b and links, all links of the course.
mcp-tool-remove-score-link = Remove the link between two controls of a score course; either order matches. Returns name, a, b and links, the links that remain.
mcp-tool-set-score-settings = Change the score settings that all score courses of the event share: value_max (highest point value, 1 to 9), good_pace_s_per_km and very_good_pace_s_per_km (seconds per kilometre), good_band_percent and very_good_band_percent (target bands as [low, high] percent; the good runner scores that share of all points, the very good runner finishes after that share of the limit), band_tolerance_percent (percentage points outside a band that still count as near the target, 0 to 10), mix_hard_percent (share of hard controls), seed (fixes the draft search), value1_min_m (nearest distance of any control to start and finish, in metres), min_gap_m (least distance between two controls, at least 100 m), max_reach_m (farthest distance from the start; auto_reach returns it to a quarter of the ground the good runner covers in the time limit), high_value_gap_m (least distance between two high-valued controls), dead_end_max_m (farthest walk into a dead end that a control may need, 20 to 300 m, default 60), start_finish_max_m (farthest distance between start and finish of a generated course, 50 to 2000 m, default 400) and map_margin_m (least distance of start, finish and controls from the edge of the mapped area, 0 to 200 m, default 50). The last three also steer check, which warns, hints or reports an error. Fields not given stay as they are. Returns all settings.
mcp-tool-set-score-course-details = Change the time limit in minutes, the penalty per started minute or the description column that shows the points (score_column: a, b, h or none) of a score course. penalty_per_min stores a penalty; no_penalty goes back to the default, the highest control value of the course, at least value_max. Returns name, time_limit_min, penalty_per_min and penalty_is_default.
mcp-param-time-limit-min = Time limit in minutes, at least 1
mcp-param-penalty-per-min = Points deducted per started minute over the limit [default: the highest control value of the course, at least value_max]
mcp-param-set-score-course-details-time-limit-min = Time limit in minutes, at least 1 [default: unchanged]
mcp-param-set-score-course-details-penalty-per-min = Points deducted per started minute over the limit [default: unchanged]
mcp-param-set-score-course-details-no-penalty = Go back to the default penalty, the highest control value of the course, at least value_max [default: false]
mcp-param-set-score-course-details-score-column = The description column that shows the points of the controls: a, b, h or none [default: a]
mcp-param-set-score-controls-controls = The controls of the course, each an object with code and an optional value
mcp-param-set-score-controls-value = Points of the control [default: the value the code carries]
mcp-param-value = Points of the control, from 1 to the highest value of the event
mcp-param-a = One control of the link, a code
mcp-param-b = The other control of the link, a code
mcp-param-value-max = Highest point value, 1 to 9
mcp-param-good-pace-s-per-km = Pace of a good runner in seconds per kilometre
mcp-param-very-good-pace-s-per-km = Pace of a very good runner in seconds per kilometre, below the pace of a good runner
mcp-param-good-band-percent = Target band of the good runner as [low, high], the share of all points in percent [default: 87 and 93]
mcp-param-very-good-band-percent = Target band of the very good runner as [low, high], the finish as a share of the time limit in percent [default: 95 and 100]
mcp-param-band-tolerance-percent = Percentage points outside a band that still count as near the target, 0 to 10 [default: 3]
mcp-param-mix-hard-percent = Share of hard controls in the mix, 0 to 100 percent
mcp-param-seed = Seed of the draft search; the same seed gives the same draft
cli-help-score = Edit score courses: controls with values, mandatory links, settings
cli-help-score-controls = Replace the controls of a score course. Each control is a code, optionally followed by = and its value; without a value the code gives it
cli-help-score-value = Set the value of one control of a score course. The code carries the value, so only that value is accepted; change the code to change the value
cli-help-score-link = Add or remove mandatory links of a score course
cli-help-score-link-add = Require two controls to be run directly one after the other, in either direction
cli-help-score-link-remove = Remove the link between two controls
cli-help-score-settings = Change the score settings of the event
cli-help-score-course = Change a score course
cli-help-score-course-set = Change the time limit, the penalty or the points column of a score course; --no-penalty goes back to the default penalty
cli-arg-score-controls-codes = Controls separated by commas, for example 31,42 or 31=1,42=2
cli-arg-score-value-value = Points of the control
cli-arg-score-json = Print the answer as JSON, the same as the MCP tool gives
cli-arg-score-link-a = One control of the link
cli-arg-score-link-b = The other control of the link
cli-arg-score-settings-value-max = Highest point value, 1 to 9
cli-arg-score-settings-good-pace = Pace of a good runner, in seconds per kilometre or as m:ss
cli-arg-score-settings-very-good-pace = Pace of a very good runner, in seconds per kilometre or as m:ss
cli-arg-score-settings-good-band = Target band of the good runner, the share of all points in percent, as MIN-MAX [default: 87-93]
cli-arg-score-settings-very-good-band = Target band of the very good runner, the finish as a share of the limit in percent, as MIN-MAX [default: 95-100]
cli-arg-score-settings-band-tolerance = Percentage points outside a band that still count as near the target, 0 to 10 [default: 3]
cli-arg-score-settings-mix-hard = Share of hard controls in the mix, 0 to 100 percent
cli-arg-score-settings-seed = Seed of the draft search
cli-arg-score-settings-value1-min = Nearest distance in metres of any control to start and finish, so value 1 starts there
cli-arg-score-settings-min-gap = Least distance in metres between two controls, at least 100
cli-arg-score-settings-max-reach = Farthest distance in metres of a control from the start
cli-arg-score-settings-auto-reach = Reach from the time limit: a quarter of the ground the good runner covers
cli-arg-score-settings-high-value-gap = Least distance in metres between two high-valued controls
cli-arg-score-settings-dead-end-max = Farthest walk in metres into a dead end that a control may need, 20 to 300 [default: 60]
cli-arg-score-settings-start-finish-max = Farthest distance in metres between start and finish of a generated course, 50 to 2000 [default: 400]
cli-arg-score-settings-map-margin = Least distance in metres from start, finish and controls to the edge of the mapped area, 0 to 200 [default: 50]
cli-score-reach-automatic = automatic
mcp-param-value1-min-m = Nearest distance in metres of any control to start and finish
mcp-param-min-gap-m = Least distance in metres between two controls, at least 100
mcp-param-max-reach-m = Farthest distance in metres of a control from the start
mcp-param-auto-reach = true returns the reach to automatic: a quarter of the ground the good runner covers in the time limit
mcp-param-dead-end-max-m = Farthest walk in metres into a dead end that a control may need, 20 to 300 [default: 60]. Draft and suggest leave out deeper sites; check warns about deeper controls.
mcp-param-start-finish-max-m = Farthest distance in metres between start and finish of a generated course, 50 to 2000 [default: 400]. A draft refuses a farther pair; check gives a hint for a farther one.
mcp-param-map-margin-m = Least distance in metres from start, finish and controls to the edge of the mapped area, 0 to 200 [default: 50]. Draft and suggest keep to it; check reports a closer one as an error.
mcp-param-high-value-gap-m = Least distance in metres between two high-valued controls (the upper 40 percent of the values)
editor-score-value1-min = Value 1 from (m)
editor-score-min-gap = Controls apart (m)
editor-score-max-reach = Reach from start (m, empty: automatic)
editor-score-high-value-gap = High values apart (m)
editor-score-dead-end-max = Deepest dead end (m)
editor-score-start-finish-max = Start to finish at most (m)
editor-score-map-margin = Distance from map edge (m)
cli-arg-score-course-set-time-limit = Time limit in minutes
cli-arg-score-course-set-penalty = Points deducted per started minute over the limit
cli-arg-score-course-set-no-penalty = Go back to the default penalty, the highest control value of the course, at least the highest value of the event
cli-arg-score-course-set-column = The description column that shows the points of the controls: a, b, h or none
cli-arg-course-add-kind = Kind of course, individual or score
cli-arg-course-add-time-limit = Time limit in minutes; required for a score course
cli-arg-course-add-json = Print the answer as JSON, the same as the MCP tool gives
cli-arg-course-add-penalty = Points deducted per started minute over the limit [default: the highest control value of the course, at least the highest value of the event]
cli-score-course-added = added score course { $name }: { $limit } minutes, { $penalty } points per minute over the limit{ $default ->
    [yes] { " " }(the default)
   *[no] { "" }
}
cli-score-controls = { $name }: { $count } controls, { $total } points ({ $list })
cli-score-value = control { $code } of { $name } is worth { $value } points
cli-score-link-added = linked { $a } and { $b } in { $name }
cli-score-link-removed = removed the link between { $a } and { $b } in { $name }
cli-score-settings = score settings: highest value { $value_max }, good runner { $good } s/km, very good runner { $very_good } s/km, good runner band { $good_band } percent, very good runner band { $very_good_band } percent, tolerance { $tolerance } percentage points, { $mix_hard } percent hard controls, seed { $seed }, value 1 from { $value1_min } m, controls { $min_gap } m apart, high values { $high_gap } m apart, reach { $reach }, deepest dead end { $dead_end } m, start to finish at most { $start_finish } m, { $map_margin } m from the map edge
cli-score-course-set = { $name }: { $limit } minutes, { $penalty } points per minute over the limit{ $default ->
    [yes] { " " }(the default)
   *[no] { "" }
}
cli-score-bad-band = { $value } is not a band; write two whole percentages, the low one first, such as 87-93
cli-score-bad-pace = { $value } is not a pace; give seconds per kilometre, such as 250, or minutes and seconds, such as 4:10
cli-score-bad-control = { $value } is not a control with a value; write the code, or the code, = and the value, such as 31 or 31=1
cli-course-add-score-only = --time-limit and --penalty belong to --kind score
cli-course-add-needs-time-limit = a score course needs --time-limit
cli-course-add-individual-only = --controls, --classes, --climb and --print-scale do not apply to --kind score; set the controls with score controls and the classes with course set
editor-op-add-score-course = Add score course
editor-op-set-score-controls = Change score controls
editor-op-set-control-value = Set control value
editor-op-add-score-link = Add link
editor-op-remove-score-link = Remove link
editor-op-reject-site = Reject site
editor-op-unreject-site = Take back rejection
editor-op-set-score-settings = Change score settings
editor-op-set-score-course-details = Change score course details
editor-op-add-fork = Add fork
editor-op-add-loop = Add loop
editor-op-set-branch = Change branch
editor-op-remove-split = Remove fork or loop
score-near-suffix = That is within the tolerance of { $tolerance } percentage points, so it counts as near the target.
score-miss-good-below = The good runner scores { $percent } percent of all points, { $miss } percentage points below the band of { $low } to { $high } percent. The set is too long for the limit.
score-miss-good-above = The good runner scores { $percent } percent of all points, { $miss } percentage points above the band of { $low } to { $high } percent. The set is too short for the limit.
score-miss-very-good-misses = The very good runner cannot take every control within the limit. { $missing } points, { $miss } percent of all points, stay out of reach.
score-miss-very-good-over = The very good runner needs { $percent } percent of the limit for every control, { $miss } percentage points too much.
score-miss-very-good-early = The very good runner takes every control and finishes after { $percent } percent of the limit, { $miss } percentage points before the band of { $low } to { $high } percent.
score-draft-best = The closest attempt has { $count } controls worth { $points } points.
score-draft-hint-limit-up = A longer time limit would help.
score-draft-hint-limit-down = A shorter time limit would help.
score-draft-hint-more-candidates = The map offers too few suitable sites for this limit. More map features, or a shorter limit, would help.
score-draft-hint-code-space = The map has enough sites, but the free codes run out first. Raise the highest value in the score settings (9 at most), or free codes on the map.
score-draft-hint-faster-profile = The good runner scores too few points. A faster pace for the good runner in the score settings would help.
score-draft-hint-impossible = No change of limit or pace helps with these inputs. Check the start, the finish and the links.
mcp-error-score-no-start = the event has no start; add one with add_special first
mcp-error-score-no-finish = the event has no finish; add one with add_special first
mcp-error-score-bad-distance = { $value } is not a distance; give map millimetres, zero or more
mcp-error-score-draft-ends = the score course { $name } has its own start and finish; leave start and finish out or name the ones it has
mcp-tool-score-suggest = Suggest control sites for a score course from the map, ranked by route choice. Each candidate has a position in map millimetres, the symbol code of its feature, route_choice and difficulty from 0 to 1, effort_s (seconds from the start for the good runner) and the suggested value. Writes nothing. Takes seconds on a large map. Start and finish default to those of the named course, else to the first of each in the event; ends that lie in a blocked area are refused.
mcp-tool-score-draft = Draft a score course: a set of controls with values and codes so that the good runner scores about 90 percent of all points within the time limit and the very good runner takes every control and finishes just under the limit. Writes nothing unless apply is true; then it creates the score course or replaces the controls of an existing score course, and a course of another kind is refused. links names pairs of positions, each taken from score_suggest, to be run one directly after the other. The bands are targets with a tolerance (settings good_band_percent, very_good_band_percent and band_tolerance_percent). The answer length.state says in_band, near (within the tolerance, a success, with the deviation named in length.issues) or missed; a draft that misses comes back as an error naming each miss with its size, and what would help. Takes seconds.
mcp-tool-score-length = Analyse the length of an existing score course: the best round trips of the good and the very good runner within the limit, the share of points and of the limit, and each deviation from the bands with its size. length.state is in_band, near (within the tolerance) or missed. Reports only; never changes the course.
mcp-param-reject-site-at = Position of the site to reject, in map millimetres at map scale; a candidate from score_suggest has one. A site within 3 m of a rejected one counts as the same
mcp-param-unreject-site-at = Position of the site whose rejection is taken back, in map millimetres at map scale; every rejected site within 3 m of it goes
mcp-param-score-suggest-limit = Most candidates to return [default: 60, at most 200]
mcp-param-score-suggest-min-distance-mm = Smallest distance in map millimetres between candidates, controls, start and finish [default: 15 m on the ground at 1:4000 and larger scales, else 30 m]
mcp-param-score-suggest-course = Name of a score course. Its start and finish are used; a start or finish id given as well wins
mcp-param-score-suggest-start = Id of the start special object [default: the first start]
mcp-param-score-suggest-finish = Id of the finish special object [default: the first finish]
mcp-param-score-draft-start = Id of the start special object of a new course [default: the first start]
mcp-param-score-draft-finish = Id of the finish special object of a new course [default: the first finish]
mcp-param-score-draft-links = Pairs of positions to run one directly after the other, each end the position of a candidate from score_suggest
mcp-param-score-draft-a = One end of the link, a position in map millimetres
mcp-param-score-draft-b = The other end of the link, a position in map millimetres
mcp-param-score-draft-apply = Write the draft as the score course [default: false, the draft is only returned]
editor-op-score-draft = Draft score course
editor-op-score-apply-draft = Apply score draft
editor-score-heading = Score course
editor-score-limit = Time limit (minutes)
editor-score-column = Points shown in column
editor-score-column-none = not shown
editor-score-penalty = Penalty per minute over
editor-score-penalty-default = Default penalty
editor-score-controls = Controls and values
editor-score-col-code = Code
editor-score-col-value = Value
editor-score-col-choice = Route choice
editor-score-col-difficulty = Difficulty
editor-score-col-effort = From start (s)
editor-score-links = Mandatory links
editor-score-links-none = No links.
editor-score-link-hint = A link is drawn as a dashed line between its two controls.
editor-score-link-remove = Remove link
editor-score-link-add = Add link
editor-score-link-a = First control
editor-score-link-b = Second control
editor-score-rejected = Rejected sites
editor-score-rejected-none = No rejected sites.
editor-score-unreject = Take back
editor-score-status-unrejected = Rejection taken back. The site may come up again.
editor-score-settings = Runners and mix (all score courses)
editor-score-value-max = Highest value
editor-score-good-pace = Good runner pace (s per km)
editor-score-very-good-pace = Very good runner pace (s per km)
editor-score-mix-hard = Hard controls (percent)
editor-score-seed = Seed of the draft
editor-score-good-band-low = Good runner target from (percent of all points)
editor-score-good-band-high = Good runner target to (percent of all points)
editor-score-very-good-band-low = Very good runner target from (finish, percent of the limit)
editor-score-very-good-band-high = Very good runner target to (finish, percent of the limit)
editor-score-band-tolerance = Tolerance around the targets (percentage points)
editor-score-suggest = Suggest controls
editor-score-draft = Draft course
editor-score-length-run = Check length
editor-score-forest-note = Suggest, draft and length are not available on a forest map: the route search knows neither elevation nor vegetation speed. Controls, values and links can be set by hand.
editor-score-apply = Apply draft
editor-score-discard = Discard
editor-score-accept = Accept
editor-score-working = Working. This can take several seconds.
editor-score-candidates = Candidates
editor-score-candidates-hint = Candidates and drafts are drawn as dashed circles with their value. They are not saved until you accept or apply them.
editor-score-no-code-hint = Some candidates have no free code, because the codes for their value are used up. Raise the highest value or remove controls.
editor-score-no-code = No free code
editor-score-draft-result = Draft
editor-score-draft-hard = Hard controls (actual / wanted)
editor-score-length-heading = Length report
editor-score-good = Good runner, points
editor-score-good-share = Good runner, share of all points
editor-score-very-good = Very good runner, points
editor-score-very-good-share = Very good runner, finish (percent of the limit)
editor-score-bands-ok = Both runners are inside the bands.
editor-score-bands-near = Every runner is in the band or near the target, within the tolerance.
editor-score-bands-missed = A band is missed.
editor-score-discarded = The project changed outside the editor. Candidates and the draft are discarded.
editor-score-status-suggested = Candidates found.
editor-score-status-drafted = Draft ready. The course stays as it is until you apply it.
editor-score-status-applied = Draft applied.
editor-score-status-length = Length checked.
editor-score-status-accepted = Control added to the course.
editor-score-no-course-mode = Course mode edits individual courses. Use the Score panel for this course.
editor-forks-heading = Forks and loops
editor-forks-none = No forks or loops.
editor-forks-fork = Fork
editor-forks-loop = Loop
editor-forks-branch = Branch
editor-forks-body = Body
editor-forks-change = Change
editor-forks-remove = Remove
editor-forks-place = Place
editor-forks-from-start = Directly behind the start
editor-forks-after = Behind stop
editor-forks-codes = Controls
editor-forks-codes-hint = Codes separated by commas. For a fork, a semicolon separates the branches, for example 32,33; 34.
editor-forks-add-fork = Add fork
editor-forks-add-loop = Add loop
editor-forks-changed = Forks and loops changed.
editor-forks-dropped = Forks and loops changed. The course no longer keeps the bends, gaps, number placements and marks of its stops.
editor-forks-no-course-mode = Course mode edits individual courses. Use the Forks panel for this course.
editor-tree-new-score-course = New score course...
editor-status-score-created = Score course created.
cli-help-score-suggest = Suggest control sites for a score course, ranked by route choice. Writes nothing. Takes seconds on a large map. With --json the answer is the one of the MCP tool score_suggest
cli-help-score-draft = Draft a score course so that both runner profiles reach the target bands, within the tolerance. Writes only with --apply. A draft that misses a band beyond the tolerance exits with 1 and names each miss; a draft near the target exits with 0 and names the deviation. With --json the answer is the one of the MCP tool score_draft
cli-help-score-length = Analyse the length of a score course and report each deviation from the bands. Changes nothing. With --json the answer is the one of the MCP tool score_length
cli-arg-score-suggest-limit = Most candidates, at most 200 [default: 60]
cli-arg-score-suggest-min-distance = Smallest distance between candidates in map millimetres [default: from the map scale]
cli-arg-score-suggest-course = Score course whose start and finish are used; --start and --finish win [default: the first start and finish]
cli-arg-score-suggest-start = Id of the start special object [default: the first start]
cli-arg-score-suggest-finish = Id of the finish special object [default: the first finish]
cli-arg-score-draft-time-limit = Time limit in minutes
cli-arg-score-draft-start = Id of the start special object of a new course [default: the first start]
cli-arg-score-draft-finish = Id of the finish special object of a new course [default: the first finish]
cli-arg-score-draft-link = Two positions of candidates, X,Y;X,Y in map millimetres, to run one directly after the other; repeat for more links
cli-help-score-reject = Reject a candidate site so that suggest and draft leave it out. The rejection is stored in the project file; a site within 3 m counts as the same one. With --json the answer is the one of the MCP tool reject_site
cli-help-score-unreject = Take back the rejection of a site. With --json the answer is the one of the MCP tool unreject_site
cli-arg-score-reject-at = The site to reject: X,Y in map millimetres, for example a position from score suggest
cli-arg-score-unreject-at = The site to take back: X,Y in map millimetres
cli-score-rejected = rejected the site at { $at }; { $count } rejected in all
cli-score-rejected-already = the site at { $at } was rejected already; { $count } rejected in all
cli-score-unrejected = took back the rejection at { $at }; { $count } left
mcp-tool-reject-site = Reject a candidate site of score_suggest, so that score_suggest and score_draft leave it out from now on. The rejection is stored in the project file. Pass at, the position of the site in map millimetres; a site within 3 m of a rejected one counts as the same. A site that is rejected already changes nothing. Returns at, added (false when it was rejected already) and rejected_sites, the number of rejected sites. A control that stands at the site stays where it is.
mcp-tool-unreject-site = Take back the rejection of a site, so that score_suggest and score_draft may offer it again. Pass at, the position in map millimetres; every rejected site within 3 m of it goes. A site that is not rejected is an error. Returns at, removed and rejected_sites, the number of rejected sites that remain.
editor-score-col-actions = Actions
editor-score-reject = Reject
editor-score-reject-title = Leave this site out of every later list of candidates
editor-score-status-rejected = Site rejected. It will not come up again.
cli-arg-score-draft-apply = Write the draft as the score course; a course of that name is replaced if it is a score course
cli-score-suggest = { $count ->
    [one] 1 candidate
   *[other] { $count } candidates
}, best route choice first
cli-score-suggest-line = { $at }  { $symbol }  value { $value }, route choice { $choice }, difficulty { $difficulty }, { $effort } s from the start
cli-score-draft = draft of score course { $name }: { $count } controls, { $points } points; nothing written, use --apply to write it
cli-score-draft-applied = wrote score course { $name }: { $count } controls, { $points } points
cli-score-draft-control = { $code }  value { $value }  at { $at }
cli-score-length = { $name }: { $count } controls, time limit { $limit } minutes
cli-score-length-good = good runner: { $points } of { $all } points, { $percent } percent (band { $low } to { $high } percent)
cli-score-length-very-good = very good runner: { $points } points, finishes after { $percent } percent of the limit (band { $low } to { $high } percent)
cli-score-length-ok = both runners are inside the bands
cli-score-length-near = every runner is in the band or within the tolerance of { $tolerance } percentage points: near the target, no miss
cli-score-bad-link-ends = { $value } is not a link; write two positions as X,Y;X,Y
cli-score-bad-distance = { $value } is not a distance; give map millimetres, zero or more
mcp-error-interrupted = the operation was interrupted before it finished
error-score-unknown-course = course { $course } does not exist
error-score-not-a-score-course = course { $course } is not a score course
error-score-unknown-control = the course names control { $code }, which the event does not have
cli-arg-export-csv = Write the controls of a score course as CSV with code, value and position in map millimetres; needs --course. An existing file is replaced
cli-arg-export-sheet = Write the evaluation sheet of a score course as Markdown; needs --course. An existing file is replaced
cli-arg-export-course = The score course for --csv and --sheet
export-needs-course = --csv and --sheet need --course NAME, the score course to write
export-csv-written = wrote the control list of { $course } to { $path }
export-sheet-written = wrote the evaluation sheet of { $course } to { $path }
mcp-tool-export-score-csv = Write the controls of a score course as CSV. Takes project, course and path, the file to write, which ends in .csv; an existing file is replaced. The first row is the header code,value,x_mm,y_mm. Positions are map millimetres at map scale with y pointing down, written with a dot. Rows are ordered by code. Returns path, course and controls, the number of rows. A course that is not a score course is refused.
mcp-tool-export-score-sheet = Write the evaluation sheet of a score course as a Markdown file that prints well. Takes project, course and path, the file to write, which ends in .md; an existing file is replaced. The sheet names the time limit, the penalty per started minute, the rule that the faster runner wins on equal points, the mandatory links with the rule that a runner who does not run a link directly is disqualified, and every control with its value. Returns path and course. A course that is not a score course is refused.
mcp-param-export-score-csv-path = The file to write, an absolute path or one starting with ~, ending in .csv
mcp-param-export-score-sheet-path = The file to write, an absolute path or one starting with ~, ending in .md
mcp-param-export-score-csv-course = Name of the score course
mcp-param-export-score-sheet-course = Name of the score course
mcp-error-not-csv = { $path } does not end in .csv; name a .csv file
mcp-error-not-md = { $path } does not end in .md; name a .md file
score-sheet-title = Evaluation sheet for { $course }
score-sheet-event = Event: { $title }
score-sheet-time-limit = Time limit: { $minutes ->
    [one] 1 minute
   *[other] { $minutes } minutes
}
score-sheet-penalty = Penalty: { $points ->
    [one] 1 point
   *[other] { $points } points
} for each started minute over the limit
score-sheet-penalty-default = Penalty: { $points ->
    [one] 1 point
   *[other] { $points } points
} for each started minute over the limit. The course sets no penalty, so this is the default.
score-sheet-tie = Equal points: the faster runner wins.
score-sheet-total = Points in all: { $points } on { $count ->
    [one] 1 control
   *[other] { $count } controls
}
score-sheet-links-heading = Mandatory links
score-sheet-no-links = This course has no mandatory links.
score-sheet-links-rule = A link is two controls that a runner visits directly one after the other, in either order. A runner who does not run a link directly is disqualified.
score-sheet-col-first = First control
score-sheet-col-second = Second control
score-sheet-controls-heading = Controls
score-sheet-col-code = Code
score-sheet-col-value = Value
export-course-unused = --course applies only with --csv or --sheet; --iof-xml and --ppen take no course

## update (ADR 0076)

cli-warning-line = warning: { $text }
cli-help-update = Install a newer freemapper-courseplan from the GitHub releases, after asking. A build from source says how to update it instead
cli-help-update-exit-codes =
    Exit code 0: done, or this version is current.
    Exit code 1: the update failed.
    Exit code 2: wrong call, for example an unknown option.
    Exit code 10: with --check, a newer version exists.
cli-arg-update-check = Only check. Exit code 10 when a newer version exists, 0 when this one is current
cli-arg-update-yes = Install without asking. Needed when the input is not a terminal
cli-arg-update-version = Install this version (x.y.z) instead of the newest one, also an older one
cli-arg-update-rollback = Go back to the version the last update replaced
cli-arg-update-mode = Store what the daily check does when it finds a newer version (default notify). Works in every build, because it only writes the setting
update-source-build = This freemapper-courseplan was built from source. Update it with git pull and cargo build --release --locked.
update-current = freemapper-courseplan { $version } is up to date.
update-available = freemapper-courseplan { $new } is available (you have { $old }), released { $released }.
update-details =
    Release notes: { $notes }
    Download: { $size } MB
update-decimal-separator = .
update-ask = Install it now? [y/N]
update-not-installed = Nothing was installed.
update-needs-yes = the input is not a terminal, so freemapper-courseplan cannot ask before installing; run freemapper-courseplan update --yes to install without asking
update-installing = downloading and checking freemapper-courseplan { $version }
update-done = freemapper-courseplan updated from { $old } to { $new }. Release notes: { $notes }
update-mcp-restart = A running MCP server keeps the old version until the AI assistant restarts it.
update-rolled-back = Went back to freemapper-courseplan { $version }. The version you left is kept as { $path }.
update-not-writable = cannot write to the program folder { $path }, and freemapper-courseplan does not ask for administrator rights. Unpack the new release there by hand, or move freemapper-courseplan to a folder you can write to.
update-too-old = freemapper-courseplan { $new } cannot be installed by the self-update of { $old }; install { $needed } or newer by hand, see { $notes }
update-busy = another update or rollback is running in the program folder (lock file { $path }); wait for it to finish and try again
update-bad-signature = the release could not be verified ({ $error }); nothing was installed
update-check-bad-signature = the newest freemapper-courseplan release could not be verified ({ $error }); nothing was installed
update-no-manifest = the newest release cannot install itself (it has no update manifest); download it from { $page }
update-no-manifest-version = release { $version } does not exist or cannot install itself (it has no update manifest); see { $page }
update-no-asset = the release has no program for this system ({ $platform }); nothing was installed
update-no-previous = there is no previous version to go back to ({ $path } is missing)
update-failed = the update failed: { $error }
update-mode-set = Update mode set to { $mode } in { $path }.
update-mode-env = FREEMAPPER_COURSEPLAN_UPDATE={ $value } overrides this setting while it is set.
update-mode-failed = could not write { $path }: { $error }
update-notice = freemapper-courseplan { $new } is available (you have { $old }). Update with: freemapper-courseplan update
update-applies-next-start = The new version applies from the next start of freemapper-courseplan.
update-install-failed = freemapper-courseplan { $new } was not installed: { $error }
update-no-config-dir = no configuration folder on this system; set FREEMAPPER_COURSEPLAN_CONFIG_DIR
update-mcp-note = Note for the person: freemapper-courseplan { $new } is available (this is { $old }). Ask them before calling install_update.
update-mcp-needs-confirm = nothing was installed; ask the person first and call install_update with confirm: true once they agree
update-mcp-note-manual = Note for the person: freemapper-courseplan { $new } is available (this is { $old }), but install_update cannot install it. Install { $needed } or newer by hand, see { $notes }
update-mcp-note-bad-signature = Note for the person: the newest freemapper-courseplan release could not be verified ({ $error }); nothing was installed. Tell them, and do not install it some other way.
update-mcp-restart-now = Restart the freemapper-courseplan MCP server now; it still runs the old version.
mcp-tool-check-update = Whether a newer freemapper-courseplan release exists, with its version, release date, release notes and download size, or that this one is up to date. Installs nothing.
mcp-tool-install-update = Install the newest freemapper-courseplan release over this program. Call it only after the person agreed, with confirm true. The new version applies once the assistant restarts the freemapper-courseplan server.
mcp-param-install-update-confirm = true once the person agreed to install the newer version; without it nothing is installed.
update-editor-notice = freemapper-courseplan { $version } is available (you have { $current }).
update-editor-howto = Update with: freemapper-courseplan update
update-editor-notes = Release notes
print-warning-scale = The layout file has no layout for the print scale 1:{ $scales } that your courses use, so those sheets use another scale. Run again with --reset-layout --yes to build the layout anew; your own changes stay in freemapper-print.toml.old.
cli-help-print = Print the courses as PDF through freemapper-print
cli-arg-print-project = The project file
cli-arg-print-course = Print only this course
cli-arg-print-print-bin = The freemapper-print to run; without it FREEMAPPER_PRINT, print_path in settings.toml, the folder of this program and PATH are searched, in that order
cli-arg-print-open = Open the folder with the PDFs when they are written
cli-arg-print-reset-layout = Move freemapper-print.toml aside as freemapper-print.toml.old and build the layout anew; needs --yes
cli-arg-print-yes = Confirm --reset-layout
print-not-found = freemapper-print was not found. Install version { $needed } or newer from https://github.com/HenryJobst/freemapper-print/releases/latest and put it next to freemapper-courseplan or on the PATH, or name it with --print-bin or FREEMAPPER_PRINT.
print-missing = { $path } does not exist; check --print-bin or FREEMAPPER_PRINT
print-relative-path = { $path } is a relative path; name freemapper-print by its absolute path
print-not-executable = { $path } cannot be run; check that it is freemapper-print and that it may be executed
print-version-unreadable = { $path } did not answer --version like freemapper-print; is it the right program?
print-too-old = freemapper-print { $found } is too old, courseplan needs { $needed } or newer; update it from https://github.com/HenryJobst/freemapper-print/releases/latest
init-print-nothing-yet = the project is written; nothing to print yet, so add a course and run print
print-warning-off-map = these stops lie outside the map, probably because the map changed: { $codes }; move them or fix the map, then print again
print-warning-needs-first-number = This freemapper-print ({ $found }) numbers the map from 1 and ignores the first control number you set; { $needed } or newer uses it. The description box counts from 1 in every version.
print-warning-needs-score = This freemapper-print ({ $found }) does not show the points of a score course on the sheet; { $needed } or newer does.
print-warning-needs-flag-part = This freemapper-print ({ $found }) draws a leg that is flagged only in part as a whole marked leg or not at all; { $needed } or newer draws the part.
print-warning-needs-shapes = This freemapper-print ({ $found }) does not draw rectangles and ellipses on the sheet. freemapper-print has not yet said from which release it does.
print-nothing-to-print = the event has no individual or score course to print; team and relay courses are not printed
print-unknown-course = the event has no course { $course }
print-reset-needs-yes = --reset-layout moves your layout file aside; add --yes to confirm
print-init-failed = freemapper-print init stopped with exit code { $exit }
print-failed = freemapper-print stopped with exit code { $exit }; its text is above
print-done = { $count ->
    [one] wrote 1 PDF to { $dir }
   *[other] wrote { $count } PDFs to { $dir }
}
print-pdf-line = { $path }
print-skipped = left out { $course }: { $kind } courses are not printed
mcp-tool-print-courses = Print the courses of the event as PDF through the installed freemapper-print, version 0.15.0 or newer, which stays optional. Takes project and, optionally, course, to print only that course, open (true opens the folder with the PDFs when some were written), and reset_layout with yes (both true moves freemapper-print.toml aside as freemapper-print.toml.old and builds the layout anew; set them only when the person asked for it). courseplan writes <name>.print/event.ppen next to the project file, runs freemapper-print init once and freemapper-print export every time, and replaces only the PDFs of the same names in <name>.print/out/; the layout lives in <name>.print/freemapper-print.toml, which belongs to freemapper-print and the person and is never overwritten. Returns pdfs, the files written by this run, exit, notes, the text of freemapper-print, skipped, the team and relay courses left out each with course and kind, and warnings. A freemapper-print that ends with exit 1 or 2 gives an error result that names the PDFs written before it and its text. Takes seconds to minutes.
mcp-param-print-courses-course = The one course to print; without it all individual courses are printed
print-editor-no-address = freemapper-print edit did not report an address within 10 seconds, so the layout editor was not opened
editor-print-busy = A print run is still going; wait until it is done
editor-tool-print = Print
editor-tool-print-hint = Prints the selected course, or all courses, as PDF through freemapper-print. The preview here is courseplan's own drawing and does not know the print layout.
editor-tool-layout = Edit layout
editor-tool-layout-hint = Opens the layout editor of freemapper-print for this event in a new tab.
editor-tool-reports = Reports
editor-tool-reports-hint = Show the reports on the courses
editor-reports-title = Reports on the courses
editor-reports-tab-courses = Courses
editor-reports-tab-cross-reference = Cross-reference
editor-reports-tab-leg-lengths = Leg lengths
editor-reports-tab-load = Load
editor-reports-close = Close
editor-reports-failed = The report could not be loaded
editor-reports-kind-individual = Individual
editor-reports-kind-score = Score
editor-reports-col-name = Name
editor-reports-col-kind = Kind
editor-reports-col-controls = Controls
editor-reports-col-length = Length (m)
editor-reports-col-climb = Climb (m)
editor-reports-col-load = Load
editor-reports-col-classes = Classes
editor-reports-col-code = Code
editor-reports-col-course = Course
editor-reports-col-from = From
editor-reports-col-to = To
editor-reports-col-courses = Courses
editor-reports-col-without-load = Without load
editor-reports-shortest = Shortest leg
editor-reports-longest = Longest leg
editor-reports-mean = Mean leg
editor-reports-controls = Controls
editor-reports-legs = Legs
editor-print-title = Print
editor-print-running = freemapper-print is running ...
editor-print-done = PDFs written:
editor-print-failed = freemapper-print reported a problem
editor-print-unavailable = freemapper-print was not found or is too old; install version 0.15.0 or newer
editor-print-preview-note = The preview on screen is courseplan's own drawing. The PDFs follow the layout in freemapper-print.toml.
editor-print-close = Close
editor-print-layout-starting = The layout editor of freemapper-print is starting ...
editor-print-layout-open = The layout editor is running. If no tab opened, use this address:
editor-key-print = Print the courses as PDF
mcp-param-print-courses-open = true opens the folder with the PDFs when some were written
mcp-param-print-courses-reset-layout = true moves freemapper-print.toml aside as freemapper-print.toml.old and builds the layout anew; needs yes, and only when the person asked for it
mcp-param-print-courses-yes = true confirms reset_layout
mcp-param-check-all = true also lists the accepted findings, the acceptances that match no finding and the skipped rules with their reason; without it only the counts of these stay in summary
editor-start-page-title = freemapper-courseplan
editor-start-title = freemapper-courseplan
editor-start-intro = Pick a project or a map. A map gets its project file next to it, and the course editor opens.
editor-start-recent = Opened lately
editor-start-recent-none = No project has been opened yet.
editor-start-browse = Folders
editor-start-up = Up
editor-start-empty = This folder has no sub-folder, map or project.
editor-start-cut = The folder has more entries than the list shows.
editor-start-kind-map = map: start an event
editor-start-kind-project = project
editor-start-opening = Opening the editor ...
editor-start-closed = The program has ended. You can close this tab.
editor-start-quit = Quit
editor-start-error-generic = That did not work.
error-start-path = { $path } is not an absolute path
error-start-missing = { $path } does not exist or is not a file
error-start-kind = { $path } is neither a map (.omap, .xmap) nor a project (.courseplan.toml)
error-start-folder = The folder { $path } cannot be read: { $reason }
cli-help-start = Open the start page in the browser: recent projects and a folder browser for maps and projects. Running the program without a command on a console does the same
cli-start-stop-hint = The start page is running. End it with Ctrl+C or with "Quit" on the page.

## Start and finish descriptions (ADR 0107)

cli-edit-special-described = description of special object { $id }: { $columns }
cli-help-special-describe = Set the description of a start or finish
cli-arg-special-describe-id = Id of the start or finish
cli-arg-special-describe-c = Column C symbol (IOF symbol id); a finish takes only this column
cli-arg-special-describe-d = Column D symbol (IOF symbol id)
cli-arg-special-describe-e = Column E symbol (IOF symbol id)
cli-arg-special-describe-f = Column F symbol (IOF symbol id)
cli-arg-special-describe-g = Column G symbol (IOF symbol id)
cli-arg-special-describe-h = Column H symbol (IOF symbol id)
cli-arg-special-describe-f-text = Text for column F, after the symbol of that column (at most 200 characters, no line breaks; a start only)
cli-arg-special-describe-clear-f-text = Remove the text of column F
cli-arg-special-describe-clear = Empty all columns first; columns given in the same call are set afterwards
mcp-tool-describe-special = Set the description of a start or finish, as IOF symbol ids per column C to H. A start takes all six columns and the free text f_text of column F (at most 200 characters, no line breaks; an empty string clears it). A finish takes one symbol in column C, one that Purple Pen offers for a finish, and no text. Columns you leave out keep their symbol. clear empties the description first. Other special objects have no description.
mcp-param-describe-special-id = Id of the start or finish
mcp-param-describe-special-f-text = The text of column F, for example 5x5|3; a start only [default: keep the text; an empty string clears it]
mcp-param-describe-special-clear = Empty all columns first; columns given in the same call are set afterwards [default: false]
editor-op-describe-special = Describe start or finish

## Circle gaps and leg gaps

cli-help-course-gap = Set the circle gaps of a control or the finish, or the gaps of a leg. The ranges replace the old ones; --clear removes them
cli-arg-course-gap-control = Set the circle gaps of the control at this position, counted from 1 as on the map; crossing points count as positions but take no circle gaps
cli-arg-course-gap-at-finish = Set the circle gaps of the finish
cli-arg-course-gap-leg-after = Set the gaps of the leg after this position, counted from 1 as on the map
cli-arg-course-gap-leg-from-start = Set the gaps of the leg from the start to the first control
cli-arg-course-gap-range = One gap as A,B. For a circle, degrees clockwise from east as the editor shows them; for a leg, map millimetres from the centre of the first control. Repeat the option for more gaps
cli-arg-course-gap-clear = Remove all gaps of the chosen circle or leg
cli-arg-course-gap-no-same-scale = Change only the named course. By default the other courses at the same print scale that visit the control or end at the finish get the same circle gaps, because Purple Pen shares them, and the export refuses courses that disagree
cli-edit-course-gap-circle = { $site ->
    [finish] set the circle gaps at the finish of course { $name }, ranges: { $count }
   *[control] set the circle gaps at position { $index } of course { $name }, ranges: { $count }
}
cli-edit-course-gap-leg = { $site ->
    [start] set the gaps of the leg from the start of course { $name }, ranges: { $count }
   *[after] set the gaps of the leg after position { $index } of course { $name }, ranges: { $count }
}
cli-edit-bad-range = { $value } is not a range; write A,B with a dot as decimal separator, for example 100,140

mcp-error-gap-target = give either control or finish, not both and not neither
mcp-tool-set-circle-gaps = Set the circle gaps of a control visit or of the finish of an individual course: the control at a position (control, counted from 1 as on the map, crossing points included, but a crossing point takes none) or the finish (finish: true). The gaps are angle ranges in degrees, clockwise from east on the map, as the editor shows them. The list replaces the old one; an empty list removes all. Unless same_scale is false, the other courses at the same print scale that visit the control or end at the finish get the same ranges, because Purple Pen shares circle gaps by control and scale. Every visit of the control in the named course gets them too. The answer names those courses.
mcp-tool-set-leg-gaps = Set the gaps of one leg of an individual course: the leg from the start (from_start) or the leg after a position (after, counted from 1 as on the map, crossing points included). Each gap is a range in map millimetres along the leg, measured from the centre of its first control. The list replaces the old one; an empty list removes all.
mcp-param-set-circle-gaps-control = Position of the control in the course, counted from 1 as on the map; crossing points count as positions but take no gaps. Leave out when finish is true
mcp-param-set-circle-gaps-finish = Set the gaps of the finish circle instead of a control [default: false]
mcp-param-set-circle-gaps-gaps = The gaps, each an object with start and end in degrees. Overlapping ranges are merged. An empty list removes all gaps
mcp-param-set-circle-gaps-start = Start of the gap in degrees, clockwise from east on the map
mcp-param-set-circle-gaps-end = End of the gap in degrees, after start and at most 360 degrees beyond it; a gap across east ends above 360
mcp-param-same-scale = Give the same ranges to every other course at the same print scale that visits the control or ends at the finish; false changes only the named course, and the export then refuses courses that disagree [default: true]
mcp-param-set-leg-gaps-gaps = The gaps, each an object with from and to in map millimetres along the leg. Overlapping ranges are merged. An empty list removes all gaps
mcp-param-set-leg-gaps-from = Start of the gap in map millimetres from the centre of the first control of the leg
mcp-param-set-leg-gaps-to = End of the gap in map millimetres from the centre of the first control, after from and not beyond the end of the leg
editor-op-set-circle-gaps = Change circle gaps
editor-op-set-leg-gaps = Change leg gaps

cli-edit-special-moved = moved special object { $id } by { $dx },{ $dy }
cli-edit-special-rotated = rotated special object { $id } by { $degrees } degrees
cli-edit-special-stretched = stretched special object { $id } by { $fx } x { $fy }
cli-help-special-move = Move a special object by a distance in map millimetres
cli-help-special-rotate = Rotate a special object clockwise about its centre or a pivot
cli-help-special-stretch = Stretch a special object about its centre or a pivot
cli-arg-special-move-id = Id of the special object, a start or finish included
cli-arg-special-move-by = Distance as DX,DY in map millimetres, y pointing down
cli-arg-special-move-json = Print the answer of the MCP tool as JSON
cli-arg-special-rotate-id = Id of the special object, a start or finish included
cli-arg-special-rotate-degrees = Angle in degrees, clockwise on the paper, from -360 to 360
cli-arg-special-rotate-pivot = Pivot as X,Y in map millimetres; needed for an object of one point [default: centre of its bounding box]
cli-arg-special-rotate-json = Print the answer of the MCP tool as JSON
cli-arg-special-stretch-id = Id of the special object, a start or finish included
cli-arg-special-stretch-factor = One factor for both axes, 0.01 to 100; excludes the factors per axis
cli-arg-special-stretch-factor-x = Factor along x, 0.01 to 100 [default: 1]
cli-arg-special-stretch-factor-y = Factor along y, 0.01 to 100 [default: 1]
cli-arg-special-stretch-pivot = Pivot as X,Y in map millimetres; needed for an object of one point [default: centre of its bounding box]
cli-arg-special-stretch-json = Print the answer of the MCP tool as JSON
mcp-error-stretch-factors = give either factor, or factor_x and factor_y or one of them
mcp-tool-move-special = Move a special object, a start or finish included, by dx and dy map millimetres (y pointing down). Every point moves; the result must stay on the map. Answers the points now stored.
mcp-tool-rotate-special = Rotate a special object, a start or finish included, by degrees (-360 to 360, clockwise on the paper) about pivot or, without it, the centre of its bounding box. An object of one point needs a pivot. A text moves its corner only; its lettering stays horizontal.
mcp-tool-stretch-special = Stretch a special object, a start or finish included, about pivot or, without it, the centre of its bounding box. Give factor for both axes, or factor_x and factor_y (a missing one is 1); each is 0.01 to 100 and not both 1. An object of one point needs a pivot. A text keeps its text and gets the size times the square root of factor_x times factor_y.
mcp-param-move-special-id = Id of the special object
mcp-param-move-special-dx = Distance along x in map millimetres
mcp-param-move-special-dy = Distance along y in map millimetres, pointing down
mcp-param-rotate-special-id = Id of the special object
mcp-param-rotate-special-degrees = Angle in degrees, clockwise on the paper, from -360 to 360
mcp-param-rotate-special-pivot = Pivot in map millimetres, on the map [default: centre of the bounding box; required for an object of one point]
mcp-param-stretch-special-id = Id of the special object
mcp-param-stretch-special-factor = One factor for both axes, 0.01 to 100; leave out factor_x and factor_y then
mcp-param-stretch-special-factor-x = Factor along x, 0.01 to 100 [default: 1]
mcp-param-stretch-special-factor-y = Factor along y, 0.01 to 100 [default: 1]
mcp-param-stretch-special-pivot = Pivot in map millimetres, on the map [default: centre of the bounding box; required for an object of one point]
cli-arg-control-remove-json = Print the answer of the MCP tool as JSON
cli-arg-control-describe-json = Print the answer of the MCP tool as JSON
cli-arg-control-number-json = Print the answer of the MCP tool as JSON
cli-arg-special-add-json = Print the answer of the MCP tool as JSON
cli-arg-special-text-json = Print the answer of the MCP tool as JSON
cli-arg-special-text-style-json = Print the answer of the MCP tool as JSON
cli-arg-special-line-style-json = Print the answer of the MCP tool as JSON
cli-arg-special-remove-json = Print the answer of the MCP tool as JSON
cli-arg-special-describe-json = Print the answer of the MCP tool as JSON
cli-arg-special-courses-json = Print the answer of the MCP tool as JSON
cli-arg-class-add-json = Print the answer of the MCP tool as JSON
cli-arg-class-set-json = Print the answer of the MCP tool as JSON
cli-arg-class-remove-json = Print the answer of the MCP tool as JSON
cli-help-exit-codes-edit =
    Exit code 0: the change was made.
    Exit code 1: the change was refused, for example because a name is unknown or the project file cannot be read. The project file stays as it was.
    Exit code 2: wrong call, for example a missing option or a value that is not a point.
cli-help-exit-codes-read =
    Exit code 0: the answer was printed.
    Exit code 1: the command was refused, for example because the project file or the map cannot be read.
    Exit code 2: wrong call, for example an unknown option.
cli-help-init-exit-codes =
    Exit code 0: the project file was written.
    Exit code 1: refused, for example because the map cannot be read, its symbol set is not supported, or the project file already exists.
    Exit code 2: wrong call, for example an unknown option.
cli-help-import-exit-codes =
    Exit code 0: the controls and courses were taken over.
    Exit code 1: refused, for example because the Purple Pen file cannot be read or belongs to another map. Nothing is written then.
    Exit code 2: wrong call, for example an unknown option.
cli-help-export-exit-codes =
    Exit code 0: the file was written. Courses the format cannot carry are skipped and named.
    Exit code 1: refused, for example because the project file cannot be read or the target cannot be written.
    Exit code 2: wrong call, for example no target given or --course missing for --csv.
cli-help-print-exit-codes =
    Exit code 0: freemapper-print ran and exited with 0.
    Exit code 1: freemapper-print was not found, or it exited with an error. The PDFs written before are named.
    Exit code 2: wrong call, for example --reset-layout without --yes.
cli-help-score-draft-exit-codes =
    Exit code 0: the draft is in the bands, or near them within the tolerance. The deviation is named.
    Exit code 1: the draft misses a band beyond the tolerance, or the draft was refused, for example because the start cannot be reached. Each miss is named.
    Exit code 2: wrong call, for example an unknown option.
cli-help-event-transform = Move, scale and rotate every position of the event at once: controls, start, finish, special objects, bends, print areas and rejected sites. Order: scale about the pivot, rotate about the pivot, then move. A result off the map is refused and nothing is written
cli-arg-event-transform-move-by = Distance as DX,DY in map millimetres, y pointing down
cli-arg-event-transform-scale = Scale factor for both axes, 0.01 to 100
cli-arg-event-transform-rotate = Angle in degrees, clockwise on the paper, from -360 to 360
cli-arg-event-transform-pivot = Pivot of scale and rotation as X,Y in map millimetres [default: centre of all controls and special objects]
cli-arg-event-transform-dry-run = Report the new extent and change nothing
cli-arg-event-transform-json = Print the answer of the MCP tool as JSON
cli-event-transform-done = transformed { $controls } controls and { $specials } special objects; they now span { $min } to { $max }
cli-event-transform-dry-run = dry run, nothing written: { $controls } controls and { $specials } special objects would span { $min } to { $max }
mcp-tool-transform-event = Move, scale and rotate every position of the event at once: controls, start, finish, special objects, bends, print areas and rejected sites. Each point is scaled about the pivot, rotated about the pivot, then moved by dx and dy. Circle gaps and the direction of number placements turn with the rotation, leg gaps and text sizes follow the scale. The call is refused when any result lies off the map or the event has an image or descriptions box and a rotation is asked for; nothing is written then. With dry_run it only reports. Returns dry_run, controls, specials and extent, the box around all controls and special objects afterwards.
mcp-param-transform-event-dx = Distance along x in map millimetres [default: 0]
mcp-param-transform-event-dy = Distance along y in map millimetres, pointing down [default: 0]
mcp-param-transform-event-scale = Scale factor for both axes, 0.01 to 100 [default: 1]
mcp-param-transform-event-rotate-deg = Angle in degrees, clockwise on the paper, from -360 to 360 [default: 0]
mcp-param-transform-event-pivot = Pivot of scale and rotation in map millimetres [default: centre of all controls and special objects]
mcp-param-transform-event-dry-run = Report the new extent and write nothing [default: false]
editor-menu-transform = Move event…
editor-op-transform-event = Move, scale and rotate event
editor-status-transformed = Event moved.
editor-transform-title = Move event
editor-transform-intro = Moves, scales and rotates every control, special object, bend and print area at once. The order is scale, rotate, move. Leave a field empty to keep it.
editor-transform-dx = Move x (mm)
editor-transform-dy = y (mm)
editor-transform-scale = Scale
editor-transform-rotate = Rotate (degrees, clockwise)
editor-transform-pivot = Pivot x, y (mm; empty: centre of all controls and special objects)
editor-transform-apply = Move event
editor-transform-nothing = Give a move, a scale other than 1 or a rotation.
editor-transform-bad-number = One field does not hold a number, or only one of the two pivot fields is filled.
editor-transform-refused = The event cannot be moved like this; the message above says why.
editor-transform-preview = %CONTROLS% controls and %SPECIALS% special objects would span %MIN% to %MAX%.
cli-help-event-set-map = Point the event at another map file of the same scale, for example after the map was redrawn in Mapper. Nothing else changes. It is refused when the scale differs or when a control or special object lies outside the new map
cli-arg-event-set-map-map = The new map, an .omap or .xmap file
cli-arg-event-set-map-json = Print the answer of the MCP tool as JSON
cli-event-set-map-done = the event now uses the map { $map }
mcp-tool-set-event-map = Point the event at another map file (.omap or .xmap, an absolute path or one starting with ~) of the same scale, for example after the map was redrawn. Nothing else changes, and the link to a Purple Pen file keeps its path. Refused, with nothing written, when the scale of the new map differs, when a control or a point of a special object lies outside it (the error names the first one), or when it is a forest map outside ISOM 2017-2. Returns map, the path as stored relative to the project file. Ask the person before you call it.
mcp-param-set-event-map-map = The new map file, an absolute path or one starting with ~
cli-help-course-fork = Add forks to a course or change their branches
cli-help-course-loop = Add loops to a course
cli-help-course-fork-add = Add a fork behind a stop. The branches meet again at the next stop. An individual course becomes a course with forks
cli-help-course-fork-set = Replace the controls of one branch of a fork or loop
cli-help-course-fork-remove = Remove a fork or loop. A fork keeps its first branch on the course, a loop its exit; with the last one gone the course is an individual course again
cli-help-course-loop-add = Add a loop in front of the stop behind a position. Runners run its body any number of times and then go on to that stop
cli-arg-course-fork-add-from-start = The fork goes directly behind the start
cli-arg-course-fork-add-after = The fork goes behind this stop, counted from 1 as on the map; crossing points count as positions
cli-arg-course-fork-add-branch = The controls of one branch, separated by commas; give the option once per branch, at least twice
cli-arg-course-fork-add-json = Print the answer of the MCP tool as JSON
cli-arg-course-fork-set-split = Number of the fork or loop, counted from 1 in the order of `list courses`
cli-arg-course-fork-set-branch = Number of the branch, counted from 1; the bodies of a loop count from 1 as well
cli-arg-course-fork-set-controls = The new controls of the branch, separated by commas
cli-arg-course-fork-set-json = Print the answer of the MCP tool as JSON
cli-arg-course-fork-remove-split = Number of the fork or loop, counted from 1 in the order of `list courses`
cli-arg-course-fork-remove-json = Print the answer of the MCP tool as JSON
cli-arg-course-loop-add-from-start = The loop goes directly behind the start
cli-arg-course-loop-add-after = The loop goes behind this stop, counted from 1 as on the map; crossing points count as positions
cli-arg-course-loop-add-body = The controls of the loop body, separated by commas
cli-arg-course-loop-add-json = Print the answer of the MCP tool as JSON
cli-edit-course-fork = course { $name }: { $kind ->
    [individual] no forks or loops left, an individual course again
   *[forked] { $variations } variations, { $splits } forks and loops
}
cli-edit-fork-stop-data-dropped = course { $name }: the bends, gaps, number placements and marks of its stops were not kept, because a course with forks does not hold them
mcp-tool-add-fork = Add a fork to a course. The fork goes directly behind the start (from_start) or behind a stop (after, counted from 1 as on the map, crossing points included), and its branches meet again at the stop that follows. branches is a list of lists of codes, at least two branches of at least one control each; a control may appear in several branches. An individual course becomes a course with forks, and the bends, gaps, number placements and marks of its stops are not kept (stop_data_dropped says so). A graph that Purple Pen's rules or the verified shapes do not allow is refused and nothing changes. Returns kind (forked), variations (how many different courses the forks give), splits (forks and loops) and stop_data_dropped. list_courses shows the forks with their numbers.
mcp-tool-add-loop = Add a loop to a course. The loop goes directly behind the start (from_start) or behind a stop (after, counted from 1 as on the map, crossing points included); runners run its body any number of times and then go on to the stop that follows. body is a list of codes, at least one. A loop in front of the finish, a loop in a loop and a few other shapes are refused, because no Purple Pen sample shows their letters. Returns as add_fork.
mcp-tool-set-branch = Replace the controls of one branch of a fork, or one body of a loop. split is the number of the fork or loop and branch the number of the branch or body, both counted from 1 as list_courses shows them (forks). The first branch of a fork can be replaced too. A branch that holds a fork or loop of its own is refused; change or remove that one first. Returns as add_fork.
mcp-tool-remove-split = Remove a fork or loop. A fork keeps its first branch on the course and loses the others, a loop keeps its exit and loses the body. When the last one goes, the course is an individual course again (kind individual, variations null). split counts from 1 as list_courses shows. Returns as add_fork.
mcp-param-add-fork-from-start = The fork goes directly behind the start [default: false]
mcp-param-add-fork-after = The fork goes behind this stop, counted from 1 as on the map; crossing points count as positions
mcp-param-add-fork-branches = The branches: a list of lists of codes, strings or whole numbers, at least two lists of at least one code
mcp-param-add-loop-from-start = The loop goes directly behind the start [default: false]
mcp-param-add-loop-after = The loop goes behind this stop, counted from 1 as on the map; crossing points count as positions
mcp-param-add-loop-body = Codes of the loop body in running order, strings or whole numbers, at least one
mcp-param-set-branch-split = Number of the fork or loop, counted from 1 as list_courses shows
mcp-param-set-branch-branch = Number of the branch of a fork or of the body of a loop, counted from 1
mcp-param-set-branch-controls = The new codes of the branch in running order, strings or whole numbers, at least one
mcp-param-remove-split-split = Number of the fork or loop, counted from 1 as list_courses shows
cli-help-course-exchange = Add, mark or remove a map exchange of an individual course
cli-help-course-issue = Add or remove the map issue point of a course, before its start or directly after it
cli-arg-course-exchange-from-start = The exchange goes on the leg from the start to the first control
cli-arg-course-exchange-after = The exchange goes on the leg after this position, or this stop is marked, unmarked or removed; counted from 1 as on the map, crossing points count as positions
cli-arg-course-exchange-at = Add a new map exchange point at X,Y in map millimetres. Without it the stop at --after becomes an exchange (a normal control) or gets the flip (an exchange point)
cli-arg-course-exchange-flip = The exchange turns the map over
cli-arg-course-exchange-unmark = Take the exchange mark and the flip away from the stop at --after
cli-arg-course-exchange-remove = Remove the map exchange point at --after and join the two legs
cli-arg-course-exchange-json = Print the answer of the MCP tool as JSON
cli-arg-course-issue-before-start = The map is handed out before the start, as in Purple Pen
cli-arg-course-issue-after-start = The map is handed out on the way from the start to the first control (individual courses)
cli-arg-course-issue-after = Remove a map issue point further back, which an older project file may hold: its position, counted from 1 as on the map
cli-arg-course-issue-at = Add a new map issue point at X,Y in map millimetres
cli-arg-course-issue-remove = Remove the map issue point from the named place
cli-arg-course-issue-json = Print the answer of the MCP tool as JSON
cli-edit-course-stop = { $action ->
    [added] course { $name }: added { $code } after position { $place }{ $flip ->
        [yes] , with a flip
       *[no] {""}
    }
    [marked] course { $name }: position { $place } is a map exchange{ $flip ->
        [yes] , with a flip
       *[no] {""}
    }
    [unmarked] course { $name }: position { $place } is no map exchange any more
   *[removed] course { $name }: removed the stop at position { $place }
}
cli-edit-course-issue = course { $name }: { $code } { $action ->
        [added] added
       *[removed] removed
    } { $place ->
        [before_start] before the start
        [after_start] after the start
       *[after] at position { $after }
    }
mcp-error-exchange-mode = give at most one of at, unmark and remove
mcp-error-exchange-place = unmark and remove, and a mark without at, need after: the position of the stop
mcp-error-issue-mode = give either at (add a point) or remove, not both and not neither
mcp-error-issue-place = give exactly one of before_start, after_start and after
mcp-tool-set-map-exchange = Add, mark or remove a map exchange of an individual course. With at (a position in map millimetres) a new exchange point, a control of its own with the code XCHG1, XCHG2 and so on, is put on the leg from the start (from_start) or after a position (after, counted from 1 as on the map, crossing points included); the bends of that leg go to the side of the point they lie on, and the gaps of the leg are dropped. Without at, after names the stop: it becomes a map exchange (a normal control) or gets the flip (an exchange point). unmark takes the mark and the flip away, remove deletes an exchange point and joins its two legs. flip turns the map over at the exchange. The leg into an exchange is a marked route. Returns action (added, marked, unmarked or removed), code for an added point, flip and, when gaps went, gaps_dropped.
mcp-tool-set-map-issue = Add or remove the map issue point of a course. A course has at most one, and it belongs to the start: before it (before_start, as in Purple Pen; individual and score courses) or directly after it (after_start; individual courses). With at (a position in map millimetres) a new point is created, a control of its own with the code ISSUE1, ISSUE2 and so on. Before the start the leg from the point to the start is a marked route and no part of the course length. After the start the point splits the leg to the first control; the bends go to the side of the point they lie on, and the gaps of that leg are dropped. With remove the point at before_start or after_start is removed. after (a position counted from 1) only removes a point further back, which an older project file may hold. The Purple Pen export writes a point before the start into every file; a point behind the start goes only into a file that has it already, and any other export leaves it out and says so. Returns place (before_start, after_start or after), action (added or removed), code and, after the start, gaps_dropped.
mcp-param-set-map-exchange-from-start = The exchange goes on the leg from the start to the first control [default: false]
mcp-param-set-map-exchange-after = The exchange goes on the leg after this position, or this stop is marked, unmarked or removed; counted from 1 as on the map, crossing points count as positions
mcp-param-set-map-exchange-at = Position of a new map exchange point in map millimetres, y pointing down [default: none, which marks the stop at after]
mcp-param-set-map-exchange-flip = The exchange turns the map over [default: false]
mcp-param-set-map-exchange-unmark = Take the exchange mark and the flip away from the stop at after [default: false]
mcp-param-set-map-exchange-remove = Remove the exchange point at after and join its two legs [default: false]
mcp-param-set-map-issue-before-start = The point is before the start [default: false]
mcp-param-set-map-issue-after-start = The point is directly after the start, before the first control [default: false]
mcp-param-set-map-issue-after = Position of a point further back to remove, counted from 1 as on the map, crossing points count as positions [default: none]
mcp-param-set-map-issue-at = Position of a new map issue point in map millimetres, y pointing down [default: none]
mcp-param-set-map-issue-remove = Remove the map issue point from the named place [default: false]
editor-op-set-map-exchange = Change map exchange
editor-op-set-map-issue = Change map issue point
editor-kind-map-exchange = Map exchange
editor-kind-map-issue = Map issue point
editor-prop-exchange-add = Map exchange on this leg
editor-prop-issue-before = Map issue point before the start
editor-prop-issue-after = Map issue point after the start
editor-prop-exchange-mark = Map exchange here
editor-prop-exchange-flip = The map is turned over
editor-prop-exchange-remove = Remove map exchange
editor-prop-issue-remove = Remove map issue point
editor-status-passage-changed = Map exchange or map issue point changed.

# Layer order of special objects (ADR 0130)
cli-edit-special-ordered = special object { $id } is now at layer position { $position } of { $count }
cli-help-special-order = Move a special object in the layer order: to the front, to the back or to a position
cli-arg-special-order-id = Id of the special object; not a start or finish
cli-arg-special-order-front = Put the object on top of all others
cli-arg-special-order-back = Put the object below all others
cli-arg-special-order-to = Layer position from the back, 1 is the lowest
cli-arg-special-order-json = Print the answer of the MCP tool as JSON
mcp-error-order-special-args = give exactly one of front as true, back as true, or to as a layer position
mcp-tool-order-special = Move a special object in the layer order, which decides what lies on top in Purple Pen: front, back, or to a 1-based position counted from the back. Start and finish have no layer. Answers id, position and count.
mcp-param-order-special-id = Id of the special object; not a start or finish
mcp-param-order-special-front = Put the object on top of all others; give exactly one of front, back, to
mcp-param-order-special-back = Put the object below all others
mcp-param-order-special-to = Layer position counted from the back, starting at 1
editor-op-order-special = Change layer order
editor-op-move-specials = Move selection
editor-op-remove-specials = Delete selection
editor-prop-selection = Selected objects
editor-prop-bring-front = Bring to front
editor-prop-send-back = Send to back
editor-prop-order-one = The order changes one object at a time. Select a single object.
editor-prop-delete-selection = Delete selected objects
editor-status-order-changed = Layer order changed.
editor-status-selection-moved = Selected objects moved.
editor-status-selection-deleted = Selected objects deleted.
editor-key-multi-select = Add or remove a special object from the selection

mcp-error-both-given = give only one of {$first} and {$second}
mcp-tool-set-control-text = Set or clear the texts of a control on the description sheet: its own text (replaces the text of its symbols) and the line above and the line below its row. An empty string clears one text, clear removes all three. Give at least one. A line break is allowed.
mcp-tool-set-special-text-lines = Set or clear the texts of a start or a finish on the description sheet: its own text and the line above and the line below its row. An empty string clears one text, clear removes all three. Give at least one.
mcp-tool-set-visit-text = Set or clear the line above and the line below the row of one visit of a control in an individual course. The own text of a control belongs to the control; use set_control_text for it. An empty string clears one line, clear removes both. Give at least one.
mcp-tool-set-description-settings = Set or clear the description standard (2004 or 2018) and the description language of the event. A new Purple Pen file is written in that standard and language. Give at least one of standard, language, no_standard and no_language, and never a value together with its no_ flag.
mcp-tool-set-symbol-text = Set or remove the custom description text of a symbol. With lang and text it adds the text or replaces the one with the same language, plural, gender and cases; with show_key alone it sets whether the key of the sheet lists the symbol; with remove it removes the text in the language lang, or all texts of the symbol without lang.
mcp-param-set-control-text-text = The own text of the control on the sheet, at most 200 characters; an empty string clears it [default: unchanged]
mcp-param-set-control-text-line-before = The line above the row of the control, at most 200 characters; an empty string clears it [default: unchanged]
mcp-param-set-control-text-line-after = The line below the row of the control, at most 200 characters; an empty string clears it [default: unchanged]
mcp-param-set-control-text-clear = Remove all three texts [default: false]
mcp-param-set-special-text-lines-text = The own text of the start or finish on the sheet, at most 200 characters; an empty string clears it [default: unchanged]
mcp-param-set-special-text-lines-line-before = The line above the row, at most 200 characters; an empty string clears it [default: unchanged]
mcp-param-set-special-text-lines-line-after = The line below the row, at most 200 characters; an empty string clears it [default: unchanged]
mcp-param-set-special-text-lines-clear = Remove all three texts [default: false]
mcp-param-set-visit-text-line-before = The line above the row of this visit, at most 200 characters; an empty string clears it [default: unchanged]
mcp-param-set-visit-text-line-after = The line below the row of this visit, at most 200 characters; an empty string clears it [default: unchanged]
mcp-param-set-visit-text-clear = Remove both lines [default: false]
mcp-param-set-description-settings-standard = The description standard, 2004 or 2018 [default: unchanged]
mcp-param-set-description-settings-language = The language of the descriptions as a language code, such as en or de [default: unchanged]
mcp-param-set-description-settings-no-standard = Remove the standard [default: false]
mcp-param-set-description-settings-no-language = Remove the language [default: false]
mcp-param-set-symbol-text-symbol = The symbol number, such as 6.2
mcp-param-set-symbol-text-lang = The language code of the text, such as en
mcp-param-set-symbol-text-text = The text of the symbol, at most 200 characters
mcp-param-set-symbol-text-plural = The text is the plural form [default: false]
mcp-param-set-symbol-text-gender = The grammatical gender of the text, a code word [default: none]
mcp-param-set-symbol-text-case = The grammatical case of the text, a code word [default: none]
mcp-param-set-symbol-text-modified-case = The case after a modifier, a code word [default: none]
mcp-param-set-symbol-text-show-key = Whether the key of the sheet lists the symbol [default: unchanged]
mcp-param-set-symbol-text-remove = Remove the text of lang, or every text of the symbol without lang. With plural, gender, case or modified_case only the text of exactly that form goes [default: false]
editor-op-set-control-text = Change description texts of a control
editor-op-set-special-text-lines = Change description texts of a start or finish
editor-op-set-visit-text = Change description lines of a visit
editor-op-set-description-settings = Change description settings
editor-op-set-symbol-text = Change symbol text
cli-edit-control-text-set = control { $code }: description texts changed
cli-edit-special-text-lines-set = { $id }: description texts changed
cli-edit-visit-text-set = course { $name }, position { $index }: description lines changed
cli-event-descriptions-set = description standard { $standard }, language { $language }
cli-event-symbol-text-set = symbol { $symbol }: custom text changed
cli-event-symbol-text-removed = symbol { $symbol }: custom text removed
editor-sheet-heading = Texts on the description sheet
editor-sheet-text = Own text (replaces the symbols)
editor-sheet-before = Line above
editor-sheet-after = Line below
editor-sheet-visit-heading = Lines of this visit in the course
editor-descriptions-heading = Descriptions
editor-descriptions-standard = Standard
editor-descriptions-standard-none = As in the file
editor-descriptions-language = Language
editor-symbol-texts-heading = Own texts of symbols
editor-symbol-text-symbol = Symbol number
editor-symbol-text-lang = Language
editor-symbol-text-text = Text
editor-symbol-text-plural = Plural form
editor-symbol-text-remove = Remove
editor-status-sheet-text-changed = Description texts changed.
editor-status-descriptions-changed = Description settings changed.
editor-status-symbol-text-changed = Symbol text changed.
cli-help-control-text = Set or clear the texts of a control on the description sheet: its own text and the line above and the line below its row
cli-help-special-text-lines = Set or clear the texts of a start or finish on the description sheet: its own text and the line above and the line below its row
cli-help-course-text = Set or clear the line above and the line below the row of one visit of a control in a course
cli-help-event-descriptions = Set or remove the description standard and the description language of the event. A new Purple Pen file is written in them
cli-help-event-symbol-text = Set or remove the custom description text of a symbol in one language, or whether the key of the sheet lists it
cli-arg-control-text-text = The own text of the control, at most 200 characters; an empty text clears it
cli-arg-control-text-line-before = The line above the row of the control; an empty text clears it
cli-arg-control-text-line-after = The line below the row of the control; an empty text clears it
cli-arg-control-text-clear = Remove all three texts
cli-arg-control-text-json = Print the answer of the MCP tool as JSON
cli-arg-special-text-lines-id = Id of the start or finish
cli-arg-special-text-lines-text = The own text of the start or finish, at most 200 characters; an empty text clears it
cli-arg-special-text-lines-line-before = The line above the row; an empty text clears it
cli-arg-special-text-lines-line-after = The line below the row; an empty text clears it
cli-arg-special-text-lines-clear = Remove all three texts
cli-arg-special-text-lines-json = Print the answer of the MCP tool as JSON
cli-arg-course-text-after = Position of the visit in the course, counted from 1 as on the map; crossing points count as positions
cli-arg-course-text-line-before = The line above the row of this visit; an empty text clears it
cli-arg-course-text-line-after = The line below the row of this visit; an empty text clears it
cli-arg-course-text-clear = Remove both lines
cli-arg-course-text-json = Print the answer of the MCP tool as JSON
cli-arg-event-descriptions-standard = The description standard, 2004 or 2018
cli-arg-event-descriptions-language = The language of the descriptions as a language code, such as en or de
cli-arg-event-descriptions-no-standard = Remove the standard
cli-arg-event-descriptions-no-language = Remove the language
cli-arg-event-descriptions-json = Print the answer of the MCP tool as JSON
cli-arg-event-symbol-text-symbol = The symbol number, such as 6.2
cli-arg-event-symbol-text-lang = The language code of the text, such as en; with --remove, only the text in this language goes
cli-arg-event-symbol-text-text = The text of the symbol, at most 200 characters; needs --lang
cli-arg-event-symbol-text-plural = The text is the plural form
cli-arg-event-symbol-text-gender = The grammatical gender of the text, a code word
cli-arg-event-symbol-text-grammatical-case = The grammatical case of the text, a code word
cli-arg-event-symbol-text-modified-case = The case after a modifier, a code word
cli-arg-event-symbol-text-key = The key of the sheet lists the symbol
cli-arg-event-symbol-text-no-key = The key of the sheet does not list the symbol
cli-arg-event-symbol-text-remove = Remove the text in --lang, or every text of the symbol without --lang
cli-arg-event-symbol-text-json = Print the answer of the MCP tool as JSON

error-model-bad-punch = the punch pattern of control { $code } is not valid: { $reason }
error-model-bad-punch-card = the punch card has { $value } { $what }; use 1 to 16
word-punch-card-rows = rows
word-punch-card-columns = columns
import-ppen-note-punch-pattern-dropped = the punch pattern of control { $code } is left out: the project holds square patterns of 1 to 32 dots
import-ppen-note-punch-card-value-dropped = the number of { $what } of the punch card is left out: the project holds 1 to 16
word-adopted-punch-pattern = punch pattern
word-adopted-punch-card = punch card
error-edit-punch-needs-control = { $code } is not a normal control, so it takes no punch pattern
error-edit-bad-punch-card = the punch card has { $value } { $what }; use 1 to 16
error-edit-bad-punch = { $reason }
error-punch-empty = the punch pattern has no rows
error-punch-too-big = the punch pattern is larger than { $max } by { $max } dots
error-punch-not-square = the punch pattern is not square: every row needs as many dots as there are rows
error-punch-bad-character = a punch pattern row may hold only 0 and 1
mcp-tool-set-punch-pattern = Set or clear the punch pattern of a normal control. rows is a square grid of 1 to 32 rows of 0 (no dot) and 1 (a dot), top row first, such as ["0100010", "0000000", ...]. clear removes the pattern. Give rows or clear. The Purple Pen export writes it.
mcp-tool-set-punch-card = Set or remove the punch card of the event, the layout of the card on the sheet. Give at least one of rows, columns, left_to_right and top_to_bottom, which change only the values given, or none to remove the card. A value never set stays absent, so Purple Pen keeps its default.
mcp-param-set-punch-pattern-rows = The rows of the pattern as strings of 0 and 1; as many rows as dots per row, at most 32
mcp-param-set-punch-pattern-clear = Remove the pattern [default: false]
mcp-param-set-punch-card-rows = The rows of the card, 1 to 16 [default: unchanged]
mcp-param-set-punch-card-columns = The columns of the card, 1 to 16 [default: unchanged]
mcp-param-set-punch-card-left-to-right = The boxes are numbered from left to right [default: unchanged]
mcp-param-set-punch-card-top-to-bottom = The boxes are numbered from top to bottom [default: unchanged]
mcp-param-set-punch-card-none = Remove the card [default: false]
editor-op-set-punch-pattern = Change punch pattern
editor-op-set-punch-card = Change punch card
cli-edit-control-punch-set = control { $code }: punch pattern set
cli-edit-control-punch-cleared = control { $code }: punch pattern removed
cli-event-punch-card-set = punch card: { $rows } rows, { $columns } columns
cli-event-punch-card-none = punch card removed
cli-help-control-punch = Set or clear the punch pattern of a control, a square grid of dots as rows of 0 and 1
cli-help-event-punch-card = Set or remove the punch card of the event, the layout of the card on the sheet
cli-arg-control-punch-rows = The rows of the pattern, separated by commas, each of 0 and 1, such as 0100010,0000000,...; as many rows as dots per row, at most 32
cli-arg-control-punch-clear = Remove the pattern
cli-arg-control-punch-json = Print the answer of the MCP tool as JSON
cli-arg-event-punch-card-rows = The rows of the card, 1 to 16
cli-arg-event-punch-card-columns = The columns of the card, 1 to 16
cli-arg-event-punch-card-left-to-right = Number the boxes from left to right (true or false)
cli-arg-event-punch-card-top-to-bottom = Number the boxes from top to bottom (true or false)
cli-arg-event-punch-card-none = Remove the card
cli-arg-event-punch-card-json = Print the answer of the MCP tool as JSON
editor-punch-heading = Punch pattern
editor-punch-size = Dots per row
editor-punch-clear = Remove pattern
editor-punch-card-heading = Punch card
editor-punch-card-rows = Rows
editor-punch-card-columns = Columns
editor-punch-card-ltr = Numbered from left to right
editor-punch-card-ttb = Numbered from top to bottom
editor-punch-card-unset = As in the file
editor-punch-card-yes = Yes
editor-punch-card-no = No
editor-punch-card-none = Remove card
editor-status-punch-changed = Punch pattern changed.
editor-status-punch-card-changed = Punch card changed.
error-model-bad-appearance = the appearance is not valid: { $reason }
error-edit-bad-appearance = { $reason }
error-appearance-ratio = { $what } is { $value }; use 0.1 to 10
error-appearance-length = { $what } is { $value } mm; use 0 to 20
error-appearance-cmyk = the purple has the value { $value }; each of cyan, magenta, yellow and black must be 0 to 1
error-appearance-layer = the map layer is { $value }; use 0 to 1000
error-appearance-font = the number font "{ $value }" is not offered; use Roboto or Arial
word-appearance-circle_size_ratio = circle_size_ratio
word-appearance-line_width_ratio = line_width_ratio
word-appearance-number_size_ratio = number_size_ratio
word-appearance-center_dot_mm = center_dot_mm
word-appearance-number_outline_mm = number_outline_mm
word-appearance-auto_leg_gap_mm = auto_leg_gap_mm
word-appearance-number_font = number_font
word-appearance-blend = the blend of the purple with the map
word-appearance-purple_cmyk = purple_cmyk
import-ppen-note-appearance-value-dropped = { $what } of the file is left out: the value is outside the range the project holds
word-adopted-appearance = appearance
error-edit-bad-appearance-choice = { $value } is not a value of { $what }
error-edit-blend-needs-layer = the blend layer needs the number of the map layer
error-edit-layer-needs-blend = a map layer number belongs to the blend layer only
error-edit-unset-and-set = { $what } is given and is to be taken back in one change; give only one
error-edit-purple-both-ways = give either a purple or the default purple, not both
mcp-tool-set-appearance = Set or reset the appearance of the event, the settings Purple Pen draws the courses and the sheet with. Give at least one value, which changes only the values given, or reset to remove the appearance. Ratios are 0.1 to 10, lengths 0 to 20 mm, each purple value 0 to 1, number_font Roboto or Arial. scale_sizes is none, relative_to_map or relative_to_15000. blend is off, blend or layer, and layer needs layer, the number of the map layer, 0 to 1000. purple_cmyk is four numbers; default_purple removes the colour; unset takes single values back to not set. A value never set stays absent, so Purple Pen keeps its default. Purple Pen applies the values; neither the editor preview nor freemapper-print draws them.
mcp-error-purple-needs-four = purple_cmyk needs four numbers (cyan, magenta, yellow, black), not { $count }
mcp-param-set-appearance-circle-size-ratio = The size of the control circles relative to the standard, 0.1 to 10 [default: unchanged]
mcp-param-set-appearance-line-width-ratio = The width of the course lines relative to the standard, 0.1 to 10 [default: unchanged]
mcp-param-set-appearance-center-dot-mm = The diameter of the centre dot in millimetres, 0 to 20 [default: unchanged]
mcp-param-set-appearance-number-size-ratio = The size of the control numbers relative to the standard, 0.1 to 10 [default: unchanged]
mcp-param-set-appearance-number-bold = Print the control numbers in bold [default: unchanged]
mcp-param-set-appearance-number-font = The font of the control numbers, Roboto or Arial [default: unchanged]
mcp-param-set-appearance-number-outline-mm = The width of the outline of the control numbers in millimetres, 0 to 20 [default: unchanged]
mcp-param-set-appearance-auto-leg-gap-mm = The size of the gaps Purple Pen cuts into legs by itself in millimetres, 0 to 20 [default: unchanged]
mcp-param-set-appearance-scale-sizes = How the symbol sizes scale: none, relative_to_map or relative_to_15000. It also decides under which scale Purple Pen keeps the circle gaps [default: unchanged]
mcp-param-set-appearance-blend = How the purple meets the map: off, blend or layer [default: unchanged]
mcp-param-set-appearance-layer = The number of the map layer below which the purple lies, 0 to 1000; only with blend layer [default: none]
mcp-param-set-appearance-purple-cmyk = The purple as cyan, magenta, yellow and black, each 0 to 1 [default: unchanged]
mcp-param-set-appearance-default-purple = Remove the purple, so that Purple Pen's own stays [default: false]
mcp-param-set-appearance-descriptions-purple = Print the description sheet in purple [default: unchanged]
mcp-param-set-appearance-ocad-overprint = Use the OCAD overprint colours [default: unchanged]
mcp-param-set-appearance-unset = Names of values to take back to not set, such as number_bold or blend; not together with a value for the same field [default: none]
mcp-param-set-appearance-reset = Remove the appearance of the event; values the linked Purple Pen file holds stay in the file [default: false]
editor-op-set-appearance = Change appearance
cli-event-appearance-set = appearance: { $count } values changed
cli-event-appearance-reset = appearance removed
cli-help-event-appearance = Set or reset the appearance of the event, the settings Purple Pen draws the courses and the sheet with
cli-arg-event-appearance-circle-size = The size of the control circles relative to the standard, 0.1 to 10
cli-arg-event-appearance-line-width = The width of the course lines relative to the standard, 0.1 to 10
cli-arg-event-appearance-center-dot = The diameter of the centre dot in millimetres, 0 to 20
cli-arg-event-appearance-number-size = The size of the control numbers relative to the standard, 0.1 to 10
cli-arg-event-appearance-number-bold = Print the control numbers in bold (true or false)
cli-arg-event-appearance-number-font = The font of the control numbers, Roboto or Arial
cli-arg-event-appearance-number-outline = The width of the outline of the control numbers in millimetres, 0 to 20
cli-arg-event-appearance-leg-gap = The size of the gaps Purple Pen cuts into legs by itself in millimetres, 0 to 20
cli-arg-event-appearance-scale-sizes = How the symbol sizes scale: none, relative_to_map or relative_to_15000
cli-arg-event-appearance-blend = How the purple meets the map: off, blend or layer
cli-arg-event-appearance-layer = The number of the map layer below which the purple lies, 0 to 1000, with --blend layer
cli-arg-event-appearance-purple = The purple as cyan, magenta, yellow and black, each 0 to 1, such as 0.1,0.9,0.2,0
cli-arg-event-appearance-default-purple = Remove the purple, so that Purple Pen's own stays
cli-arg-event-appearance-descriptions-purple = Print the description sheet in purple (true or false)
cli-arg-event-appearance-ocad-overprint = Use the OCAD overprint colours (true or false)
cli-arg-event-appearance-unset = Take a value back to not set, by its name such as number_bold; repeatable
cli-arg-event-appearance-reset = Remove the appearance of the event
cli-arg-event-appearance-json = Print the answer of the MCP tool as JSON
editor-appearance-heading = Appearance
editor-appearance-note = Purple Pen applies these values. The preview here and freemapper-print do not draw them.
editor-appearance-unset = Not set
editor-appearance-yes = Yes
editor-appearance-no = No
editor-appearance-circle-size = Circle size (ratio)
editor-appearance-line-width = Line width (ratio)
editor-appearance-center-dot = Centre dot (mm)
editor-appearance-number-size = Number size (ratio)
editor-appearance-number-outline = Number outline (mm)
editor-appearance-leg-gap = Automatic leg gap (mm)
editor-appearance-number-bold = Numbers in bold
editor-appearance-descriptions-purple = Description sheet in purple
editor-appearance-ocad-overprint = OCAD overprint colours
editor-appearance-number-font = Number font
editor-appearance-scale-sizes = Scale the symbol sizes
editor-appearance-scale-none = Not at all
editor-appearance-scale-relative-to-map = With the map
editor-appearance-scale-relative-to-15000 = For 1:15000
editor-appearance-blend = Purple on the map
editor-appearance-blend-off = Covers the map
editor-appearance-blend-blend = Blends with the map
editor-appearance-blend-layer = Below a map layer
editor-appearance-layer = Map layer
editor-appearance-purple-c = Purple, cyan (0 to 1)
editor-appearance-purple-m = Purple, magenta (0 to 1)
editor-appearance-purple-y = Purple, yellow (0 to 1)
editor-appearance-purple-k = Purple, black (0 to 1)
editor-appearance-purple-incomplete = The purple needs all four values, or none.
editor-appearance-nothing = Nothing to change: no value differs from the event.
editor-appearance-default-purple = Use Purple Pen's purple
editor-appearance-reset = Remove appearance
editor-status-appearance-changed = Appearance changed.
