use alacritty_terminal::{
    Term,
    event::{Event, EventListener, WindowSize},
    grid::Dimensions,
    term::{Config, TermMode},
    vte::{
        self,
        ansi::{self, Color, NamedColor, Rgb},
    },
};
use base64::Engine;
use portable_pty::{CommandBuilder, MasterPty, PtySize};
use std::{
    collections::VecDeque,
    io::{Read, Write},
    path::Path,
    sync::{Arc, Mutex, mpsc},
    thread,
};

#[derive(Clone)]
pub struct Listener(mpsc::Sender<Event>);
impl EventListener for Listener {
    fn send_event(&self, e: Event) {
        let _ = self.0.send(e);
    }
}
#[derive(Clone, Copy)]
pub struct Size {
    pub cols: usize,
    pub rows: usize,
}
impl Dimensions for Size {
    fn total_lines(&self) -> usize {
        self.rows
    }
    fn screen_lines(&self) -> usize {
        self.rows
    }
    fn columns(&self) -> usize {
        self.cols
    }
}
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Block {
    pub command: String,
    pub output: String,
    pub exit: Option<i32>,
}
#[derive(Default)]
pub struct Integration {
    pub blocks: VecDeque<Block>,
    pub cwd: Option<std::path::PathBuf>,
    active: bool,
    alternate: bool,
    pub prompt: bool,
}
impl vte::Perform for Integration {
    fn print(&mut self, c: char) {
        if self.active
            && !self.alternate
            && let Some(b) = self.blocks.back_mut()
            && b.output.len() < 128 * 1024
        {
            b.output.push(c);
        }
    }
    fn execute(&mut self, b: u8) {
        if b == b'\n' {
            self.print('\n');
        }
    }
    fn csi_dispatch(&mut self, p: &vte::Params, inter: &[u8], _: bool, action: char) {
        if inter == b"?" && p.iter().any(|p| matches!(p[0], 47 | 1047 | 1049)) {
            if action == 'h' {
                self.alternate = true;
            } else if action == 'l' {
                self.alternate = false;
            }
        }
    }
    fn osc_dispatch(&mut self, p: &[&[u8]], _: bool) {
        if p.len() < 3 || p[0] != b"777" {
            return;
        }
        if p[1] == b"begin" {
            self.prompt = false;
            if let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(p[2])
                && let Ok(command) = String::from_utf8(bytes)
            {
                self.blocks.push_back(Block {
                    command,
                    output: String::new(),
                    exit: None,
                });
                while self.blocks.len() > 100 {
                    self.blocks.pop_front();
                }
                self.active = true;
            }
        } else if p[1] == b"end" {
            if self.active
                && let Some(b) = self.blocks.back_mut()
            {
                b.exit = std::str::from_utf8(p[2]).ok().and_then(|s| s.parse().ok());
            }
            self.active = false;
        } else if p[1] == b"cwd"
            && let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(p[2])
            && let Ok(s) = String::from_utf8(bytes)
        {
            self.cwd = Some(s.into());
            self.prompt = true;
        }
    }
}
pub struct Terminal {
    pub id: u64,
    pub explorer_dir: Option<std::path::PathBuf>,
    pub name: String,
    pub term: Arc<Mutex<Term<Listener>>>,
    pub integration: Arc<Mutex<Integration>>,
    writer: mpsc::SyncSender<Vec<u8>>,
    master: Box<dyn MasterPty + Send>,
    child: Box<dyn portable_pty::Child + Send + Sync>,
    events: mpsc::Receiver<Event>,
    pub size: Size,
    pub error: Arc<Mutex<Option<String>>>,
    pub request_focus: bool,
    welcome_done: bool,
}
impl Terminal {
    pub fn welcome(&mut self) -> bool {
        if self.welcome_done {
            return false;
        }
        let term = self.term.lock().unwrap();
        if term
            .mode()
            .intersects(TermMode::ALT_SCREEN | TermMode::MOUSE_MODE)
            || term.grid().history_size() > 0
        {
            self.welcome_done = true;
            return false;
        }
        drop(term);
        self.welcome_done = self.integration.lock().unwrap().blocks.len() >= 3;
        !self.welcome_done
    }
    pub fn spawn(
        name: &str,
        root: &Path,
        scrollback: usize,
        ctx: egui::Context,
    ) -> anyhow::Result<Self> {
        Self::launch(name, root, scrollback, ctx, None)
    }
    pub fn spawn_script(
        name: &str,
        root: &Path,
        scrollback: usize,
        ctx: egui::Context,
        script: &Path,
    ) -> anyhow::Result<Self> {
        Self::launch(name, root, scrollback, ctx, Some(script))
    }
    fn launch(
        name: &str,
        root: &Path,
        scrollback: usize,
        ctx: egui::Context,
        run: Option<&Path>,
    ) -> anyhow::Result<Self> {
        let size = Size {
            cols: 100,
            rows: 30,
        };
        let pair = portable_pty::native_pty_system().openpty(PtySize {
            rows: 30,
            cols: 100,
            pixel_width: 0,
            pixel_height: 0,
        })?;
        let (program, mut args) = crate::platform::shell(name);
        let shell_dir = if cfg!(test) {
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("shell")
        } else {
            std::env::current_exe()?.parent().unwrap().join("shell")
        };
        if name == "Git Bash" && shell_dir.join("nova.bash").exists() {
            args = vec![
                "--rcfile".into(),
                shell_dir
                    .join("nova.bash")
                    .display()
                    .to_string()
                    .replace('\\', "/"),
                "-i".into(),
            ];
        }
        let mut cmd = CommandBuilder::new(program);
        cmd.args(args);
        cmd.cwd(root);
        cmd.env("TERM", "xterm-256color");
        cmd.env("COLORTERM", "truecolor");
        cmd.env("LANG", "C.UTF-8");
        let data = crate::state::project_dir(root);
        std::fs::create_dir_all(&data)?;
        cmd.env("NOVA_DATA_DIR", &data);
        if cfg!(test) {
            cmd.env("NOVA_TEST", "1");
        }
        if name.contains("PowerShell") {
            let script = if cfg!(test) {
                std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("shell/nova.ps1")
            } else {
                std::env::current_exe()?
                    .parent()
                    .unwrap()
                    .join("shell/nova.ps1")
            };
            if script.exists() {
                let mut command =
                    format!(". '{}'", script.display().to_string().replace('\'', "''"));
                if let Some(run) = run {
                    command.push_str(&format!(
                        "; & '{}'",
                        run.display().to_string().replace('\'', "''")
                    ));
                }
                cmd.args(["-NoExit", "-Command", &command]);
            } else if let Some(run) = run {
                cmd.args(["-NoExit", "-File", &run.display().to_string()]);
            }
        } else if let Some(run) = run {
            if name == "Git Bash" {
                cmd.args([
                    "-c",
                    &format!(
                        "bash -- '{}'",
                        run.display()
                            .to_string()
                            .replace('\\', "/")
                            .replace('\'', "'\\''")
                    ),
                ]);
            } else {
                anyhow::bail!("Script execution requires PowerShell or Git Bash");
            }
        }
        let child = pair.slave.spawn_command(cmd)?;
        drop(pair.slave);
        let mut reader = pair.master.try_clone_reader()?;
        let mut pty_writer = pair.master.take_writer()?;
        let (tx, events) = mpsc::channel();
        let term = Arc::new(Mutex::new(Term::new(
            Config {
                scrolling_history: scrollback,
                ..Config::default()
            },
            &size,
            Listener(tx),
        )));
        let integration = Arc::new(Mutex::new(Integration {
            cwd: Some(root.to_owned()),
            ..Integration::default()
        }));
        let error = Arc::new(Mutex::new(None));
        let (writer, input) = mpsc::sync_channel::<Vec<u8>>(64);
        let write_error = error.clone();
        let write_ctx = ctx.clone();
        thread::Builder::new()
            .name("nova-input".into())
            .spawn(move || {
                while let Ok(bytes) = input.recv() {
                    if let Err(e) = pty_writer
                        .write_all(&bytes)
                        .and_then(|_| pty_writer.flush())
                    {
                        *write_error.lock().unwrap() = Some(format!("PTY write: {e}"));
                        write_ctx.request_repaint();
                        break;
                    }
                }
            })?;
        let (t, i, e) = (term.clone(), integration.clone(), error.clone());
        thread::Builder::new()
            .name("nova-pty".into())
            .spawn(move || {
                let mut parser = ansi::Processor::<ansi::StdSyncHandler>::new();
                let mut observer = vte::Parser::new();
                let mut bytes = [0; 16384];
                loop {
                    match reader.read(&mut bytes) {
                        Ok(0) => {
                            *e.lock().unwrap() = Some("Shell exited".into());
                            ctx.request_repaint();
                            break;
                        }
                        Ok(n) => {
                            parser.advance(&mut *t.lock().unwrap(), &bytes[..n]);
                            observer.advance(&mut *i.lock().unwrap(), &bytes[..n]);
                            ctx.request_repaint();
                        }
                        Err(err) => {
                            *e.lock().unwrap() = Some(format!("PTY read: {err}"));
                            ctx.request_repaint();
                            break;
                        }
                    }
                }
            })?;
        Ok(Self {
            id: {
                static NEXT_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
                NEXT_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            },
            explorer_dir: None,
            name: name.into(),
            term,
            integration,
            writer,
            master: pair.master,
            child,
            events,
            size,
            error,
            request_focus: true,
            welcome_done: false,
        })
    }
    pub fn write(&mut self, bytes: &[u8]) -> anyhow::Result<()> {
        anyhow::ensure!(
            bytes.len() <= 1024 * 1024,
            "Terminal input exceeds the 1 MiB paste limit"
        );
        self.writer
            .try_send(bytes.to_vec())
            .map_err(|e| anyhow::anyhow!("PTY input queue: {e}"))?;
        Ok(())
    }
    pub fn insert(&mut self, text: &str) -> anyhow::Result<()> {
        let mode = *self.term.lock().unwrap().mode();
        anyhow::ensure!(
            mode.contains(TermMode::BRACKETED_PASTE) || !text.contains(['\r', '\n']),
            "Use Copy for multiline text in a shell without bracketed paste support"
        );
        let text = text.replace("\x1b[201~", "");
        let bytes = if mode.contains(TermMode::BRACKETED_PASTE) {
            format!("\x1b[200~{text}\x1b[201~").into_bytes()
        } else {
            text.into_bytes()
        };
        self.write(&bytes)
    }
    pub fn resize(&mut self, cols: usize, rows: usize) -> anyhow::Result<()> {
        let (cols, rows) = (cols.clamp(2, 500), rows.clamp(2, 300));
        if self.size.cols == cols && self.size.rows == rows {
            return Ok(());
        }
        self.master.resize(PtySize {
            rows: rows as u16,
            cols: cols as u16,
            pixel_width: 0,
            pixel_height: 0,
        })?;
        self.size = Size { cols, rows };
        self.term.lock().unwrap().resize(self.size);
        Ok(())
    }
    pub fn drain(&mut self) -> anyhow::Result<()> {
        while let Ok(event) = self.events.try_recv() {
            match event {
                Event::PtyWrite(s) => self.write(s.as_bytes())?,
                Event::TextAreaSizeRequest(f) => self.write(
                    f(WindowSize {
                        num_lines: self.size.rows as u16,
                        num_cols: self.size.cols as u16,
                        cell_width: 8,
                        cell_height: 18,
                    })
                    .as_bytes(),
                )?,
                Event::ColorRequest(n, f) => {
                    let c = indexed(n);
                    self.write(
                        f(Rgb {
                            r: c.r(),
                            g: c.g(),
                            b: c.b(),
                        })
                        .as_bytes(),
                    )?;
                }
                _ => {}
            }
        }
        Ok(())
    }
}
impl Drop for Terminal {
    fn drop(&mut self) {
        let _ = self.child.kill();
    }
}
pub fn indexed(n: usize) -> egui::Color32 {
    let v = crate::palette::p();
    if n == NamedColor::Background as usize {
        return v.bg;
    }
    if n == NamedColor::Foreground as usize {
        return v.text;
    }
    if n < 16 {
        let color = match n % 8 {
            0 => v.bg,
            1 => v.red,
            2 => v.green,
            3 => v.amber,
            4 => v.blue,
            5 => v.accent,
            6 => crate::palette::mix(v.green, v.blue, 50),
            _ => v.text,
        };
        return if n < 8 {
            color
        } else if n == 8 {
            v.muted
        } else {
            crate::palette::mix(color, v.text, 22)
        };
    }
    let [r, g, b] = if n < 232 {
        let v = n - 16;
        let c = |v: usize| if v == 0 { 0 } else { 55 + v as u8 * 40 };
        [c(v / 36), c(v / 6 % 6), c(v % 6)]
    } else if n < 256 {
        [8 + (n - 232) as u8 * 10; 3]
    } else {
        return v.text;
    };
    egui::Color32::from_rgb(r, g, b)
}
pub fn color(c: Color) -> egui::Color32 {
    match c {
        Color::Spec(c) => egui::Color32::from_rgb(c.r, c.g, c.b),
        Color::Indexed(n) => indexed(n as usize),
        Color::Named(n) => indexed(n as usize),
    }
}

pub fn key(key: egui::Key, m: egui::Modifiers, mode: TermMode) -> Option<Vec<u8>> {
    use egui::Key::*;
    let modifier = 1 + u8::from(m.shift) + 2 * u8::from(m.alt) + 4 * u8::from(m.ctrl);
    if mode.contains(TermMode::DISAMBIGUATE_ESC_CODES)
        || mode.contains(TermMode::REPORT_ALL_KEYS_AS_ESC)
    {
        let code = match key {
            Enter if modifier > 1 || mode.contains(TermMode::REPORT_ALL_KEYS_AS_ESC) => Some(13),
            Tab if modifier > 1 || mode.contains(TermMode::REPORT_ALL_KEYS_AS_ESC) => Some(9),
            Backspace if modifier > 1 || mode.contains(TermMode::REPORT_ALL_KEYS_AS_ESC) => {
                Some(127)
            }
            Escape => Some(27),
            _ if m.ctrl => {
                let name = key.name();
                if name.len() == 1 {
                    Some(name.as_bytes()[0].to_ascii_lowercase() as u32)
                } else {
                    None
                }
            }
            _ => None,
        };
        if let Some(code) = code {
            return Some(format!("\x1b[{code};{modifier}u").into_bytes());
        }
    }
    let arrow = match key {
        ArrowUp => Some('A'),
        ArrowDown => Some('B'),
        ArrowRight => Some('C'),
        ArrowLeft => Some('D'),
        Home => Some('H'),
        End => Some('F'),
        _ => None,
    };
    if let Some(c) = arrow {
        return Some(
            if modifier > 1 {
                format!("\x1b[1;{modifier}{c}")
            } else if mode.contains(TermMode::APP_CURSOR) {
                format!("\x1bO{c}")
            } else {
                format!("\x1b[{c}")
            }
            .into_bytes(),
        );
    }
    let text: String = match key {
        Enter => if m.shift {
            "\x1b[13;2u"
        } else if m.alt {
            "\x1b\r"
        } else {
            "\r"
        }
        .into(),
        Backspace => if m.ctrl { "\x08" } else { "\x7f" }.into(),
        Tab => if m.shift { "\x1b[Z" } else { "\t" }.into(),
        Escape => "\x1b".into(),
        Space if m.ctrl => return Some(vec![0]),
        OpenBracket if m.ctrl => return Some(vec![27]),
        CloseBracket if m.ctrl => return Some(vec![29]),
        Backslash if m.ctrl => return Some(vec![28]),
        Minus if m.ctrl => return Some(vec![31]),
        Insert => "\x1b[2~".into(),
        Delete => "\x1b[3~".into(),
        PageUp => "\x1b[5~".into(),
        PageDown => "\x1b[6~".into(),
        F1 => "\x1bOP".into(),
        F2 => "\x1bOQ".into(),
        F3 => "\x1bOR".into(),
        F4 => "\x1bOS".into(),
        F5 => "\x1b[15~".into(),
        F6 => "\x1b[17~".into(),
        F7 => "\x1b[18~".into(),
        F8 => "\x1b[19~".into(),
        F9 => "\x1b[20~".into(),
        F10 => "\x1b[21~".into(),
        F11 => "\x1b[23~".into(),
        F12 => "\x1b[24~".into(),
        _ if m.ctrl => {
            let s = key.name();
            if s.len() == 1 {
                let c = s.as_bytes()[0].to_ascii_uppercase();
                if (b'@'..=b'_').contains(&c) {
                    return Some(vec![c & 0x1f]);
                }
            }
            return None;
        }
        _ => return None,
    };
    if modifier > 1 && text.ends_with('~') {
        let prefix = text.trim_end_matches('~');
        return Some(format!("{prefix};{modifier}~").into_bytes());
    }
    Some(text.into_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vt_unicode_alternate_resize() {
        let (tx, _) = mpsc::channel();
        let mut t = Term::new(
            Config::default(),
            &Size { cols: 80, rows: 24 },
            Listener(tx),
        );
        let mut p = ansi::Processor::<ansi::StdSyncHandler>::new();
        p.advance(&mut t, "hello \x1b[31m世界\x1b[0m".as_bytes());
        p.advance(&mut t, b"\x1b[?1049hTUI");
        assert!(t.mode().contains(TermMode::ALT_SCREEN));
        t.resize(Size {
            cols: 120,
            rows: 40,
        });
        p.advance(&mut t, b"\x1b[?1049l");
        assert!(!t.mode().contains(TermMode::ALT_SCREEN));
        assert_eq!(t.columns(), 120);
    }
    #[test]
    fn integration_ignores_tui_and_limits_blocks() {
        let mut i = Integration::default();
        let mut p = vte::Parser::new();
        p.advance(
            &mut i,
            b"\x1b]777;begin;dGVzdA==\x07hello\n\x1b[?1049hsecret\x1b[?1049l\x1b]777;end;0\x07",
        );
        assert_eq!(i.blocks[0].command, "test");
        assert_eq!(i.blocks[0].output, "hello\n");
        assert_eq!(i.blocks[0].exit, Some(0));
        p.advance(&mut i, b"\x1b]777;cwd;Qzpc\x07");
        assert!(i.prompt);
        p.advance(&mut i, b"\x1b]777;begin;dGVzdA==\x07");
        assert!(!i.prompt);
    }
    #[test]
    fn application_cursor_and_control_keys() {
        assert_eq!(
            key(
                egui::Key::ArrowUp,
                egui::Modifiers::NONE,
                TermMode::APP_CURSOR
            )
            .unwrap(),
            b"\x1bOA"
        );
        assert_eq!(
            key(egui::Key::C, egui::Modifiers::CTRL, TermMode::empty()).unwrap(),
            [3]
        );
        assert_eq!(
            key(
                egui::Key::Enter,
                egui::Modifiers::SHIFT,
                TermMode::DISAMBIGUATE_ESC_CODES
            )
            .unwrap(),
            b"\x1b[13;2u"
        );
        assert_eq!(
            key(egui::Key::Space, egui::Modifiers::CTRL, TermMode::empty()).unwrap(),
            [0]
        );
    }
    #[test]
    #[cfg(windows)]
    fn real_interactive_tui_unicode_color_keyboard_and_resize() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut t = Terminal::spawn_script(
            "PowerShell 7",
            root,
            200,
            egui::Context::default(),
            &root.join("tests/fixtures/tui.ps1"),
        )
        .unwrap();
        fn wait(t: &mut Terminal, needle: &str) {
            let until = std::time::Instant::now() + std::time::Duration::from_secs(12);
            while std::time::Instant::now() < until {
                t.drain().unwrap();
                let s = t
                    .term
                    .lock()
                    .unwrap()
                    .grid()
                    .display_iter()
                    .map(|c| c.cell.c)
                    .collect::<String>();
                if s.contains(needle) {
                    return;
                }
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            panic!(
                "TUI did not produce {needle}: {:?}",
                t.term
                    .lock()
                    .unwrap()
                    .grid()
                    .display_iter()
                    .map(|c| c.cell.c)
                    .collect::<String>()
            );
        }
        wait(&mut t, "NOVA_TUI_READY");
        wait(&mut t, "中");
        assert!(t.term.lock().unwrap().mode().contains(TermMode::ALT_SCREEN));
        assert!(!t.welcome(), "a TUI must have the entire pane");
        {
            let term = t.term.lock().unwrap();
            assert!(term.grid().display_iter().any(|c| c.cell.c == '中'));
            assert!(term.grid().display_iter().any(|c| matches!(
                c.cell.fg,
                Color::Spec(Rgb {
                    r: 255,
                    g: 128,
                    b: 64
                })
            )));
        }
        t.resize(90, 28).unwrap();
        t.write(b"\x1b[A").unwrap();
        wait(&mut t, "NOVA_KEY_UpArrow");
        wait(&mut t, "SIZE=90x28");
        t.write(b"\r").unwrap();
        wait(&mut t, "NOVA_TUI_DONE");
        assert!(!t.term.lock().unwrap().mode().contains(TermMode::ALT_SCREEN));
    }
    #[test]
    #[cfg(windows)]
    fn real_conpty_shell_output_and_resize() {
        for shell in ["CMD", "Windows PowerShell", "PowerShell 7", "Git Bash"] {
            let mut t = Terminal::spawn(
                shell,
                Path::new(env!("CARGO_MANIFEST_DIR")),
                200,
                egui::Context::default(),
            )
            .unwrap_or_else(|e| panic!("{shell}: {e:#}"));
            t.resize(110, 35).unwrap();
            let ready = std::time::Instant::now() + std::time::Duration::from_secs(15);
            while std::time::Instant::now() < ready {
                t.drain().unwrap();
                let grid = t
                    .term
                    .lock()
                    .unwrap()
                    .grid()
                    .display_iter()
                    .map(|i| i.cell.c)
                    .collect::<String>();
                if grid.contains('>') || (shell == "Git Bash" && grid.contains('$')) {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            // PSReadLine installs its input handler after the first prompt has rendered.
            std::thread::sleep(std::time::Duration::from_millis(150));
            let command = if shell == "CMD" {
                "echo NOVA_PTY_VERIFIED\r"
            } else if shell == "Git Bash" {
                "printf 'NOVA_PTY_VERIFIED\\n'\r"
            } else {
                "Write-Output 'NOVA_PTY_VERIFIED'\r"
            };
            t.write(command.as_bytes()).unwrap();
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
            let mut found = false;
            while std::time::Instant::now() < deadline {
                t.drain().unwrap();
                let grid = t
                    .term
                    .lock()
                    .unwrap()
                    .grid()
                    .display_iter()
                    .map(|i| i.cell.c)
                    .collect::<String>();
                // A shell echo includes quotes; actual output begins at column zero.
                found = t
                    .term
                    .lock()
                    .unwrap()
                    .grid()
                    .display_iter()
                    .any(|i| i.point.column.0 == 0 && i.cell.c == 'N')
                    && grid.contains("NOVA_PTY_VERIFIED");
                if found {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            assert!(
                found,
                "{shell} produced no expected ConPTY output; {:?}; {:?}",
                t.error.lock().unwrap(),
                t.term
                    .lock()
                    .unwrap()
                    .grid()
                    .display_iter()
                    .map(|i| i.cell.c)
                    .collect::<String>()
            );
            if shell != "CMD" {
                let until = std::time::Instant::now() + std::time::Duration::from_secs(5);
                let mut captured = false;
                while std::time::Instant::now() < until {
                    t.drain().unwrap();
                    captured = t
                        .integration
                        .lock()
                        .unwrap()
                        .blocks
                        .iter()
                        .any(|b| b.command.contains("NOVA_PTY_VERIFIED") && b.exit == Some(0));
                    if captured {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(20));
                }
                assert!(
                    captured,
                    "{shell} did not produce a completed command block"
                );
            }
        }
    }
}
