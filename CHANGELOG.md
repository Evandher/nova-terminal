# Changelog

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
