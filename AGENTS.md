# Nova Terminal

Native Rust desktop app, Windows 11 first. No browser runtimes or network services.
Keep the terminal a real ConPTY + alacritty VT implementation. Never parse shell
commands from keyboard input or intercept a TUI's normal input for history.
Use event driven rendering and bounded buffers. Do not poll directories.
Protect dirty documents against external changes and never overwrite silently.
Run cargo fmt, cargo test, cargo clippy and release build after substantive changes.
Update README.md and TRACKER.md with verified behavior and honest limitations.
Do not modify global configuration. Toolchains and build caches are project local.
