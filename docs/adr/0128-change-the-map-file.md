# 0128: Change the map file of an event

Status: Accepted, 2026-12-16 *(Claude's call)*. Follows ADR 0127.

## Context and decision

A map is redrawn in Mapper and saved as a new file, or moved to another folder. The project then points at the old file. `event set-map PROJECT MAP` (MCP `set_event_map`) points the project at another `.omap` or `.xmap` and changes nothing else.

- **Same scale.** The new map must have the scale of the old one. Another scale would put every position in the wrong place, so it is refused with both scales named.
- **Same place.** Every control and every point of a special object must lie inside the extent of the new map. The first one that does not is named by its code or id. The design allowed a move together with the change (`--transform`); that stays two commands, `event transform` and then `set-map`, because two steps are clearer than one that does both *(Claude's call)*.
- **Path.** The new path is stored the way `init` stores it, relative to the project file. The link to a `.ppen` keeps its path.
- **Map kind.** The check that `init` makes on a forest map (ISOM 2017-2 only, ADR 0092) runs on the new map too.
- **Editor.** Not in the editor: the person rarely changes the map and the file dialog of a browser cannot give a path. CLI and MCP only.

## Consequences

A redrawn map does not need a new project and loses no course, class or accepted finding. Older project files read as before. One case stays open: when the new map is shifted so far that moved positions would lie off the old map, `event transform` refuses them, and `set-map` refuses the unmoved ones. The person then edits the project file's `sources.map` by hand or moves the map back in Mapper.
