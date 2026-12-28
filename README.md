<p align="center">
  <img src="docs/assets/banner.svg" alt="Nova Terminal — a native workspace for AI-assisted development" width="100%" />
</p>

<p align="center">
  <a href="https://github.com/Evandher/nova-terminal/actions/workflows/windows.yml"><img src="https://github.com/Evandher/nova-terminal/actions/workflows/windows.yml/badge.svg" alt="Windows build" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-bb9bff?labelColor=20252d" alt="MIT license" /></a>
  <img src="https://img.shields.io/badge/platform-Windows%2011-91b9d2?labelColor=20252d" alt="Windows 11" />
  <img src="https://img.shields.io/badge/status-early%20preview-e5c07b?labelColor=20252d" alt="Early preview" />
</p>

<p align="center">
  <a href="https://github.com/Evandher/nova-terminal/releases/download/v0.1.3/NovaTerminal-Setup-win11-x64.exe"><strong>Install v0.1.3 for Windows 11 x64</strong></a>
  &nbsp; · &nbsp; <a href="https://github.com/Evandher/nova-terminal/releases/download/v0.1.3/NovaTerminal-Setup-win11-x64.exe.sha256">Installer SHA-256</a>
  &nbsp; · &nbsp; <a href="https://github.com/Evandher/nova-terminal/releases/download/v0.1.3/NovaTerminal-win11-x64.zip">Portable ZIP</a>
  &nbsp; · &nbsp; <a href="https://github.com/Evandher/nova-terminal/releases/download/v0.1.3/SHA256SUMS.txt">ZIP SHA-256</a>
  &nbsp; · &nbsp; <a href="docs/README.es.md">Español</a>
  &nbsp; · &nbsp; <a href="TRACKER.md">Roadmap</a>
  &nbsp; · &nbsp; <a href="CONTRIBUTING.md">Contribute</a>
</p>

## Your terminal. Your project. Less overhead.

Nova Terminal is a native Rust terminal workspace for developers working with
AI coding agents such as Claude Code and Codex. It brings real terminal sessions,
project files and lightweight document editing into one workspace.

The terminal stays in focus while the explorer and Markdown editor open beside it.

No Electron, Tauri, WebView or embedded browser. No telemetry or cloud account
required by Nova Terminal.

<p align="center">
  <img src="docs/assets/luna-workspace.png" alt="Actual Nova Terminal software-rendered interface, with a project tree and PowerShell terminal" width="100%" />
</p>

> **Early preview.** Core workflows run and are covered by real ConPTY tests.
> Complete authenticated Claude Code/Codex sessions and low-resource VM performance
> still need validation. See [known limitations](#current-boundaries) before adopting it.

## Built around the terminal

### Luna and community themes

Nova Terminal v0.1.3 opens with **Luna**. Use the theme selector in the
top bar to try **Bosque** or **Alba**. Each project remembers its theme,
density and optional landscape.

Open **Configuración → Apariencia → Crear tema** to edit ten colors, preview
the result and save your own TOML file. Share just the file in `data/themes/`.
See the [theme guide](docs/THEMES.md) and [example files](docs/themes).

| Bosque · mint on deep green | Alba · copper on ivory |
| --- | --- |
| [![Bosque](docs/assets/luna-bosque.png)](docs/assets/luna-bosque.png) | [![Alba](docs/assets/luna-alba.png)](docs/assets/luna-alba.png) |

<details>
<summary>Appearance settings and theme creator</summary>

![Choose a theme and density](docs/assets/luna-appearance.png)

![Create a custom palette](docs/assets/luna-creator.png)

</details>

<details>
<summary>Split terminals, Markdown and command palette</summary>

![Independent PowerShell sessions](docs/assets/luna-split.png)

![Markdown preview](docs/assets/luna-markdown.png)

![Command palette](docs/assets/luna-palette.png)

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

### Windows installer

1. Download [NovaTerminal-Setup-win11-x64.exe](https://github.com/Evandher/nova-terminal/releases/download/v0.1.3/NovaTerminal-Setup-win11-x64.exe) and run it under your Windows account.
2. Choose whether to add a desktop shortcut and select **Install**.
3. Launch **Nova Terminal** from Start. The installer supports English and Spanish and requires no administrator rights.

The installer is unsigned. Windows SmartScreen may show a warning. Compare
`Get-FileHash .\NovaTerminal-Setup-win11-x64.exe -Algorithm SHA256` with the
[published checksum](https://github.com/Evandher/nova-terminal/releases/download/v0.1.3/NovaTerminal-Setup-win11-x64.exe.sha256) before running it.

**Updating** · Save your work, close Nova, then run the new installer. Settings,
history, themes and saved layouts stay in `%LOCALAPPDATA%\Programs\Nova Terminal\data`.
Uninstall from **Settings → Apps → Installed apps**. Nova leaves that folder in place.

**Moving from the ZIP** · Before launching the installed app, close the portable copy
and copy its `data` folder into `%LOCALAPPDATA%\Programs\Nova Terminal\`.
Back up both folders first if the destination already contains data. Running shells
cannot transfer between copies.

### Portable Windows app

1. Open the [v0.1.3 release](https://github.com/Evandher/nova-terminal/releases/tag/v0.1.3).
2. Download and extract **NovaTerminal-win11-x64.zip** into a writable folder.
3. Run **NovaTerminal.exe**. Keep the included **shell/** directory beside it.
4. Click the project name in the header to open another workspace, or pass a directory when launching:

~~~powershell
.\NovaTerminal.exe 'D:\projects\my-project'
~~~

**Updating from v0.1.2?** Close Nova and back up your `data/` directory. Extract the new package into the same folder and keep `data/` in place to restore your projects.

**Requirements:** Windows 11 x64. PowerShell 7, Git Bash and Git must be installed
to use their respective integrations; Windows PowerShell and CMD are also supported.
Git Bash currently uses its standard Program Files installation path.

Sessions start without user profiles for predictable startup. You can load a
profile manually in the shell. Nova does not change global profiles, PATH or the
Windows execution policy.

### Everyday controls

When closing a document with unsaved edits, choose **Cerrar sin guardar**
to discard the edits, **Guardar y cerrar** to keep them, or **Cancelar** to keep
editing. **Cerrar sin guardar** is also available when exiting Nova Terminal.

In split view, the **Izquierda** and **Derecha** headers identify each session. Click
either header or its terminal to focus it. Selecting a tab already visible
keeps it on its side. Selecting another tab replaces the focused pane's view.
Closing a visible session leaves its partner open.

The explorer follows the focused terminal. Click its folder name to pin a
different directory for that session, or select **Seguir directorio de la terminal**
to use the shell's reported working directory. A pinned folder changes what
you browse. Commands continue running in the shell's working directory.

| Action | Control |
| --- | --- |
| Command palette | Ctrl+K |
| New default shell | Ctrl+Shift+T |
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

Three local Windows runs per build, with one PowerShell session and a hidden
1280 × 800 window. The table reports medians for the Nova process alone.

| Metric | v0.1.2 | Luna |
| --- | ---: | ---: |
| Working set | 26.50 MiB | 29.64 MiB |
| Idle CPU relative to one core | 0.156% | 0.156% |
| App entry to first presented frame | 92 ms | 90 ms |
| Launch to first-frame signal | 126 ms | 120.5 ms |

The first launch of Luna took 916.4 ms, above the 500 ms target.
[All six samples](docs/benchmarks/luna.csv) were collected on the development
machine. Performance in a constrained VM remains unverified.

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
Clippy, real-shell/TUI tests, a release build and the installer lifecycle.

To build the installer after `.\build.ps1 -Release`, run
`.\scripts\installer.ps1 -FetchCompiler` in PowerShell 7. The script downloads a
pinned [Inno Setup](https://jrsoftware.org/inno-setup/downloads) compiler, checks its
hash and publisher, and extracts it under `.tools`. Subsequent builds work offline
without `-FetchCompiler`. Find the setup EXE and its SHA-256 in `target\installer`.

To package an already published ZIP, run the Windows workflow manually with the
ZIP's SHA-256 as `portable_sha256`. This uses the release matching Cargo.toml and
tests the resulting installer on a disposable Windows runner.

### A small, modular core

| Module | Responsibility |
| --- | --- |
| app.rs | Native event loop, workspace and panels |
| terminal.rs | ConPTY sessions, VT emulation, shell markers and input queue |
| terminal_view.rs | Visible grid, selection and terminal input |
| theme.rs / brand.rs | Vector icons, tabs and native app identity |
| document.rs | Editing buffers, safe saves and conflict handling |
| palette.rs / appearance.rs / landscape.rs | Theme format, settings, color editor and cached pixel art |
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
