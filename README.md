<p align="center">
  <img src="docs/assets/banner.svg" alt="Nova Terminal — a native workspace for AI-assisted development" width="100%" />
</p>

<p align="center">
  <a href="https://github.com/Evandher/nova-terminal/actions/workflows/windows.yml"><img src="https://github.com/Evandher/nova-terminal/actions/workflows/windows.yml/badge.svg" alt="Windows build" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-a0dfce?labelColor=20252d" alt="MIT license" /></a>
  <img src="https://img.shields.io/badge/platform-Windows%2011-91b9d2?labelColor=20252d" alt="Windows 11" />
  <img src="https://img.shields.io/badge/status-early%20preview-e5c07b?labelColor=20252d" alt="Early preview" />
</p>

<p align="center">
  <a href="https://github.com/Evandher/nova-terminal/releases/download/v0.1.2/NovaTerminal-win11-x64.zip"><strong>Download v0.1.2 for Windows</strong></a>
  &nbsp; · &nbsp; <a href="https://github.com/Evandher/nova-terminal/releases/download/v0.1.2/SHA256SUMS.txt">SHA-256</a>
  &nbsp; · &nbsp; <a href="docs/README.es.md">Español</a>
  &nbsp; · &nbsp; <a href="TRACKER.md">Roadmap</a>
  &nbsp; · &nbsp; <a href="CONTRIBUTING.md">Contribute</a>
</p>

## Your terminal. Your project. Less overhead.

Nova Terminal is a native Rust terminal workspace for developers working with
AI coding agents such as Claude Code and Codex. It brings real terminal sessions,
project files and lightweight document editing into a single graphite workspace.

Inspired by Warp and Zed, with a deliberately narrow scope: **a terminal-first
workspace, not a full IDE**.

No Electron, Tauri, WebView or embedded browser. No telemetry or cloud account
required by Nova Terminal.

<p align="center">
  <img src="docs/assets/screenshot.png" alt="Actual Nova Terminal software-rendered interface, with a project tree, PowerShell terminal and document editor" width="100%" />
</p>

> **Early preview.** Core workflows run and are covered by real ConPTY tests.
> Complete authenticated Claude Code/Codex sessions and low-resource VM performance
> still need validation. See [known limitations](#current-boundaries) before adopting it.

## Built around the terminal

### Nova Graphite

The native interface now has a shared graphite palette, jade accents, a compact
activity rail, extension-aware file icons, custom terminal/document tabs and a
keyboard-driven command palette. Native Windows title controls, Snap and window
resizing remain in Windows' hands. The header, window and taskbar share the Nova logo.
If a previously pinned shortcut still shows an old icon, unpin it and pin the
button for the updated Nova Terminal window.

Icons are painted from small vector primitives; there are no extra icon fonts,
styling libraries, blur, translucent panels or animation loops. See the
[visual review and measured before/after comparison](docs/UI_REDESIGN.md).

<details>
  <summary>Command palette and Markdown preview</summary>
  <p><img src="docs/assets/ui-palette.png" alt="Nova Graphite command palette with searchable actions and keyboard shortcuts" width="100%" /></p>
  <p><img src="docs/assets/ui-markdown.png" alt="Rendered Markdown beside a PowerShell session in Nova Graphite" width="100%" /></p>
</details>

| Area | Available in the preview |
| --- | --- |
| **Real terminals** | ConPTY + Alacritty emulation; PowerShell 7, Windows PowerShell, CMD and Git Bash |
| **Interactive programs** | ANSI, Unicode, truecolor, alternate screen, resizing, keyboard input, selection and bracketed paste |
| **Workspace layout** | Terminal tabs, a two-pane terminal split and resizable, hideable side panels |
| **Command blocks** | Session-local PowerShell/Bash integration, bounded output and searchable project history |
| **Project files** | Lazy tree with virtualized rows; create, edit, rename and delete files |
| **Lightweight editing** | UTF-8 text, syntax highlighting, Markdown edit / preview / split views |
| **Agent-friendly files** | Native filesystem events, automatic clean-buffer reloads, dirty-buffer conflict protection and recovery copies |
| **Developer tools** | Git branch/status/diff, a reusable prompt library, command palette and confirmed script execution |
| **Project memory** | Restore shell tabs/directories, open files and preferences per project |

Markdown, SQL, PowerShell, JSON, YAML, XML, TOML and plain text fit the intended
editing workflow. The editor has a **4 MiB file limit**; it is not a large-log viewer.

## Get started

### Portable Windows app

1. Open the [v0.1.2 release](https://github.com/Evandher/nova-terminal/releases/tag/v0.1.2).
2. Download and extract **NovaTerminal-win11-x64.zip** into a writable folder.
3. Run **NovaTerminal.exe**. Keep the included **shell/** directory beside it.
4. Click the project name in the header to open another workspace, or pass a directory when launching:

~~~powershell
.\NovaTerminal.exe 'D:\projects\my-project'
~~~

**Requirements:** Windows 11 x64. PowerShell 7, Git Bash and Git must be installed
to use their respective integrations; Windows PowerShell and CMD are also supported.
Git Bash currently uses its standard Program Files installation path.

Sessions start without user profiles for predictable startup. You can load a
profile manually in the shell. Nova does not change global profiles, PATH or the
Windows execution policy.

### Everyday controls

When closing a document with unsaved edits, choose **Close without saving**
to discard the edits, **Save and close** to keep them, or **Cancel** to keep
editing. **Close without saving** is also available when exiting Nova Terminal.

In split view, the **Left** and **Right** headers identify each session. Click
either header or its terminal to focus it. Selecting a tab already visible
keeps it on its side. Selecting another tab replaces the focused pane's view.
Closing a visible session leaves its partner open.

The explorer follows the focused terminal. Click its folder name to pin a
different directory for that session, or select **Follow terminal directory**
to use the shell's reported working directory. A pinned folder changes what
you browse. Commands continue running in the shell's working directory.

| Action | Control |
| --- | --- |
| Command palette | Ctrl+K |
| New PowerShell terminal | Ctrl+Shift+T |
| Save the focused editor | Ctrl+S |
| Copy terminal selection | Ctrl+Shift+C |
| Paste | Ctrl+V |
| Select inside a mouse-reporting TUI | Shift + drag |
| File operations / run script | Explorer context menu |
| Resize panels | Drag a separator |

**Prompts** stores reusable text locally. Insert does not press Enter; multiline
insertion requires bracketed-paste support, otherwise use Copy. Scripts launched
from the explorer/editor require confirmation and must be saved first.

## Native, and measured

Performance is a design constraint. Rendering waits for events, scrollback is
bounded, the explorer loads directories on expansion, and the terminal/tree/history
draw visible rows. VM mode uses software rendering with a configurable frame cap.

One local Windows measurement, excluding shell/agent child processes:

| Metric | Observed |
| --- | ---: |
| Process working set | **45.46 MiB** |
| Idle CPU, relative to one core | **0.156%** |
| App entry → first presented frame | **209 ms** |
| External launch → observed first-frame signal | **1.98 s** |
| Windows executable | **~7.81 MiB** |

The external startup measurement **does not meet the original <500 ms target**.
These numbers are a single local sample with a hidden native window that renders
real frames, one PowerShell session and two restored documents—not a VM guarantee.

Read [PERFORMANCE.md](PERFORMANCE.md) for methodology, discarded measurements,
tradeoffs and reproduction. The application uses static CRT and system Windows
DLLs; no Visual C++ Redistributable installation is required for the portable app.

## Build from source

Install Rust stable **x86_64-pc-windows-msvc**, Visual C++ build tools and Windows SDK.
For the full integration suite, also install PowerShell 7 and Git Bash.

~~~powershell
git clone https://github.com/Evandher/nova-terminal.git
cd nova-terminal
.\build.ps1 -Test -Release
~~~

Or run the checks directly:

~~~powershell
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked -- --test-threads=1
cargo build --locked --release
~~~

The build script creates **dist/NovaTerminal.exe** and the portable ZIP.
The checked-in Cargo.lock pins dependency resolution. Windows CI runs formatting,
Clippy, real-shell/TUI tests and a release build.

### A small, modular core

| Module | Responsibility |
| --- | --- |
| app.rs | Native event loop, workspace and panels |
| terminal.rs | ConPTY sessions, VT emulation, shell markers and input queue |
| terminal_view.rs | Visible grid, selection and terminal input |
| theme.rs / brand.rs | Graphite visual tokens, vector icons, tabs and native app identity |
| document.rs | Editing buffers, safe saves and conflict handling |
| markdown.rs | Rendered Markdown and preview cache |
| state.rs | Portable TOML settings and project sessions |
| platform.rs | Shell and Git process integration |

The stack uses winit, egui, softbuffer, alacritty_terminal, portable-pty, notify,
pulldown-cmark, syntect, serde/TOML and sysinfo. Git CLI keeps the first version
small. Ropey, SQLite and wgpu are not included where the current implementation
does not need them.

## Current boundaries

- Windows 11 is the only implementation target today; Linux is a future direction.
- Authenticated Claude Code/Codex sessions still need end-to-end validation.
- Traditional VT and basic CSI-u disambiguation are implemented; full Kitty
  keyboard/advanced IME support remains open.
- CMD has its native history, but does not produce Nova command blocks/UI history.
- The editor composes complete buffers; full editor virtualization is pending.
- There are no nested terminal splits or Git stage/commit operations.
- Markdown preview is text-oriented; it does not render images or execute HTML.
- Git lists untracked files in status, but its diff view covers tracked changes.

The detailed checklist lives in [TRACKER.md](TRACKER.md). We prefer visible
limitations and reproducible bugs over compatibility claims that have not been tested.

## Local by default

Settings, project sessions, prompt text and history live in **data/** beside the
executable. This directory can contain private commands and documents; it is
excluded from Git and release packages. Nova does not transmit it.

Your shell commands and AI tools remain separate child processes with their own
permissions, configuration and network behavior. Nova itself does not sandbox them.

## Help shape Nova

Bug reports, small pull requests and VM benchmarks are welcome. Start with
[CONTRIBUTING.md](CONTRIBUTING.md), the [issue templates](https://github.com/Evandher/nova-terminal/issues/new/choose)
and [security guidance](SECURITY.md).

Built on the work of the Rust terminal and GUI communities, especially
[Alacritty](https://github.com/alacritty/alacritty), [egui](https://github.com/emilk/egui),
[winit](https://github.com/rust-windowing/winit), [portable-pty](https://github.com/wezterm/wezterm/tree/main/pty)
and [softbuffer](https://github.com/rust-windowing/softbuffer).

**[MIT licensed](LICENSE).** Created by [Evandher](https://github.com/Evandher).
Dependencies retain their own [licenses and notices](docs/THIRD_PARTY_LICENSES.txt).
