# Changelog

All notable changes to DevMark are listed here. DevMark follows
[Semantic Versioning](https://semver.org/): before 1.0, the interface and the data format may still change.

## [Unreleased]

### Added

- **Pages:** a German start page at [/de/](https://casoon.github.io/devmark/de/), linked from the language switch; the docs stay English.
- **Interface:** quick open (`Cmd/Ctrl-P`) also lists commands that so far existed only in the menu (“Notizordner wählen …“, “Backup jetzt erstellen“, “Auswahl als Notiz“ and others), so they work on Linux and Windows too.
- **Notes:** when a note changed on disk between opening and saving, a notification names the conflict copy `Name (Konflikt).md` and the editor reloads the on-disk version, so the next autosave cannot overwrite it (#16). Notes that cannot be read are reported once after start and rescan.
- **Workspace:** saving a file that changed on disk since it was loaded asks “Überschreiben“ or “Abbrechen“ first (#16).

### Changed

- **CLI:** `devmark-typst` no longer replaces an existing `.typ` file with different content; builds that convert the same document repeatedly need the new `--force`. See [devmark-typst](https://casoon.github.io/devmark/docs/reference/devmark-typst/).
- **Contributors:** CI also runs clippy and the tests on Windows (#20).
- **Notes:** deleting a note permanently from the trash asks for confirmation first and reports the result.
- **Interface:** navigation rows, note list rows and the document type choice can be reached with Tab, show a focus ring and react to Enter/Space and the arrow keys; title bar switches and tabs carry labels for screen readers.
- **Interface:** hints and menus name the platform key (Cmd on macOS, Strg elsewhere); the menu entry reads “Notizordner zeigen“.
- **Interface:** input fields have a stronger border in light and dark mode.
- **Editor:** word count and outline update 200 ms after the last keystroke, and the preview takes the text only when its delay has passed, so typing in large files no longer copies the document per key (#23).
- **Notes:** the note list, search and autosave no longer read the full text of every note; tags are fetched in one query and the title index is rebuilt only after renames and structural changes (#21).
- **Notes:** the vault scan on window activation runs in the background and the index is updated in a single transaction, which also speeds up the first indexing of large folders (#22).
- **Pages:** the project site uses the current shared theme (0.30.4).
- **Pages:** the home page offers the release downloads for macOS and Linux, shows quick open, today's note, the task view and `devmark --note`, and the footer links the Softwareentwicklung page on casoon.de.

### Fixed

- **Windows:** the notes, data and export folders use `USERPROFILE` when `HOME` is not set instead of a relative path, and `file:///C:/x` URLs open as `C:/x` (#20).
- **Notes:** a symlink in the notes folder that points back up no longer crashes the app on start (#13).
- **Notes:** notes that are not valid UTF-8 or cannot be read are no longer indexed as empty and are never overwritten (#14).
- **Notes:** an unreadable or missing notes folder no longer wipes the index, history and favourites on rescan (#19).
- **Notes:** changing only the case of a title (`# todo` to `# Todo`) renames the file instead of creating `Todo 2.md` (#31).
- **Notes:** notes and workspace files are written atomically; if a note changed on disk since it was opened, the editor's text is saved as `Name (Konflikt).md` instead of overwriting it, and moving a note no longer rewrites links from a stale copy (#16).
- **Workspace:** closing a modified file tab asks to save, discard or cancel instead of dropping the changes silently; the tab close button and “Wiederherstellen“ are at least 24 px high.
- **Notes:** failed saving, trashing, restoring, deleting, moving, favouriting and folder renaming show an error instead of a success message or nothing; quitting or switching the notes folder is stopped while a note cannot be saved.
- **Notes:** Escape cancels renaming a folder instead of applying the half-typed name.
- **Notes:** on a second computer or with a new index, notes in the trash get the full 30 days instead of being deleted for good on the next start.
- **Notes:** typing on in an open note whose file was deleted or renamed outside DevMark saves it again and says so, instead of dropping the text while showing it as saved.
- **Notes:** renaming or deleting a folder no longer lets the next autosave overwrite a note that changed on disk just before.
- **Notes:** restoring an earlier version first keeps a change made on disk and the text just typed in the history.
- **Notes:** the block view follows changes made outside it instead of writing its old text back, and formatting applies to the block being edited.
- **Workspace:** a note or file open in both halves of the split view shares its text, so saving always writes what was typed last.
- **Workspace:** quitting right after closing a tab still asks about other files with unsaved changes.
- **Workspace:** “Sichern“ when closing a tab or quitting asks before it overwrites a file that changed on disk since it was loaded.
- **Export:** converting to Typst again asks before it replaces a `.typ` file that was edited by hand or has unsaved changes.

## [0.4.0] - 2026-11-13

### Added

- **Notes:** an early block view (`Cmd/Ctrl-Shift-B`) shows a note as formatted blocks and edits the Markdown of the clicked one; unchanged notes stay byte-identical. See [Block view](https://casoon.github.io/devmark/docs/guides/notes/#block-view).
- **Workspace:** quick open (`Cmd/Ctrl-P`) finds notes and workspace files by name or folder; “Neu: …“ creates a note. See [Quick open](https://casoon.github.io/devmark/docs/getting-started/first-steps/#quick-open).
- **Notes:** nested tags (`#client/project`) show as a tree in the navigation; a parent tag also lists the notes of its sub-tags. See [Find](https://casoon.github.io/devmark/docs/guides/notes/#find).
- **Notes:** “Heute“ (`Cmd/Ctrl-Shift-J`) opens today's note `Journal/<date>.md` and creates it if needed. See [Write](https://casoon.github.io/devmark/docs/guides/notes/).
- **CLI:** `devmark --note "Text"` appends a dated entry to `Inbox.md` in the notes folder without opening a window. See [Capture from outside](https://casoon.github.io/devmark/docs/guides/notes/#capture-from-outside).
- **Notes:** an “Aufgaben“ view lists the open tasks of all notes, grouped by note; ticking one off writes `- [x]` into the file. See [Find](https://casoon.github.io/devmark/docs/guides/notes/#find).
- **Notes:** search hits show the folder path and can be sorted by last modified (default) or by relevance; the choice is remembered. See [Find](https://casoon.github.io/devmark/docs/guides/notes/#find).
- **Export:** HTML pages follow light and dark mode, use the `accent` colour and get a navigation over all pages; with `base_url` in `.devmark/export.toml` the export writes a `sitemap.xml`. See [Export as HTML](https://casoon.github.io/devmark/docs/guides/print-and-pdf/#export-as-html).

### Changed

- **Interface:** Typst files and code are set in JetBrains Mono (built in) across the full width of the editor instead of in the serif reading column; “Schrift“ in the navigation chooses the typeface for code and Typst and the one for Markdown. See [Writing](https://casoon.github.io/devmark/docs/guides/writing/).
- **Interface:** navigation, list, text and preview keep minimum widths, so a narrow window shrinks the preview and side columns first instead of squeezing the text.
- **Pages:** the home page shows the path of a document from Markdown to preview, PDF and web pages, and names the prebuilt downloads; the site uses the shared theme 0.12.12.

## [0.3.0] - 2026-11-11

### Changed

- **Interface:** the window's title bar holds two groups of switches – list, split, focus and print preview, cheat sheet, note history – and the Typst, HTML and PDF exports; in a narrow window the switches show icons only. The status bar keeps only save state, word count and reading time.
- **Interface:** “Document” and “Note” buttons at the top of the navigation create new entries; search moved to the top; larger icons and buttons throughout, with a teal accent for the main actions, headings in the editor and the dark theme.
- **Interface:** every tab has its own close button.
- **Notes:** the formatting bar now also shows for notes. Note rows show their tags; the selected row holds move, favorite and trash.
- **Print:** the preview header names the PDF and shows the build status as a badge.
- **Pages:** the project site uses the current shared theme (0.12.10).

### Fixed

- **Interface:** column widths stay intact after leaving focus mode or hiding the list, preview or cheat sheet.

## [0.2.0] - 2026-11-11

### Added

- **Download:** first public release, under Apache-2.0 or MIT – a universal app for macOS and an archive for Linux (x86_64), built in GitHub Actions with checksums and signed build provenance. See [Verify a download](https://casoon.github.io/devmark/docs/getting-started/installation/#verify-a-download).
- **Workspace:** one main folder with file tree, syntax highlighting, tabs and split view, and a switcher with recently used workspaces. Files from outside open as a single tab. See [First steps](https://casoon.github.io/devmark/docs/getting-started/first-steps/#workspace).
- **Interface:** three columns – navigation, list or file tree, text – with focus mode (Cmd/Ctrl-Shift-Enter) and a toggle for the list (Cmd/Ctrl-Shift-L).
- **Writing:** Markdown and Typst with formatting bar, insert list (`/` at the start of a line), syntax hints, cheat sheet, templates and an outline in the margin; save state, word count and reading time above the text. See [Writing](https://casoon.github.io/devmark/docs/guides/writing/).
- **Print:** live print preview next to the text with build status and warnings that jump to their line; PDF export through Typst, all offline; `accent` in the frontmatter colours headings, links, callouts and table headers. See [Print preview and PDF](https://casoon.github.io/devmark/docs/guides/print-and-pdf/).
- **Export:** a document or the whole notes folder as static HTML pages with one stylesheet, without JavaScript; links between notes keep working. See [Export as HTML](https://casoon.github.io/devmark/docs/guides/print-and-pdf/#export-as-html).
- **Notes:** plain Markdown files in a notes folder, with full-text search, `#tags`, favorites, `[[` links that stay valid when notes move, backlinks, version history, trash and daily backup. See [Notes](https://casoon.github.io/devmark/docs/guides/notes/).
- **Sync:** put the notes folder in any synced folder or a Git repository; DevMark picks up changes from outside when its window becomes active. See [Sync](https://casoon.github.io/devmark/docs/guides/sync/).
- **CLI:** `devmark-typst` converts Markdown and MDX to Typst or PDF. See [devmark-typst](https://casoon.github.io/devmark/docs/reference/devmark-typst/).
- **Docs:** project page with documentation at [casoon.github.io/devmark](https://casoon.github.io/devmark/).

### Security

- **Database:** `rusqlite` 0.41 bundles SQLite 3.54, which fixes RUSTSEC-2026-0459.
