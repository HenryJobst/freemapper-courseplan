# 0106: A call without a command opens the start page

Status: Accepted, 2026-11-30 *(agreed with freemapper and freemapper-print, see Context)*.

## Context

freemapper opens its area page when the program is started without an argument on a Windows console, which is what a
double click does (`opened_by_double_click`). courseplan had nothing like it: a bare call printed a usage error, and the
editor needs a project file, which a person who has only a map does not have yet. The user wants courseplan to open the
web interface when it starts without parameters, like freemapper *(user)*. The user chose a start page with a folder
browser, and chose that it applies on all systems and not only on Windows *(user)*.

freemapper-print plans the same for Windows only, so that scripts and agents do not start a server (issue #23 there,
the user's decision for print). freemapper has it on Windows only and has no recent list or folder browser to reuse.
Both keep their own lists *(agreed with freemapper and freemapper-print)*.

## Decision

- `freemapper-courseplan` without a command, also with only `--lang`, `--no-browser` and `--port N`, starts the start
  page. It counts only on a console: stdin and stdout are terminals, as in freemapper. A script or an assistant that
  calls it bare gets the usage message and no server *(Claude's call)*. `--help`, `--version` and every other call are
  unchanged.
- `freemapper-courseplan start [--port N] [--no-browser]` does the same without the console check, for tests and for
  launchers *(Claude's call)*.
- The page is served on 127.0.0.1 with the editor's guards (token, host and origin checks, security headers). It lists
  the projects opened lately (at most ten, in `recent.json` next to `settings.toml`, kept by `edit` and by the page) and a
  folder browser that starts in the documents folder, else the home folder. The browser shows folders, maps (`.omap`,
  `.xmap`) and projects (`*.courseplan.toml`) and nothing else. Hidden entries are left out. The server answers names and
  kinds, never file contents *(Claude's call)*.
- A project opens in the editor. A map gets `<name>.courseplan.toml` next to it, made like `init`; an existing project
  file is opened and never overwritten. The editor is a second server in the same process, and the page goes to its
  address in the same tab. Opening the same project twice shows the same editor. "Quit" on the page, "Close editor" in an
  editor and Ctrl+C end the whole process, with the layout editors of freemapper-print that an editor started.

## Consequences

- A person without a terminal can start from the downloaded program: macOS and Windows open a console for it, and the page
  does the rest. A file manager that starts it without a console (some Linux ones) still shows nothing; `start` helps there.
- The folder browser lets a holder of the token see names of folders and files on the machine. The token and the origin
  checks are the same as for the editor, which already reads and writes the project and the map.
- A project made from the page has the default title of `init`; the title is changed in the editor.
- Cost if wrong: the user can limit the start to Windows by changing `bare_start`'s console check to
  `cfg!(windows)`; `start` stays.
