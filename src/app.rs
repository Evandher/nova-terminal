use crate::terminal_view::show as terminal_ui;
use crate::{
    document::Document,
    platform,
    state::{self, Settings},
    terminal::{self, Terminal},
};
use anyhow::Result;
use egui::{Color32, FontId, RichText, Vec2};
use egui_software_backend::{BufferMutRef, ColorFieldOrder, EguiSoftwareRender};
use notify::{RecursiveMode, Watcher};
use std::{
    collections::{HashMap, HashSet},
    num::NonZeroU32,
    path::{Path, PathBuf},
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop, OwnedDisplayHandle},
    window::{Window, WindowId},
};

// winit 0.30 Windows can enter Wait after an exit requested from about_to_wait.
// Poll applies only while exiting; it never creates an idle render loop.
fn exit_loop(event_loop: &ActiveEventLoop) {
    event_loop.set_control_flow(ControlFlow::Poll);
    event_loop.exit();
}
enum Wake {
    Paint(Duration),
}
struct Graphics {
    window: Rc<Window>,
    surface: softbuffer::Surface<OwnedDisplayHandle, Rc<Window>>,
    input: egui_winit::State,
    renderer: EguiSoftwareRender,
}
#[derive(Clone)]
struct Entry {
    path: PathBuf,
    directory: bool,
}
enum Action {
    NewFile(PathBuf),
    NewDir(PathBuf),
    Rename(PathBuf),
    Delete(PathBuf),
    Run(PathBuf),
    SwitchRoot,
}
#[derive(serde::Serialize, serde::Deserialize)]
struct History {
    records: Vec<terminal::Block>,
}
fn load_history(root: &Path) -> Vec<terminal::Block> {
    std::fs::read_to_string(state::project_dir(root).join("history.toml"))
        .ok()
        .and_then(|s| toml::from_str::<History>(&s).ok())
        .map(|h| h.records)
        .unwrap_or_default()
}
struct Dialog {
    action: Action,
    value: String,
}
#[derive(Default)]
struct Git {
    branch: String,
    status: String,
    diff: String,
    error: String,
}
struct Workspace {
    settings: Settings,
    terminals: Vec<Terminal>,
    active: usize,
    split: bool,
    split_ratio: f32,
    split_anchor: usize,
    documents: Vec<Document>,
    document: usize,
    dirs: HashMap<PathBuf, Vec<Entry>>,
    expanded: HashSet<PathBuf>,
    flat: Vec<(Entry, usize)>,
    watched: HashSet<PathBuf>,
    watcher: notify::RecommendedWatcher,
    changed: Arc<AtomicBool>,
    watcher_error: Arc<std::sync::Mutex<Option<String>>>,
    status: String,
    dialog: Option<Dialog>,
    palette: bool,
    search: String,
    library: bool,
    history: bool,
    history_records: Vec<terminal::Block>,
    blocks: bool,
    preferences: bool,
    git_open: bool,
    git: Git,
    git_tx: mpsc::SyncSender<PathBuf>,
    git_rx: mpsc::Receiver<Git>,
    metrics: mpsc::Receiver<String>,
    metrics_text: String,
    syntax: Option<(syntect::parsing::SyntaxSet, syntect::highlighting::ThemeSet)>,
    close_requested: bool,
    close_dialog: bool,
    prompt_name: String,
    prompt_text: String,
}
impl Workspace {
    fn new(ctx: &egui::Context) -> Result<Self> {
        let mut settings = Settings::load();
        if let Some(root) = std::env::args().skip(1).find(|s| !s.starts_with("--")) {
            settings = Settings::for_root(PathBuf::from(root).canonicalize()?, settings);
        }
        if !settings.root.is_dir() {
            settings.root = std::env::current_dir()?;
        }
        let changed = Arc::new(AtomicBool::new(false));
        let dirty = changed.clone();
        let repaint = ctx.clone();
        let watcher_error = Arc::new(std::sync::Mutex::new(None));
        let we = watcher_error.clone();
        let watcher =
            notify::recommended_watcher(move |event: notify::Result<notify::Event>| match event {
                Ok(e)
                    if !e.paths.iter().all(|p| {
                        p.components()
                            .any(|c| matches!(c.as_os_str().to_str(), Some("target" | ".tools")))
                    }) =>
                {
                    dirty.store(true, Ordering::Release);
                    repaint.request_repaint();
                }
                Err(e) => {
                    *we.lock().unwrap() = Some(e.to_string());
                    repaint.request_repaint();
                }
                _ => {}
            })?;
        let (git_tx, requests) = mpsc::sync_channel::<PathBuf>(1);
        let (result, git_rx) = mpsc::channel();
        let repaint = ctx.clone();
        std::thread::spawn(move || {
            while let Ok(root) = requests.recv() {
                let git = match platform::git(&root, &["status", "--short", "--branch"]) {
                    Ok(s) => Git {
                        branch: s
                            .lines()
                            .next()
                            .unwrap_or("")
                            .trim_start_matches("## ")
                            .into(),
                        status: s.lines().skip(1).collect::<Vec<_>>().join("\n"),
                        diff: platform::git(
                            &root,
                            &["diff", "--no-ext-diff", "--no-color", "HEAD", "--"],
                        )
                        .unwrap_or_default(),
                        error: String::new(),
                    },
                    Err(e) => Git {
                        error: e.to_string(),
                        ..Git::default()
                    },
                };
                if result.send(git).is_err() {
                    break;
                }
                repaint.request_repaint();
            }
        });
        let (mtx, metrics) = mpsc::channel();
        let repaint = ctx.clone();
        let metric_interval = if settings.vm_mode {
            Duration::from_secs(10)
        } else {
            Duration::from_secs(5)
        };
        std::thread::spawn(move || {
            let pid = sysinfo::Pid::from_u32(std::process::id());
            let mut system = sysinfo::System::new();
            loop {
                system.refresh_processes_specifics(
                    sysinfo::ProcessesToUpdate::Some(&[pid]),
                    true,
                    sysinfo::ProcessRefreshKind::nothing()
                        .with_cpu()
                        .with_memory(),
                );
                if let Some(p) = system.process(pid) {
                    if mtx
                        .send(format!(
                            "CPU {:.1}%  ·  RAM {:.1} MiB",
                            p.cpu_usage(),
                            p.memory() as f64 / 1048576.0
                        ))
                        .is_err()
                    {
                        break;
                    }
                    repaint.request_repaint();
                }
                std::thread::sleep(metric_interval);
            }
        });
        let initial_status = settings.startup_warning.take().unwrap_or_default();
        let documents = settings
            .open_files
            .iter()
            .filter_map(|p| Document::open(p).ok())
            .collect();
        let history_records = load_history(&settings.root);
        let mut app = Self {
            active: settings.active_terminal,
            split: settings.split,
            split_ratio: settings.split_ratio,
            split_anchor: settings.active_terminal,
            document: settings.active_document,
            settings,
            terminals: vec![],
            documents,
            dirs: HashMap::new(),
            expanded: HashSet::new(),
            flat: vec![],
            watched: HashSet::new(),
            watcher,
            changed,
            watcher_error,
            status: initial_status,
            dialog: None,
            palette: false,
            search: String::new(),
            library: false,
            history: false,
            history_records,
            blocks: false,
            preferences: false,
            git_open: false,
            git: Git::default(),
            git_tx,
            git_rx,
            metrics,
            metrics_text: String::new(),
            syntax: None,
            close_requested: false,
            close_dialog: false,
            prompt_name: String::new(),
            prompt_text: String::new(),
        };
        let root = app.settings.root.clone();
        app.watch(&root);
        let _ = app.git_tx.try_send(root);
        for (i, s) in app.settings.shells.clone().into_iter().take(12).enumerate() {
            let cwd = app
                .settings
                .terminal_dirs
                .get(i)
                .filter(|p| p.is_dir())
                .unwrap_or(&app.settings.root);
            match Terminal::spawn(&s, cwd, app.settings.scrollback, ctx.clone()) {
                Ok(t) => app.terminals.push(t),
                Err(e) => app.status = format!("{s}: {e:#}"),
            }
        }
        if app.terminals.is_empty() {
            app.new_terminal("Windows PowerShell", ctx);
        }
        app.active = app.active.min(app.terminals.len().saturating_sub(1));
        app.document = app.document.min(app.documents.len().saturating_sub(1));
        for p in app
            .documents
            .iter()
            .filter_map(|d| d.path.parent().map(Path::to_path_buf))
            .collect::<Vec<_>>()
        {
            app.watch(&p);
        }
        Ok(app)
    }
    fn watch(&mut self, path: &Path) {
        if self.watched.insert(path.to_owned())
            && let Err(e) = self.watcher.watch(path, RecursiveMode::NonRecursive)
        {
            self.status = format!("Watch: {e}");
        }
    }
    fn new_terminal(&mut self, shell: &str, ctx: &egui::Context) {
        match Terminal::spawn(
            shell,
            &self.settings.root,
            self.settings.scrollback,
            ctx.clone(),
        ) {
            Ok(t) => {
                self.active = self.terminals.len();
                self.terminals.push(t);
            }
            Err(e) => self.status = format!("Cannot start {shell}: {e:#}"),
        }
    }
    fn open(&mut self, path: &Path) {
        if let Some(i) = self.documents.iter().position(|d| d.path == path) {
            self.document = i;
            self.settings.editor = true;
            return;
        }
        match Document::open(path) {
            Ok(d) => {
                if let Some(p) = path.parent() {
                    self.watch(p);
                }
                self.documents.push(d);
                self.document = self.documents.len() - 1;
                self.settings.editor = true;
            }
            Err(e) => self.status = format!("Open: {e:#}"),
        }
    }
    fn persist(&mut self) -> Result<()> {
        self.settings.shells = self.terminals.iter().map(|t| t.name.clone()).collect();
        self.settings.terminal_dirs = self
            .terminals
            .iter()
            .map(|t| {
                t.integration
                    .lock()
                    .unwrap()
                    .cwd
                    .clone()
                    .unwrap_or(self.settings.root.clone())
            })
            .collect();
        self.settings.active_terminal = self.active;
        self.settings.active_document = self.document;
        self.settings.split = self.split;
        self.settings.split_ratio = self.split_ratio;
        self.settings.open_files = self.documents.iter().map(|d| d.path.clone()).collect();
        // Recovery files protect unsaved buffers when explicitly closing with recovery.
        self.settings.save()?;
        let mut records = self.history_records.clone();
        for t in &self.terminals {
            records.extend(t.integration.lock().unwrap().blocks.iter().cloned());
        }
        if records.len() > 1000 {
            records.drain(..records.len() - 1000);
        }
        // Persist commands/status only, keeping large command output in memory for this session.
        for r in &mut records {
            r.output.clear();
        }
        state::atomic_write(
            &state::project_dir(&self.settings.root).join("history.toml"),
            toml::to_string(&History { records })?.as_bytes(),
        )
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        if let Some(e) = self.watcher_error.lock().unwrap().take() {
            self.status = format!("Filesystem watcher: {e}");
        }
        if self.changed.swap(false, Ordering::AcqRel) {
            self.dirs.clear();
            for d in &mut self.documents {
                if let Err(e) = d.refresh() {
                    self.status = format!("External change: {e}");
                }
            }
            let _ = self.git_tx.try_send(self.settings.root.clone());
        }
        while let Ok(g) = self.git_rx.try_recv() {
            self.git = g;
        }
        while let Ok(m) = self.metrics.try_recv() {
            self.metrics_text = m;
        }
        for t in &mut self.terminals {
            if let Err(e) = t.drain() {
                self.status = format!("Terminal: {e}");
            }
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::K)) {
            self.palette = !self.palette;
            self.search.clear();
        }
        let editor_focused = self.documents.get(self.document).is_some_and(|d| {
            ctx.memory(|m| m.focused()) == Some(egui::Id::new(("document", &d.path)))
        });
        if editor_focused
            && ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::S))
            && let Some(d) = self.documents.get_mut(self.document)
            && let Err(e) = d.save()
        {
            self.status = e.to_string();
        }
        if ctx.input_mut(|i| {
            i.consume_key(egui::Modifiers::CTRL | egui::Modifiers::SHIFT, egui::Key::T)
        }) {
            self.new_terminal("PowerShell 7", &ctx);
        }
        egui::Panel::top("toolbar").show_inside(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("NOVA")
                        .strong()
                        .color(Color32::from_rgb(117, 190, 181)),
                );
                ui.label("TERMINAL");
                ui.separator();
                ui.menu_button("+ Terminal", |ui| {
                    for s in platform::SHELLS {
                        if ui.button(*s).clicked() {
                            self.new_terminal(s, &ctx);
                            ui.close();
                        }
                    }
                });
                if ui.toggle_value(&mut self.split, "Split").clicked() && self.split {
                    self.split_anchor = self.active;
                    if self.terminals.len() < 2 {
                        let shell = self
                            .terminals
                            .get(self.active)
                            .map(|t| t.name.clone())
                            .unwrap_or_else(|| "PowerShell 7".into());
                        self.new_terminal(&shell, &ctx);
                    }
                }
                ui.toggle_value(&mut self.settings.explorer, "Files");
                ui.toggle_value(&mut self.settings.editor, "Editor");
                if ui.button("Git").clicked() {
                    self.git_open = !self.git_open;
                    let _ = self.git_tx.try_send(self.settings.root.clone());
                }
                if ui.button("Ctrl+K").clicked() {
                    self.palette = true;
                    self.search.clear();
                }
                if ui.button("Workspace").clicked() {
                    self.dialog = Some(Dialog {
                        action: Action::SwitchRoot,
                        value: self.settings.root.display().to_string(),
                    });
                }
            });
        });
        egui::Panel::bottom("status").show_inside(ui, |ui| {
            ui.horizontal(|ui| {
                ui.small(self.settings.root.display().to_string());
                ui.separator();
                ui.small(&self.git.branch);
                ui.separator();
                ui.small(
                    self.terminals
                        .get(self.active)
                        .map(|t| t.name.as_str())
                        .unwrap_or("No shell"),
                );
                ui.separator();
                ui.small(&self.metrics_text);
            });
            if !self.status.is_empty() {
                ui.horizontal(|ui| {
                    ui.colored_label(Color32::from_rgb(233, 186, 118), &self.status);
                    if ui.small_button("Dismiss").clicked() {
                        self.status.clear();
                    }
                });
            }
        });
        if self.settings.explorer {
            egui::Panel::left("files")
                .default_size(230.0)
                .min_size(140.0)
                .resizable(true)
                .show_inside(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.strong("PROJECT");
                        if ui.small_button("+ File").clicked() {
                            self.dialog = Some(Dialog {
                                action: Action::NewFile(self.settings.root.clone()),
                                value: String::new(),
                            });
                        }
                        if ui.small_button("+ Dir").clicked() {
                            self.dialog = Some(Dialog {
                                action: Action::NewDir(self.settings.root.clone()),
                                value: String::new(),
                            });
                        }
                    });
                    let root = self.settings.root.clone();
                    self.tree(ui, &root, 0);
                });
        }
        if self.settings.editor && !self.documents.is_empty() {
            egui::Panel::right("editor")
                .default_size(480.0)
                .min_size(240.0)
                .resizable(true)
                .show_inside(ui, |ui| self.editor(ui));
        }
        egui::CentralPanel::default().show_inside(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                let mut close = None;
                let mut selected = None;
                for (i, t) in self.terminals.iter().enumerate() {
                    if ui
                        .selectable_label(self.active == i, format!("{}  {}", i + 1, t.name))
                        .clicked()
                    {
                        self.active = i;
                        selected = Some(i);
                        if self.split {
                            self.split_anchor = i;
                        }
                    }
                    if ui
                        .small_button("×")
                        .on_hover_text("Close shell process")
                        .clicked()
                    {
                        close = Some(i);
                    }
                }
                if let Some(i) = selected {
                    self.terminals[i].request_focus = true;
                }
                if let Some(i) = close {
                    let old = self.terminals.remove(i);
                    self.history_records.extend(
                        old.integration
                            .lock()
                            .unwrap()
                            .blocks
                            .iter()
                            .cloned()
                            .map(|mut b| {
                                b.output.clear();
                                b
                            }),
                    );
                    if self.history_records.len() > 1000 {
                        self.history_records
                            .drain(..self.history_records.len() - 1000);
                    }
                    self.active = self.active.min(self.terminals.len().saturating_sub(1));
                }
                if ui.button("Blocks").clicked() {
                    self.blocks = !self.blocks;
                }
                if ui.button("History").clicked() {
                    self.history = true;
                }
                if ui.button("Prompts").clicked() {
                    self.library = true;
                }
            });
            ui.separator();
            if self.terminals.is_empty() {
                ui.label("Open a terminal from + Terminal. Shell errors appear in the status bar.");
                return;
            }
            let mut i = if self.split {
                self.split_anchor
            } else {
                self.active
            }
            .min(self.terminals.len() - 1);
            let available = ui.available_size();
            if self.split && self.terminals.len() > 1 {
                ui.horizontal(|ui| {
                    let w = (available.x - 8.0) * self.split_ratio;
                    ui.allocate_ui(Vec2::new(w, available.y), |ui| {
                        if terminal_ui(
                            ui,
                            &mut self.terminals[i],
                            self.settings.font_size,
                            !self.palette && !self.library && !self.history,
                        ) {
                            self.active = i;
                        }
                    });
                    let (r, response) =
                        ui.allocate_exact_size(Vec2::new(5.0, available.y), egui::Sense::drag());
                    ui.painter().rect_filled(r, 0.0, Color32::from_gray(52));
                    if response.dragged() {
                        self.split_ratio = (self.split_ratio
                            + response.drag_delta().x / available.x)
                            .clamp(0.2, 0.8);
                    }
                    i = (i + 1) % self.terminals.len();
                    ui.allocate_ui(
                        Vec2::new((available.x - w - 8.0).max(50.0), available.y),
                        |ui| {
                            if terminal_ui(
                                ui,
                                &mut self.terminals[i],
                                self.settings.font_size,
                                !self.palette && !self.library && !self.history,
                            ) {
                                self.active = i;
                            }
                        },
                    );
                });
            } else {
                terminal_ui(
                    ui,
                    &mut self.terminals[i],
                    self.settings.font_size,
                    !self.palette && !self.library && !self.history,
                );
            }
        });
        self.windows(&ctx);
    }
    fn flatten(&mut self, path: &Path, depth: usize) {
        if depth > 32 {
            return;
        }
        if !self.dirs.contains_key(path) {
            let result = (|| -> Result<Vec<Entry>> {
                let mut entries = vec![];
                for e in std::fs::read_dir(path)? {
                    let e = e?;
                    let ty = e.file_type()?;
                    entries.push(Entry {
                        path: e.path(),
                        directory: ty.is_dir() && !ty.is_symlink(),
                    });
                }
                entries.sort_by(|a, b| {
                    b.directory
                        .cmp(&a.directory)
                        .then_with(|| a.path.cmp(&b.path))
                });
                Ok(entries)
            })();
            match result {
                Ok(entries) => {
                    self.dirs.insert(path.to_owned(), entries);
                    self.watch(path);
                }
                Err(e) => {
                    self.status = e.to_string();
                    return;
                }
            }
        }
        let entries = self.dirs.get(path).cloned().unwrap_or_default();
        for e in entries {
            self.flat.push((e.clone(), depth));
            if e.directory && self.expanded.contains(&e.path) {
                self.flatten(&e.path, depth + 1);
            }
        }
    }
    fn tree(&mut self, ui: &mut egui::Ui, path: &Path, depth: usize) {
        if self.flat.is_empty() || self.dirs.is_empty() {
            self.flat.clear();
            self.flatten(path, depth);
        }
        let row_height = ui.text_style_height(&egui::TextStyle::Body) + 4.0;
        egui::ScrollArea::both().show_rows(ui, row_height, self.flat.len(), |ui, range| {
            for i in range {
                let (e, depth) = self.flat[i].clone();
                let name = e
                    .path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                let response = ui
                    .horizontal(|ui| {
                        ui.add_space(depth as f32 * 12.0);
                        ui.selectable_label(
                            self.documents
                                .get(self.document)
                                .is_some_and(|d| d.path == e.path),
                            format!(
                                "{} {name}",
                                if e.directory {
                                    if self.expanded.contains(&e.path) {
                                        "▾"
                                    } else {
                                        "▸"
                                    }
                                } else {
                                    " "
                                }
                            ),
                        )
                    })
                    .inner;
                if response.clicked() {
                    if e.directory {
                        if !self.expanded.remove(&e.path) {
                            self.expanded.insert(e.path.clone());
                        }
                        self.dirs.clear();
                    } else {
                        self.open(&e.path);
                    }
                }
                response.context_menu(|ui| {
                    if e.directory {
                        if ui.button("New file").clicked() {
                            self.dialog = Some(Dialog {
                                action: Action::NewFile(e.path.clone()),
                                value: String::new(),
                            });
                            ui.close();
                        }
                        if ui.button("New directory").clicked() {
                            self.dialog = Some(Dialog {
                                action: Action::NewDir(e.path.clone()),
                                value: String::new(),
                            });
                            ui.close();
                        }
                    }
                    if ui.button("Rename…").clicked() {
                        self.dialog = Some(Dialog {
                            action: Action::Rename(e.path.clone()),
                            value: name.clone(),
                        });
                        ui.close();
                    }
                    if ui.button("Delete…").clicked() {
                        self.dialog = Some(Dialog {
                            action: Action::Delete(e.path.clone()),
                            value: String::new(),
                        });
                        ui.close();
                    }
                    if !e.directory && ui.button("Run script…").clicked() {
                        self.dialog = Some(Dialog {
                            action: Action::Run(e.path.clone()),
                            value: String::new(),
                        });
                        ui.close();
                    }
                });
            }
        });
    }
    fn editor(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            for (i, d) in self.documents.iter().enumerate() {
                if ui
                    .selectable_label(
                        i == self.document,
                        format!(
                            "{}{}",
                            d.path.file_name().unwrap_or_default().to_string_lossy(),
                            if d.dirty() { " •" } else { "" }
                        ),
                    )
                    .clicked()
                {
                    self.document = i;
                }
            }
        });
        let Some(d) = self.documents.get_mut(self.document) else {
            return;
        };
        let mut close = false;
        ui.horizontal(|ui| {
            if ui.button("Save  Ctrl+S").clicked()
                && let Err(e) = d.save()
            {
                self.status = e.to_string();
            }
            if ui.button("Run…").clicked() {
                self.dialog = Some(Dialog {
                    action: Action::Run(d.path.clone()),
                    value: String::new(),
                });
            }
            if ui.button("Close").clicked() {
                if d.dirty() {
                    self.status = "Save the document or a recovery copy before closing.".into();
                } else {
                    close = true;
                }
            }
        });
        if d.conflict {
            ui.colored_label(
                Color32::LIGHT_RED,
                "External change conflicts with this buffer.",
            );
            ui.horizontal(|ui| {
                if ui.button("Save recovery + close").clicked() {
                    match d.recovery() {
                        Ok(p) => {
                            self.status = format!("Recovery saved: {}", p.display());
                            close = true;
                        }
                        Err(e) => self.status = e.to_string(),
                    }
                }
                if ui.button("Reload disk (discard buffer)").clicked() {
                    self.dialog = Some(Dialog {
                        action: Action::Rename(PathBuf::new()),
                        value: "__reload__".into(),
                    });
                }
            });
        }
        let md = matches!(
            d.path.extension().and_then(|e| e.to_str()),
            Some("md" | "markdown")
        );
        if md {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut d.preview, 0, "Edit");
                ui.selectable_value(&mut d.preview, 1, "Preview");
                ui.selectable_value(&mut d.preview, 2, "Split");
            });
        }
        ui.separator();
        let font = self.settings.font_size;
        if md && d.preview == 1 {
            egui::ScrollArea::vertical()
                .id_salt("preview")
                .show(ui, |ui| d.markdown.show(ui, &d.text, font));
        } else if md && d.preview == 2 {
            ui.columns(2, |cols| {
                egui::ScrollArea::both()
                    .id_salt("edit")
                    .show(&mut cols[0], |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut d.text)
                                .id(egui::Id::new(("document", &d.path)))
                                .font(FontId::monospace(font))
                                .code_editor()
                                .desired_width(f32::INFINITY),
                        );
                    });
                egui::ScrollArea::vertical()
                    .id_salt("preview")
                    .show(&mut cols[1], |ui| d.markdown.show(ui, &d.text, font));
            });
        } else {
            let (ss, themes) = self.syntax.get_or_insert_with(|| {
                (
                    syntect::parsing::SyntaxSet::load_defaults_newlines(),
                    syntect::highlighting::ThemeSet::load_defaults(),
                )
            });
            let syntax = ss
                .find_syntax_for_file(&d.path)
                .ok()
                .flatten()
                .unwrap_or_else(|| ss.find_syntax_plain_text());
            let theme = &themes.themes["base16-ocean.dark"];
            let cache = &mut d.highlight;
            let mut layouter = |ui: &egui::Ui, text: &dyn egui::TextBuffer, wrap: f32| {
                use std::hash::{Hash, Hasher};
                let mut hash = std::collections::hash_map::DefaultHasher::new();
                text.as_str().hash(&mut hash);
                font.to_bits().hash(&mut hash);
                wrap.to_bits().hash(&mut hash);
                let key = hash.finish();
                if let Some((old, galley)) = cache
                    && *old == key
                {
                    return galley.clone();
                }
                let mut job = egui::text::LayoutJob::default();
                let mut h = syntect::easy::HighlightLines::new(syntax, theme);
                for line in syntect::util::LinesWithEndings::from(text.as_str()) {
                    if let Ok(ranges) = h.highlight_line(line, ss) {
                        for (style, part) in ranges {
                            job.append(
                                part,
                                0.0,
                                egui::TextFormat {
                                    font_id: FontId::monospace(font),
                                    color: Color32::from_rgb(
                                        style.foreground.r,
                                        style.foreground.g,
                                        style.foreground.b,
                                    ),
                                    ..Default::default()
                                },
                            );
                        }
                    }
                }
                job.wrap.max_width = wrap;
                let galley = ui.fonts_mut(|f| f.layout_job(job));
                *cache = Some((key, galley.clone()));
                galley
            };
            egui::ScrollArea::both()
                .id_salt("document-edit")
                .show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut d.text)
                            .id(egui::Id::new(("document", &d.path)))
                            .font(FontId::monospace(font))
                            .code_editor()
                            .desired_width(f32::INFINITY)
                            .desired_rows(30)
                            .layouter(&mut layouter),
                    );
                });
        }
        if close {
            self.documents.remove(self.document);
            self.document = self.document.min(self.documents.len().saturating_sub(1));
        }
    }
    fn execute_dialog(&mut self, dialog: Dialog, ctx: &egui::Context) -> Result<()> {
        match dialog.action {
            Action::NewFile(parent) => {
                let p = platform::safe_child(&self.settings.root, &parent, &dialog.value)?;
                std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&p)?;
                self.open(&p);
            }
            Action::NewDir(parent) => {
                std::fs::create_dir(platform::safe_child(
                    &self.settings.root,
                    &parent,
                    &dialog.value,
                )?)?;
            }
            Action::Rename(p) if p.as_os_str().is_empty() => {
                if let Some(d) = self.documents.get_mut(self.document) {
                    d.reload()?;
                }
            }
            Action::Rename(p) => {
                let dest =
                    platform::safe_child(&self.settings.root, p.parent().unwrap(), &dialog.value)?;
                anyhow::ensure!(!dest.exists(), "Destination already exists");
                std::fs::rename(&p, &dest)?;
                for d in &mut self.documents {
                    if let Ok(tail) = d.path.strip_prefix(&p) {
                        d.path = dest.join(tail);
                    }
                }
            }
            Action::Delete(p) => {
                anyhow::ensure!(
                    p.canonicalize()?
                        .starts_with(self.settings.root.canonicalize()?),
                    "Path outside workspace"
                );
                anyhow::ensure!(
                    !self.documents.iter().any(|d| d.path.starts_with(&p)),
                    "Close files under this path before deleting"
                );
                if p.is_dir() {
                    std::fs::remove_dir(&p)?;
                } else {
                    std::fs::remove_file(&p)?;
                }
            }
            Action::Run(p) => {
                anyhow::ensure!(
                    !self.documents.iter().any(|d| d.path == p && d.dirty()),
                    "Save the script before running"
                );
                let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("");
                let shell = if ext == "sh" {
                    "Git Bash"
                } else {
                    "PowerShell 7"
                };
                anyhow::ensure!(
                    matches!(ext, "ps1" | "cmd" | "bat" | "sh"),
                    "Supported scripts: .ps1, .cmd, .bat, .sh"
                );
                let terminal = Terminal::spawn_script(
                    shell,
                    &self.settings.root,
                    self.settings.scrollback,
                    ctx.clone(),
                    &p,
                )?;
                self.active = self.terminals.len();
                self.terminals.push(terminal);
            }
            Action::SwitchRoot => {
                anyhow::ensure!(
                    !self.documents.iter().any(Document::dirty),
                    "Save open files before changing workspace"
                );
                let root = PathBuf::from(dialog.value).canonicalize()?;
                anyhow::ensure!(root.is_dir(), "Choose a directory");
                self.persist()?;
                for p in self.watched.drain() {
                    let _ = self.watcher.unwatch(&p);
                }
                self.settings = Settings::for_root(root, self.settings.clone());
                self.split = self.settings.split;
                self.split_ratio = self.settings.split_ratio;
                self.split_anchor = self.settings.active_terminal;
                self.terminals.clear();
                self.documents = self
                    .settings
                    .open_files
                    .iter()
                    .filter_map(|p| Document::open(p).ok())
                    .collect();
                self.document = self
                    .settings
                    .active_document
                    .min(self.documents.len().saturating_sub(1));
                self.dirs.clear();
                self.watch(&self.settings.root.clone());
                for (i, name) in self.settings.shells.clone().iter().enumerate() {
                    let cwd = self
                        .settings
                        .terminal_dirs
                        .get(i)
                        .filter(|p| p.is_dir())
                        .unwrap_or(&self.settings.root);
                    match Terminal::spawn(name, cwd, self.settings.scrollback, ctx.clone()) {
                        Ok(t) => self.terminals.push(t),
                        Err(e) => self.status = e.to_string(),
                    }
                }
                self.active = self
                    .settings
                    .active_terminal
                    .min(self.terminals.len().saturating_sub(1));
                self.history_records = load_history(&self.settings.root);
                for p in self
                    .documents
                    .iter()
                    .filter_map(|d| d.path.parent().map(Path::to_path_buf))
                    .collect::<Vec<_>>()
                {
                    self.watch(&p);
                }
                let _ = self.git_tx.try_send(self.settings.root.clone());
            }
        }
        self.dirs.clear();
        Ok(())
    }
    fn windows(&mut self, ctx: &egui::Context) {
        if self.palette {
            let mut open = true;
            egui::Window::new("Command palette  ·  Ctrl+K")
                .open(&mut open)
                .collapsible(false)
                .show(ctx, |ui| {
                    ui.text_edit_singleline(&mut self.search).request_focus();
                    let q = self.search.to_lowercase();
                    for label in [
                        "New PowerShell terminal",
                        "New CMD terminal",
                        "Toggle split",
                        "Toggle explorer",
                        "Toggle editor",
                        "Command history",
                        "Prompt library",
                        "Preferences",
                    ] {
                        if label.to_lowercase().contains(&q) && ui.button(label).clicked() {
                            match label {
                                "New PowerShell terminal" => self.new_terminal("PowerShell 7", ctx),
                                "New CMD terminal" => self.new_terminal("CMD", ctx),
                                "Toggle split" => self.split = !self.split,
                                "Toggle explorer" => {
                                    self.settings.explorer = !self.settings.explorer
                                }
                                "Toggle editor" => self.settings.editor = !self.settings.editor,
                                "Command history" => {
                                    self.history = true;
                                    self.search.clear();
                                }
                                "Prompt library" => self.library = true,
                                _ => self.preferences = true,
                            }
                            self.palette = false;
                        }
                    }
                });
            if !open {
                self.palette = false;
            }
        }
        if self.preferences {
            egui::Window::new("Preferences")
                .open(&mut self.preferences)
                .show(ctx, |ui| {
                    ui.add(
                        egui::Slider::new(&mut self.settings.font_size, 10.0..=28.0)
                            .text("Font size"),
                    );
                    ui.checkbox(
                        &mut self.settings.vm_mode,
                        "VM mode (software, capped redraws)",
                    );
                    ui.add(egui::Slider::new(&mut self.settings.fps, 5..=60).text("Maximum FPS"));
                    ui.add(
                        egui::Slider::new(&mut self.settings.scrollback, 100..=20_000)
                            .text("Scrollback (new terminals)"),
                    );
                    ui.label("Monospaced font .ttf path (restart to apply)");
                    ui.text_edit_singleline(&mut self.settings.font_path);
                    ui.label("Settings persist when closing the application.");
                });
        }
        if self.library {
            egui::Window::new("Prompt and command library")
                .open(&mut self.library)
                .default_width(500.0)
                .show(ctx, |ui| {
                    let mut remove = None;
                    for (i, p) in self.settings.prompts.iter().enumerate() {
                        ui.horizontal(|ui| {
                            ui.strong(&p.name);
                            if ui.button("Copy").clicked() {
                                ctx.copy_text(p.text.clone());
                            }
                            if ui.button("Insert").clicked()
                                && let Some(t) = self.terminals.get_mut(self.active)
                                && let Err(e) = t.insert(&p.text)
                            {
                                self.status = e.to_string();
                            }
                            if ui.small_button("Delete").clicked() {
                                remove = Some(i);
                            }
                        });
                        ui.label(&p.text);
                        ui.separator();
                    }
                    if let Some(i) = remove {
                        self.settings.prompts.remove(i);
                    }
                    ui.label("Name");
                    ui.text_edit_singleline(&mut self.prompt_name);
                    ui.label("Text");
                    ui.text_edit_multiline(&mut self.prompt_text);
                    if ui.button("Add to library").clicked() && !self.prompt_name.trim().is_empty()
                    {
                        self.settings.prompts.push(state::Prompt {
                            name: std::mem::take(&mut self.prompt_name),
                            text: std::mem::take(&mut self.prompt_text),
                        });
                    }
                });
        }
        if self.history || self.blocks {
            let mut open = true;
            egui::Window::new(if self.blocks{"Command blocks"}else{"Command history"}).open(&mut open).default_size(Vec2::new(650.0,450.0)).show(ctx,|ui|{
                ui.text_edit_singleline(&mut self.search);let q=self.search.to_lowercase();
                let blocks:Vec<_>=self.history_records.iter().cloned().chain(self.terminals.iter().flat_map(|t|t.integration.lock().unwrap().blocks.iter().cloned().collect::<Vec<_>>())).collect();
                let filtered:Vec<_>=blocks.iter().rev().filter(|b|b.command.to_lowercase().contains(&q)).collect();
                if self.blocks{egui::ScrollArea::vertical().show(ui,|ui|{for b in &filtered{ui.monospace(&b.command);ui.label(format!("exit {:?}",b.exit));ui.monospace(&b.output);ui.separator();}});}else{
                    egui::ScrollArea::both().show_rows(ui,28.0,filtered.len(),|ui,range|{for i in range{let b=filtered[i];ui.horizontal(|ui|{if ui.button("Copy").clicked(){ctx.copy_text(b.command.clone());}ui.monospace(&b.command);});}});
                }
                ui.small("PowerShell + PSReadLine / Git Bash integration. Alternate-screen TUI output is excluded.");
            });
            if !open {
                self.history = false;
                self.blocks = false;
            }
        }
        if self.git_open {
            egui::Window::new("Git changes")
                .open(&mut self.git_open)
                .default_size(Vec2::new(800.0, 550.0))
                .show(ctx, |ui| {
                    ui.strong(&self.git.branch);
                    if ui.button("Refresh").clicked() {
                        let _ = self.git_tx.try_send(self.settings.root.clone());
                    }
                    if !self.git.error.is_empty() {
                        ui.label(&self.git.error);
                    }
                    egui::ScrollArea::both().show(ui, |ui| {
                        ui.monospace(&self.git.status);
                        ui.separator();
                        for line in self.git.diff.lines() {
                            ui.colored_label(
                                if line.starts_with('+') {
                                    Color32::LIGHT_GREEN
                                } else if line.starts_with('-') {
                                    Color32::LIGHT_RED
                                } else {
                                    Color32::LIGHT_GRAY
                                },
                                RichText::new(line).monospace(),
                            );
                        }
                    });
                });
        }
        if let Some(dialog) = &mut self.dialog {
            let mut confirm = false;
            let mut cancel = false;
            let title = match dialog.action {
                Action::Delete(_) => "Confirm deletion (empty directories only)",
                Action::Run(_) => "Confirm script execution",
                Action::SwitchRoot => "Open project workspace",
                Action::NewFile(_) => "Create file",
                Action::NewDir(_) => "Create directory",
                Action::Rename(_) => "Confirm rename / reload",
            };
            egui::Window::new(title).collapsible(false).show(ctx, |ui| {
                match &dialog.action {
                    Action::Run(p) => {
                        ui.label(format!("Run {} with your user permissions?", p.display()));
                    }
                    Action::Delete(p) => {
                        ui.label(format!("Permanently delete {}?", p.display()));
                    }
                    Action::Rename(p) if p.as_os_str().is_empty() => {
                        ui.label("Discard unsaved text and reload from disk?");
                    }
                    _ => {
                        ui.text_edit_singleline(&mut dialog.value);
                    }
                }
                ui.horizontal(|ui| {
                    confirm = ui.button("Confirm").clicked();
                    cancel = ui.button("Cancel").clicked();
                });
            });
            if confirm {
                let d = self.dialog.take().unwrap();
                if let Err(e) = self.execute_dialog(d, ctx) {
                    self.status = e.to_string();
                }
            } else if cancel {
                self.dialog = None;
            }
        }
        if self.close_dialog {
            egui::Window::new("Unsaved documents")
                .collapsible(false)
                .show(ctx, |ui| {
                    ui.label("Save recovery copies before closing Nova Terminal?");
                    if ui.button("Save recovery copies and close").clicked() {
                        let result = (|| -> Result<()> {
                            for d in &self.documents {
                                if d.dirty() {
                                    d.recovery()?;
                                }
                            }
                            self.persist()
                        })();
                        match result {
                            Ok(()) => self.close_requested = true,
                            Err(e) => self.status = e.to_string(),
                        }
                    }
                    if ui.button("Cancel").clicked() {
                        self.close_dialog = false;
                    }
                });
        }
    }
}

struct Native {
    ctx: egui::Context,
    graphics: Option<Graphics>,
    workspace: Option<Workspace>,
    last_frame: Instant,
    deadline: Option<Instant>,
    started: Instant,
    first_frame: bool,
    fatal: Option<anyhow::Error>,
    frames: u64,
    repaint_trace: Vec<String>,
    captured: bool,
}
impl ApplicationHandler<Wake> for Native {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.graphics.is_some() {
            return;
        }
        let result = (|| -> Result<()> {
            let window = Rc::new(
                event_loop.create_window(
                    Window::default_attributes()
                        .with_title("Nova Terminal")
                        .with_visible(!std::env::args().any(|a| a == "--unattended"))
                        .with_inner_size(winit::dpi::LogicalSize::new(1280.0, 800.0)),
                )?,
            );
            let context = softbuffer::Context::new(event_loop.owned_display_handle())
                .map_err(|e| anyhow::anyhow!(e.to_string()))?;
            let surface = softbuffer::Surface::new(&context, window.clone())
                .map_err(|e| anyhow::anyhow!(e.to_string()))?;
            self.ctx.set_visuals(egui::Visuals::dark());
            self.ctx.global_style_mut(|s| {
                s.animation_time = 0.0;
                s.visuals.text_cursor.blink = false;
                s.spacing.item_spacing = Vec2::new(7.0, 6.0);
                s.spacing.button_padding = Vec2::new(8.0, 4.0);
                s.visuals.panel_fill = Color32::from_rgb(28, 30, 35);
                s.visuals.window_fill = Color32::from_rgb(32, 34, 40);
                s.visuals.extreme_bg_color = Color32::from_rgb(23, 25, 29);
                s.visuals.selection.bg_fill = Color32::from_rgb(36, 82, 77);
                s.visuals.selection.stroke =
                    egui::Stroke::new(1.0_f32, Color32::from_rgb(141, 211, 193));
            });
            let input = egui_winit::State::new(
                self.ctx.clone(),
                egui::ViewportId::ROOT,
                &window,
                Some(window.scale_factor() as f32),
                None,
                None,
            );
            let workspace = Workspace::new(&self.ctx)?;
            if !workspace.settings.font_path.is_empty() {
                match std::fs::read(&workspace.settings.font_path) {
                    Ok(bytes) => {
                        let mut fonts = egui::FontDefinitions::default();
                        fonts
                            .font_data
                            .insert("custom".into(), Arc::new(egui::FontData::from_owned(bytes)));
                        fonts
                            .families
                            .get_mut(&egui::FontFamily::Monospace)
                            .unwrap()
                            .insert(0, "custom".into());
                        self.ctx.set_fonts(fonts);
                    }
                    Err(e) => eprintln!("Font: {e}"),
                }
            }
            self.workspace = Some(workspace);
            self.graphics = Some(Graphics {
                window,
                input,
                surface,
                renderer: EguiSoftwareRender::new(ColorFieldOrder::Bgra).with_caching(false),
            });
            self.schedule();
            Ok(())
        })();
        if let Err(e) = result {
            self.fatal = Some(e);
            exit_loop(event_loop);
        }
    }
    fn user_event(&mut self, _: &ActiveEventLoop, event: Wake) {
        let Wake::Paint(delay) = event;
        self.schedule_after(delay);
    }
    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(g) = &mut self.graphics else {
            return;
        };
        let response = g.input.on_window_event(&g.window, &event);
        if response.repaint && !matches!(event, WindowEvent::RedrawRequested) {
            self.schedule();
        }
        match event {
            WindowEvent::CloseRequested => {
                if let Some(w) = &mut self.workspace {
                    if w.documents.iter().any(Document::dirty) {
                        w.close_dialog = true;
                        self.schedule();
                    } else {
                        if let Err(e) = w.persist() {
                            w.status = format!("Session save failed: {e}");
                            self.schedule();
                            return;
                        }
                        exit_loop(event_loop);
                    }
                }
            }
            WindowEvent::RedrawRequested => {
                if let Err(e) = self.draw() {
                    self.fatal = Some(e);
                    exit_loop(event_loop);
                }
            }
            _ => {}
        }
    }
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if std::env::args().any(|a| a == "--benchmark")
            && self.started.elapsed() > Duration::from_secs(20)
        {
            let _ = std::fs::write(
                state::data_dir().join("render-diagnostics.txt"),
                format!("Frames: {}\n{}", self.frames, self.repaint_trace.join("\n")),
            );
            if let Some(w) = &mut self.workspace {
                let _ = w.persist();
            }
            exit_loop(event_loop);
            return;
        }
        if self.workspace.as_ref().is_some_and(|w| w.close_requested) {
            exit_loop(event_loop);
            return;
        }
        if let Some(d) = self.deadline {
            if Instant::now() >= d {
                self.deadline = None;
                if std::env::args().any(|a| a == "--unattended") {
                    if let Err(e) = self.draw() {
                        self.fatal = Some(e);
                        exit_loop(event_loop);
                        return;
                    }
                } else if let Some(g) = &self.graphics {
                    g.window.request_redraw();
                }
                event_loop.set_control_flow(
                    self.deadline
                        .map_or(ControlFlow::Wait, ControlFlow::WaitUntil),
                );
            } else {
                event_loop.set_control_flow(ControlFlow::WaitUntil(d));
            }
        } else {
            event_loop.set_control_flow(ControlFlow::Wait);
        }
    }
}
impl Native {
    fn schedule(&mut self) {
        self.schedule_after(Duration::ZERO);
    }
    fn schedule_after(&mut self, delay: Duration) {
        if delay == Duration::MAX {
            return;
        }
        let fps = self
            .workspace
            .as_ref()
            .map(|w| {
                if w.settings.vm_mode {
                    w.settings.fps
                } else {
                    60
                }
            })
            .unwrap_or(30);
        let Some(requested) = Instant::now().checked_add(delay) else {
            return;
        };
        let when = (self.last_frame + Duration::from_secs_f64(1.0 / fps as f64)).max(requested);
        self.deadline = Some(self.deadline.map_or(when, |d| d.min(when)));
    }
    fn draw(&mut self) -> Result<()> {
        let Some(g) = &mut self.graphics else {
            return Ok(());
        };
        let size = g.window.inner_size();
        if size.width == 0 || size.height == 0 {
            return Ok(());
        }
        g.surface
            .resize(
                NonZeroU32::new(size.width).unwrap(),
                NonZeroU32::new(size.height).unwrap(),
            )
            .map_err(|e| anyhow::anyhow!(e.to_string()))?;
        let raw = g.input.take_egui_input(&g.window);
        let event_kinds = raw
            .events
            .iter()
            .map(|e| match e {
                egui::Event::PointerMoved(_) => "pointer",
                egui::Event::MouseMoved(_) => "mouse",
                egui::Event::WindowFocused(_) => "focus",
                egui::Event::Key { .. } => "key",
                _ => "other",
            })
            .collect::<Vec<_>>();
        let workspace = self.workspace.as_mut().unwrap();
        let out = self.ctx.run_ui(raw, |ui| workspace.ui(ui));
        self.frames += 1;
        if self.repaint_trace.len() < 32 {
            self.repaint_trace.push(format!(
                "frame {}: {:?}; events {:?}",
                self.frames,
                self.ctx.repaint_causes(),
                event_kinds
            ));
        }
        g.input
            .handle_platform_output(&g.window, out.platform_output);
        let jobs = self.ctx.tessellate(out.shapes, out.pixels_per_point);
        let mut buffer = g
            .surface
            .buffer_mut()
            .map_err(|e| anyhow::anyhow!(e.to_string()))?;
        buffer.fill(0x00181a1f);
        g.renderer.render(
            &mut BufferMutRef::new(
                bytemuck::cast_slice_mut(&mut buffer),
                size.width as usize,
                size.height as usize,
            ),
            &jobs,
            &out.textures_delta,
            out.pixels_per_point,
        );
        if !self.captured
            && self.started.elapsed() > Duration::from_secs(2)
            && std::env::args().any(|a| a == "--benchmark")
        {
            crate::diagnostics::frame(
                &state::data_dir().join("render-check.bmp"),
                size.width,
                size.height,
                &buffer,
            )?;
            self.captured = true;
        }
        buffer
            .present()
            .map_err(|e| anyhow::anyhow!(e.to_string()))?;
        self.last_frame = Instant::now();
        if !self.first_frame {
            self.first_frame = true;
            let _ = std::fs::create_dir_all(state::data_dir());
            let _ = std::fs::write(
                state::data_dir().join("startup-ms.txt"),
                self.started.elapsed().as_millis().to_string(),
            );
        }
        if let Some(v) = out.viewport_output.get(&egui::ViewportId::ROOT) {
            self.schedule_after(v.repaint_delay);
        }
        Ok(())
    }
}
pub fn run() -> Result<()> {
    let started = Instant::now();
    let event_loop = EventLoop::<Wake>::with_user_event().build()?;
    let proxy = event_loop.create_proxy();
    let ctx = egui::Context::default();
    let wake = proxy.clone();
    ctx.set_request_repaint_callback(move |info| {
        let _ = wake.send_event(Wake::Paint(info.delay));
    });
    let mut native = Native {
        ctx,
        graphics: None,
        workspace: None,
        last_frame: Instant::now() - Duration::from_secs(1),
        deadline: None,
        started,
        first_frame: false,
        fatal: None,
        frames: 0,
        repaint_trace: vec![],
        captured: false,
    };
    event_loop.run_app(&mut native)?;
    if std::env::args().any(|a| a == "--benchmark") {
        let _ = std::fs::write(state::data_dir().join("exit-loop.txt"), "returned");
    }
    if let Some(e) = native.fatal {
        return Err(e);
    }
    drop(native);
    if std::env::args().any(|a| a == "--benchmark") {
        let _ = std::fs::write(state::data_dir().join("exit-drop.txt"), "dropped");
    }
    Ok(())
}
