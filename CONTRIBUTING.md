# Contributing to Nova Terminal

Nova Terminal is a terminal-first native Rust application, initially for Windows 11.
Small, focused contributions are welcome: terminal correctness, file safety,
accessibility, reproducible performance reports and Windows compatibility.

## Start here

1. Read [the README](README.md), [the tracker](TRACKER.md), and [AGENTS.md](AGENTS.md).
2. Open an issue before starting a large feature or changing the rendering stack.
3. Keep each pull request focused on one behavior. Explain the problem, the change
   and the validation you performed.

## Build and verify

Use Windows 11 x64, Rust stable with the MSVC toolchain, the C++ build tools and
Windows SDK. PowerShell 7 and Git Bash are required for the complete integration suite.

```powershell
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked -- --test-threads=1
.\build.ps1 -Release
```

The integration suite starts real ConPTY processes. Preserve that coverage when
changing keyboard input, terminal modes, shell hooks or resizing. File handling
changes should preserve the conflict and native watcher tests.

## Design boundaries

- Keep Rust native. No Electron, Tauri, WebView or embedded browser.
- Preserve the real PTY stream and a TUI's normal keyboard input.
- Use events and bounded buffers. Avoid background directory polling.
- Keep dirty buffers safe when agents edit files externally.
- Prefer fewer dependencies and measured tradeoffs over speculative abstractions.
- Record actual performance results, including regressions and unmet targets.
- Do not introduce telemetry or require an external account for the terminal itself.

## Reporting bugs

Include Windows version, Nova Terminal version, shell, reproduction steps and
whether VM mode is enabled. For TUI bugs, include the agent/application version.
Remove commands, tokens, paths and document content that you do not want public.
Never attach your entire `data/` directory or shell history to an issue.

By contributing, you agree that your contribution is licensed under the
[MIT license](LICENSE).
