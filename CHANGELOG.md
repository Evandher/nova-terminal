# Changelog

## 0.1.3 · Luna

- Install per user from a bilingual Windows setup, or continue using the portable ZIP.

- Choose Luna, Bosque, Alba or a custom theme per project.
- Create and import portable TOML themes with a ten-color editor.
- Explore six settings sections, new Git, history and prompt views, and updated split panes.
- Customize density, cursor, default shell, line wrapping and Markdown view.
- Keep the optional pixel landscape outside the terminal grid and hide it for alternate-screen programs.
- See [Windows measurements](PERFORMANCE.md) and the [theme guide](docs/THEMES.md).

## 0.1.2 · Terminal sessions

- Keep split panes in place when focusing a visible terminal tab. Pane headers identify each session.
- Follow the active terminal in the explorer, with a folder override saved per session.
- Close a document or exit Nova Terminal without saving pending edits.
- Use the embedded Nova logo in the title bar and Windows taskbar.

## 0.1.1 — 2026-12-10 · Nova Graphite

- Shared opaque graphite surfaces and jade accents, with a native Windows caption.
- Activity rail, vector file-type icons, custom terminal/document tabs and subtle separators.
- Searchable keyboard command palette and compact project/resource status bar.
- Consistent editor/Markdown styling and an embedded multi-resolution Nova icon.
- No runtime dependencies added. Event-driven rendering retained: nine frames in
  both before/after workspace benchmarks, CPU 0.156% of one core, RAM +1.14 MiB.
- See [the visual review](docs/UI_REDESIGN.md) for screenshots and measurement limits.

## 0.1.0 — 2026-12-10 · Initial preview

The first public Nova Terminal release is a native Windows terminal workspace.

- Real ConPTY sessions with PowerShell 7, Windows PowerShell, CMD and Git Bash.
- Terminal tabs, a two-pane split, bounded scrollback, ANSI/truecolor/Unicode,
  selection, bracketed paste and native resizing.
- PowerShell and Bash command blocks with searchable project history.
- A lazy file tree, an integrated text editor, syntax highlighting and Markdown
  edit/preview/split views.
- Native file notifications, dirty-buffer conflict protection and recovery copies.
- Project sessions, a prompt library, a command palette, Git status/diff and
  process CPU/RAM metrics.
- Software rendering, a VM mode, static CRT and a portable Windows x64 package.
- Ten automated tests, including real shells and an interactive TUI fixture.

Full-process startup is still above the original 500 ms goal in the documented
measurement. Authenticated Claude Code/Codex sessions, full Kitty keyboard
support, nested splits and editor virtualization remain on the roadmap.

See [PERFORMANCE.md](PERFORMANCE.md) and [TRACKER.md](TRACKER.md).
