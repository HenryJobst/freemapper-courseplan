# 0132: The signage look for the editor and the start page

Status: Accepted, 2026-12-17. Uses the opt-in layer of core ADR 0055, as freemapper-print does (its ADR 0090).

## Context

freemapper-print's editor has a new look: flat colour, one orange, one family of pictograms. It lives in freemapper-core (ADR 0055, since v0.43.0) as a second stylesheet that a page switches on. courseplan already pins a core that has it (v0.46.0). Its pages had their own stylesheet with a purple accent, a dark map background in the dark scheme and tree rows marked by text signs.

## Decision

- **The editor and the start page use the layer** *(user)*. Both link `suite/suite.css` and `suite/suite-signage.css` and set `class="frame signage"`. `app.css` keeps what only courseplan has: panes, map and overlay, properties, drawer and panels, and the pictogram of each tree row. The rules of the look are in freemapper-print's `DESIGN.md`; courseplan has no copy of it.
- **The accent is the suite's orange** *(user)*. It fills what is selected (tree row, chosen tool, description symbol, report tab) and the one primary action: "Print" in the toolbar and the confirming button of each dialog. It is not a text colour. Links take `--sev-hint`.
- **The map stays light in both schemes** *(Claude's call)*. `#map-svg` sets the light values of the tokens the overlay uses, so the course overprint, the findings and the knock-outs look the same in the dark scheme. Marks drawn on the map (selection halo, drafts, bends, gap handles, score candidates) are `--pick` blue. Purple is left only as the course overprint (`--course`).
- **Pictograms** *(Claude's call)*. courseplan's own SVG files in `web/icons/` follow print's: a 24 px grid, a rounded square with the glyph cut out, masked and tinted by CSS. The tree knows keys and labels only, so a row also gets `data-icon` with the kind of its course, control or special object. Findings and the status bar use the suite's severity icons. The signs on the map keep their shapes.
- **No core change.** Where the layer lacks something, `app.css` adds it: menu entries without the button outline, a toolbar that wraps, normal weight for checkbox rows, and no grey hover over a selected description symbol. The start page has no title bar and sets its own one-row grid.

- **Narrow windows and keyboard** *(Claude's call)*. Up to 800 px the panes are blocks in one scrolling column, the tree capped at 35 % of the window height and the map drawing at 60 %. The status line wraps at any width when its fields do not fit; the message has no width of its own, so it never adds a line. The menu bar comes before the panes in the document, because it is on top of them, and holds a visually hidden `h1`.

- **Targets and font size** *(user, after an audit)*. Buttons are at least 24 px high (WCAG 2.5.8). `app.css` sets the body's font size in `rem`, which is the suite's 14 px at the browser's default, and the break to one column is in `em`. The light values of the map stay a copy, because the suite declares them on the body only; a test compares them with `suite-signage.css`.

## Consequences

The size limit for the editor's own files rises from 340 to 350 KiB: the pictograms and the map issue point controls (ADR 0131) together come to 343 KiB.

The tests check that both pages link the layer, that every picture the stylesheet names is served and that the assets keep the suite's page rules (`page-rules` feature of `freemapper-web`, a test dependency only). `tests/e2e/look.test.mjs` reads the computed styles in both schemes; like the other browser tests it is not in CI (ADR 0105).

The pictures in the manual still show the old look and have to be retaken. Core's layer has the same two gaps that `app.css` closes here (the menu outline, and a tree row without `--glyph` shows a filled square where the comment in the file says it shows none); they are worth fixing in core. Cost if wrong: remove the two stylesheet links and the class, and restore the old `app.css`.
