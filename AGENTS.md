# Nova Terminal

Native Rust desktop app, Windows 11 first. No browser runtimes or network services.
Keep the terminal a real ConPTY + alacritty VT implementation. Never parse shell
commands from keyboard input or intercept a TUI's normal input for history.
Use event driven rendering and bounded buffers. Do not poll directories.
Protect dirty documents against external changes and never overwrite silently.
Run cargo fmt, cargo test, cargo clippy and release build after substantive changes.
Update README.md and TRACKER.md with verified behavior and honest limitations.
Keep the installer per-user and build it from the checked ZIP. Preserve the stable
AppId and never package or remove data/. Test installation only on disposable
Windows runners. Keep the portable build independent of the setup compiler.
Do not modify global configuration. Toolchains and build caches are project local.

Visual system: maintain the TOML schema and palette in palette.rs, the built-ins in
docs/themes/, shared widgets in theme.rs and preferences in appearance.rs. Preserve
the v1 theme format, old workspaces and the truecolor path. Keep decorative
elements outside the VT grid and disable them for alternate-screen programs.
Keep the decorated Windows caption native; match its opaque colors through winit.
Avoid icon fonts, runtime image decoders, animation timers and expensive effects.
The Nova icon is checked in under assets/ and embedded with the Windows SDK resource
compiler by build.rs. Do not add a heavy resource or styling dependency for it.
For visual checks, scripts/measure.ps1 -Review palette|markdown|split|appearance|creator|alba|bosque|git|library renders the
real UI without persisting that temporary view. Preserve measured before/after
data in docs/benchmarks and describe the comparison in docs/UI_REDESIGN.md.
