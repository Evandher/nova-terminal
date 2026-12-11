use crate::terminal_view::show as terminal_ui;
use crate::theme::{self, Icon};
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
    ExplorerFolder(u64),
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
    split_tabs: [usize; 2],
    logo: egui::TextureHandle,
    documents: Vec<Document>,
    document: usize,
    dirs: HashMap<PathBuf, Vec<Entry>>,
    expanded: HashMap<u64, HashSet<PathBuf>>,
    flat: Vec<(Entry, usize)>,
    flat_root: PathBuf,
    flat_session: u64,
    watched: HashSet<PathBuf>,
    watcher: notify::RecommendedWatcher,
    changed: Arc<AtomicBool>,
    watcher_error: Arc<std::sync::Mutex<Option<String>>>,
    status: String,
    dialog: Option<Dialog>,
    palette: bool,
    palette_index: usize,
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
    closing_document: Option<PathBuf>,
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
            split_tabs: [0, 1],
            logo: crate::brand::logo_texture(ctx),
            document: settings.active_document,
            settings,
            terminals: vec![],
            documents,
            dirs: HashMap::new(),
            expanded: HashMap::new(),
            flat: vec![],
            flat_root: PathBuf::new(),
            flat_session: 0,
            watched: HashSet::new(),
            watcher,
            changed,
            watcher_error,
            status: initial_status,
            dialog: None,
            palette: false,
            palette_index: 0,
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
            closing_document: None,
            prompt_name: String::new(),
            prompt_text: String::new(),
        };
        let root = app.settings.root.clone();
        app.watch(&root);
        let _ = app.git_tx.try_send(root);
        app.restore_terminals(ctx);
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
        // Developer render reviews exercise the actual UI; temporary views are not persisted.
        if std::env::args().any(|a| a == "--review=palette") {
            app.palette = true;
        }
        if std::env::args().any(|a| a == "--review=markdown") {
            let readme = app.settings.root.join("README.md");
            if readme.is_file() {
                app.open(&readme);
            }
            if let Some(d) = app.documents.get_mut(app.document) {
                d.preview = 1;
            }
        }
        if std::env::args().any(|a| a == "--review=split") {
            app.toggle_split(ctx);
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
    fn restore_terminals(&mut self, ctx: &egui::Context) {
        let mut restored = vec![None; self.settings.shells.len()];
        for (i, name) in self.settings.shells.iter().enumerate() {
            let cwd = self
                .settings
                .terminal_dirs
                .get(i)
                .filter(|p| p.is_dir())
                .unwrap_or(&self.settings.root);
            match Terminal::spawn(name, cwd, self.settings.scrollback, ctx.clone()) {
                Ok(mut terminal) => {
                    terminal.explorer_dir = self
                        .settings
                        .explorer_dirs
                        .get(i)
                        .filter(|path| path.is_absolute())
                        .cloned();
                    restored[i] = Some(self.terminals.len());
                    self.terminals.push(terminal);
                }
                Err(e) => self.status = format!("{name}: {e:#}"),
            }
        }
        let remap = |index: usize| restored.get(index).copied().flatten();
        self.active = remap(self.settings.active_terminal).unwrap_or(0);
        self.split = self.settings.split && self.terminals.len() >= 2;
        if self.split {
            self.split_tabs = self
                .settings
                .split_tabs
                .and_then(|[left, right]| Some([remap(left)?, remap(right)?]))
                .filter(|tabs| tabs[0] != tabs[1] && tabs.contains(&self.active))
                .unwrap_or([self.active, (self.active + 1) % self.terminals.len()]);
        }
        if !self.terminals.is_empty() {
            self.select_terminal(self.active);
        }
    }
    fn explorer_root(&self) -> PathBuf {
        self.terminals
            .get(self.active)
            .and_then(|terminal| {
                terminal
                    .explorer_dir
                    .clone()
                    .or_else(|| terminal.integration.lock().unwrap().cwd.clone())
            })
            .filter(|path| path.is_absolute())
            .unwrap_or_else(|| self.settings.root.clone())
    }
    fn new_terminal(&mut self, shell: &str, ctx: &egui::Context) {
        match Terminal::spawn(
            shell,
            &self
                .terminals
                .get(self.active)
                .and_then(|t| t.integration.lock().unwrap().cwd.clone())
                .filter(|path| path.is_dir())
                .unwrap_or_else(|| self.settings.root.clone()),
            self.settings.scrollback,
            ctx.clone(),
        ) {
            Ok(t) => {
                self.terminals.push(t);
                self.select_terminal(self.terminals.len() - 1);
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
        self.settings.explorer_dirs = self
            .terminals
            .iter()
            .map(|t| t.explorer_dir.clone().unwrap_or_default())
            .collect();
        self.settings.split_tabs = self.split.then_some(self.split_tabs);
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
            && self.closing_document.is_none()
            && !self.close_dialog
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
        let project_name = self
            .settings
            .root
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        egui::Panel::top("toolbar")
            .frame(theme::frame(theme::BAR, 10))
            .show_inside(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.set_min_height(30.0);
                    ui.image((self.logo.id(), Vec2::splat(28.0)));
                    ui.label(RichText::new("Nova Terminal").size(14.0).strong());
                    ui.add_space(12.0);
                    if ui
                        .add(
                            egui::Button::new(RichText::new(&project_name).color(theme::MUTED))
                                .frame(false),
                        )
                        .on_hover_text("Open another project workspace")
                        .clicked()
                    {
                        self.dialog = Some(Dialog {
                            action: Action::SwitchRoot,
                            value: self.settings.root.display().to_string(),
                        });
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if theme::icon_button(ui, Icon::Settings, self.preferences, "Preferences")
                            .clicked()
                        {
                            self.preferences = !self.preferences;
                        }
                        if theme::icon_button(
                            ui,
                            Icon::Preview,
                            self.settings.editor,
                            "Show / hide editor",
                        )
                        .clicked()
                        {
                            self.settings.editor = !self.settings.editor;
                        }
                        let w = ui.available_width().min(330.0);
                        if w > 100.0
                            && ui
                                .add_sized(
                                    [w, 28.0],
                                    egui::Button::new(
                                        RichText::new(
                                            "Search commands…                         Ctrl+K",
                                        )
                                        .size(11.5)
                                        .color(theme::MUTED),
                                    )
                                    .fill(theme::RAISED),
                                )
                                .clicked()
                        {
                            self.palette = true;
                            self.search.clear();
                        }
                    });
                });
            });
        egui::Panel::bottom("status")
            .frame(theme::frame(theme::BAR, 6))
            .show_inside(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.set_min_height(16.0);
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(13.0), egui::Sense::hover());
                    theme::paint_icon(ui.painter(), r, Icon::Folder, theme::MUTED);
                    ui.label(RichText::new(&project_name).size(11.0).color(theme::MUTED))
                        .on_hover_text(self.settings.root.display().to_string());
                    if !self.git.branch.is_empty() {
                        ui.add_space(8.0);
                        let (r, _) =
                            ui.allocate_exact_size(Vec2::splat(13.0), egui::Sense::hover());
                        theme::paint_icon(ui.painter(), r, Icon::Branch, theme::ACCENT);
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(&self.git.branch)
                                        .size(11.0)
                                        .color(theme::ACCENT),
                                )
                                .frame(false),
                            )
                            .on_hover_text("Open Git changes")
                            .clicked()
                        {
                            self.git_open = true;
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if self.settings.vm_mode {
                            ui.label(RichText::new("VM").size(10.0).color(theme::ACCENT));
                        }
                        ui.label(
                            RichText::new(&self.metrics_text)
                                .size(10.5)
                                .color(theme::MUTED),
                        );
                        ui.add_space(10.0);
                        ui.label(
                            RichText::new(
                                self.terminals
                                    .get(self.active)
                                    .map(|t| t.name.as_str())
                                    .unwrap_or("No shell"),
                            )
                            .size(10.5)
                            .color(theme::MUTED),
                        );
                        ui.label(RichText::new("UTF-8").size(10.5).color(theme::MUTED));
                    });
                });
                if !self.status.is_empty() {
                    ui.horizontal(|ui| {
                        ui.colored_label(theme::AMBER, &self.status);
                        if theme::icon_button(ui, Icon::Close, false, "Dismiss notification")
                            .clicked()
                        {
                            self.status.clear();
                        }
                    });
                }
            });
        egui::Panel::left("activity")
            .exact_size(46.0)
            .resizable(false)
            .frame(theme::frame(theme::BAR, 0))
            .show_inside(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 3.0;
                if theme::activity(ui, Icon::Files, self.settings.explorer, "Explorer").clicked() {
                    self.settings.explorer = !self.settings.explorer;
                }
                if theme::activity(ui, Icon::Search, self.palette, "Command palette · Ctrl+K")
                    .clicked()
                {
                    self.palette = true;
                    self.search.clear();
                }
                if theme::activity(ui, Icon::Branch, self.git_open, "Source control").clicked() {
                    self.git_open = !self.git_open;
                    let _ = self.git_tx.try_send(self.settings.root.clone());
                }
                if theme::activity(ui, Icon::Terminal, false, "Focus terminal").clicked()
                    && let Some(t) = self.terminals.get_mut(self.active)
                {
                    t.request_focus = true;
                }
                if theme::activity(ui, Icon::Library, self.library, "Prompt library").clicked() {
                    self.library = !self.library;
                }
                if theme::activity(ui, Icon::History, self.history, "Command history").clicked() {
                    self.history = !self.history;
                }
                ui.allocate_ui_with_layout(
                    Vec2::new(46.0, ui.available_height()),
                    egui::Layout::bottom_up(egui::Align::Center),
                    |ui| {
                        if theme::activity(ui, Icon::Settings, self.preferences, "Preferences")
                            .clicked()
                        {
                            self.preferences = !self.preferences;
                        }
                    },
                );
            });
        if self.settings.explorer {
            let root = self.explorer_root();
            egui::Panel::left("files")
                .default_size(230.0)
                .min_size(160.0)
                .resizable(true)
                .frame(theme::frame(theme::SIDE, 0))
                .show_inside(ui, |ui| {
                    theme::frame(theme::SIDE, 10).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("EXPLORER")
                                    .size(10.0)
                                    .color(theme::MUTED)
                                    .strong(),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if theme::icon_button(ui, Icon::Folder, false, "New directory")
                                        .clicked()
                                    {
                                        self.dialog = Some(Dialog {
                                            action: Action::NewDir(root.clone()),
                                            value: String::new(),
                                        });
                                    }
                                    if theme::icon_button(ui, Icon::Plus, false, "New file")
                                        .clicked()
                                    {
                                        self.dialog = Some(Dialog {
                                            action: Action::NewFile(root.clone()),
                                            value: String::new(),
                                        });
                                    }
                                },
                            );
                        });
                        ui.add_space(5.0);
                        ui.horizontal(|ui| {
                            let (r, _) =
                                ui.allocate_exact_size(Vec2::splat(16.0), egui::Sense::hover());
                            theme::paint_icon(ui.painter(), r, Icon::Folder, theme::ACCENT);
                            let folder = root.file_name().map_or_else(
                                || root.display().to_string(),
                                |name| name.to_string_lossy().into_owned(),
                            );
                            let button =
                                egui::Button::new(RichText::new(folder).size(12.0).strong())
                                    .frame(false)
                                    .truncate();
                            if let Some(terminal) = self.terminals.get(self.active) {
                                if ui
                                    .add(button)
                                    .on_hover_text(format!("Change folder · {}", root.display()))
                                    .clicked()
                                {
                                    self.dialog = Some(Dialog {
                                        action: Action::ExplorerFolder(terminal.id),
                                        value: root.display().to_string(),
                                    });
                                }
                            } else {
                                ui.add_enabled(false, button);
                            }
                        });
                        if let Some(terminal) = self.terminals.get(self.active) {
                            ui.label(
                                RichText::new(format!("{} · {}", self.active + 1, terminal.name))
                                    .size(10.5)
                                    .color(theme::MUTED),
                            );
                        }
                    });
                    self.tree(ui, &root, 0);
                });
        }
        if self.settings.editor && !self.documents.is_empty() {
            egui::Panel::right("editor")
                .default_size(480.0)
                .min_size(300.0)
                .resizable(true)
                .frame(theme::frame(theme::BG, 0))
                .show_inside(ui, |ui| self.editor(ui));
        }
        egui::CentralPanel::default().frame(theme::frame(theme::BG,0)).show_inside(ui,|ui| {
            theme::frame(theme::BAR,0).show(ui,|ui|{
                ui.horizontal(|ui|{
                    ui.spacing_mut().item_spacing.x=0.0;
                    let mut close=None;let mut selected=None;let mut split_requested=false;
                    ui.allocate_ui_with_layout(Vec2::new((ui.available_width()-105.0).max(60.0),36.0),egui::Layout::left_to_right(egui::Align::Center),|ui|{
                        egui::ScrollArea::horizontal().id_salt("terminal-tabs").scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden).show(ui,|ui|{
                            ui.horizontal(|ui|{
                                for(i,t)in self.terminals.iter().enumerate(){
                                    let label=format!("{} · {}",i+1,t.name);
                                    let(response,closed)=theme::tab(ui,&label,Icon::Terminal,self.active==i,false,true);
                                    if response.clicked(){selected=Some(i);}
                                    if closed{close=Some(i);}
                                    response.on_hover_text(&t.name).context_menu(|ui|{if ui.button(if self.split {"Show only this terminal"} else {"Split terminal"}).clicked(){selected=Some(i);split_requested=true;ui.close();}
 if ui.button("Close terminal").clicked(){close=Some(i);ui.close();}});
                                }
                            });
                        });
                    });
                    if let Some(i)=selected{self.select_terminal(i);}
                    if let Some(i)=close{
                        let old=self.terminals.remove(i);self.expanded.remove(&old.id);self.history_records.extend(old.integration.lock().unwrap().blocks.iter().cloned().map(|mut b|{b.output.clear();b}));
                        if self.history_records.len()>1000{self.history_records.drain(..self.history_records.len()-1000);}
                        self.after_terminal_closed(i);
                    }
                    ui.menu_button(RichText::new("+").size(19.0).color(theme::MUTED),|ui|{for shell in platform::SHELLS{if ui.button(*shell).clicked(){self.new_terminal(shell,&ctx);ui.close();}}}).response.on_hover_text("New terminal");
                    if theme::icon_button(ui,Icon::Split,self.split,if self.split {"Collapse split"} else {"Split terminal"}).clicked()||split_requested{self.toggle_split(&ctx);}
                    ui.menu_button(RichText::new("···").size(15.0).color(theme::MUTED),|ui|{
                        if ui.button("Command blocks").clicked(){self.blocks= !self.blocks;ui.close();}
                        if ui.button("Command history").clicked(){self.history=true;ui.close();}
                        if ui.button("Prompt library").clicked(){self.library=true;ui.close();}
                    }).response.on_hover_text("Terminal actions");
                });
            });
            theme::frame(theme::BG,14).show(ui,|ui| {
            if self.terminals.is_empty() {
                ui.label("Open a terminal from + Terminal. Shell errors appear in the status bar.");
                return;
            }
            if self.split {
                let [left, right] = self.split_tabs;
                let (area, _) = ui.allocate_exact_size(ui.available_size(), egui::Sense::hover());
                let handle = 8.0;
                let usable = (area.width() - handle).max(1.0);
                let divider = area.left() + usable * self.split_ratio;
                let handle_rect = egui::Rect::from_min_max(egui::pos2(divider, area.top()), egui::pos2(divider + handle, area.bottom()));
                let response = ui.interact(handle_rect, ui.id().with("split-divider"), egui::Sense::drag())
                    .on_hover_cursor(egui::CursorIcon::ResizeHorizontal);
                if response.dragged() {
                    self.split_ratio = (self.split_ratio + response.drag_delta().x / usable).clamp(0.2, 0.8);
                }
                ui.painter().vline(handle_rect.center().x, area.y_range(), egui::Stroke::new(1.0_f32, if response.hovered() || response.dragged() {theme::ACCENT} else {theme::BORDER}));
                for (side, index, rect) in [
                    ("Left",left,egui::Rect::from_min_max(area.min, egui::pos2(divider,area.bottom()))),
                    ("Right",right,egui::Rect::from_min_max(egui::pos2(divider+handle,area.top()),area.max)),
                ] {
                    ui.scope_builder(egui::UiBuilder::new().id_salt(side).max_rect(rect), |ui| {
                        ui.set_clip_rect(ui.clip_rect().intersect(rect));
                        let active = self.active == index;
                        let label = format!("{side} · {} · {}", index + 1, self.terminals[index].name);
                        if ui.add_sized([rect.width(),26.0],egui::Button::new(RichText::new(label).size(11.0).color(if active {theme::ACCENT} else {theme::MUTED})).fill(if active {theme::SELECT} else {theme::BAR}).truncate()).clicked() {
                            self.select_terminal(index);
                        }
                        self.show_terminal(ui, index);
                    });
                }
            } else {
                self.show_terminal(ui, self.active);
            }
            });
        });
        self.windows(&ctx);
    }
    fn show_terminal(&mut self, ui: &mut egui::Ui, index: usize) {
        let terminal = &mut self.terminals[index];
        let input_allowed = !self.palette
            && !self.library
            && !self.history
            && self.dialog.is_none()
            && self.closing_document.is_none()
            && !self.close_dialog;
        if ui
            .push_id(terminal.id, |ui| {
                terminal_ui(ui, terminal, self.settings.font_size, input_allowed)
            })
            .inner
        {
            self.active = index;
        }
    }
    fn select_terminal(&mut self, index: usize) {
        if self.split && !self.split_tabs.contains(&index) {
            let side = usize::from(self.active == self.split_tabs[1]);
            self.split_tabs[side] = index;
        }
        self.active = index;
        for (i, terminal) in self.terminals.iter_mut().enumerate() {
            terminal.request_focus = i == index;
        }
    }
    fn after_terminal_closed(&mut self, closed: usize) {
        let adjust = |index: usize| index - usize::from(index > closed);
        self.active = adjust(self.active).min(self.terminals.len().saturating_sub(1));
        if self.split {
            if let Some(side) = self.split_tabs.iter().position(|&index| index == closed) {
                self.active = adjust(self.split_tabs[1 - side]);
                self.split = false;
            } else {
                self.split_tabs = self.split_tabs.map(adjust);
            }
        }
        if !self.terminals.is_empty() {
            self.select_terminal(self.active);
        }
    }
    fn toggle_split(&mut self, ctx: &egui::Context) {
        if self.split {
            self.split = false;
            self.select_terminal(self.active);
            return;
        }
        let left = self.active;
        if self.terminals.len() < 2 {
            let shell = self
                .terminals
                .get(left)
                .map(|t| t.name.clone())
                .unwrap_or_else(|| "PowerShell 7".into());
            if self.terminals.is_empty() {
                self.new_terminal(&shell, ctx);
            }
            if self.terminals.len() == 1 {
                self.new_terminal(&shell, ctx);
            }
        }
        if self.terminals.len() >= 2 {
            self.split_tabs = [left, (left + 1) % self.terminals.len()];
            self.split = true;
            self.select_terminal(left);
        }
    }
    fn flatten(&mut self, path: &Path, depth: usize, session: u64) {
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
            if e.directory
                && self
                    .expanded
                    .get(&session)
                    .is_some_and(|dirs| dirs.contains(&e.path))
            {
                self.flatten(&e.path, depth + 1, session);
            }
        }
    }
    fn tree(&mut self, ui: &mut egui::Ui, path: &Path, depth: usize) {
        let session = self.terminals.get(self.active).map_or(0, |t| t.id);
        if self.flat_root != path || self.flat_session != session || self.dirs.is_empty() {
            self.flat_root = path.to_owned();
            self.flat_session = session;
            self.flat.clear();
            self.flatten(path, depth, session);
        }
        ui.spacing_mut().item_spacing.y = 0.0;
        let row_height = 27.0;
        egui::ScrollArea::both()
            .id_salt((self.terminals.get(self.active).map(|t| t.id), path))
            .show_rows(ui, row_height, self.flat.len(), |ui, range| {
                for i in range {
                    let (e, depth) = self.flat[i].clone();
                    let name = e
                        .path
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned();
                    let selected = self
                        .documents
                        .get(self.document)
                        .is_some_and(|d| d.path == e.path);
                    let (rect, response) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width().max(150.0), row_height),
                        egui::Sense::click(),
                    );
                    let painter = ui.painter().with_clip_rect(rect);
                    if selected || response.hovered() {
                        painter.rect_filled(
                            rect,
                            0.0,
                            if selected {
                                theme::SELECT
                            } else {
                                theme::RAISED
                            },
                        );
                    }
                    if selected {
                        painter.rect_filled(
                            egui::Rect::from_min_size(rect.min, Vec2::new(2.0, row_height)),
                            0.0,
                            theme::ACCENT,
                        );
                    }
                    for level in 0..depth {
                        let x = rect.left() + 14.0 + level as f32 * 15.0;
                        painter.vline(x, rect.y_range(), egui::Stroke::new(1.0_f32, theme::BORDER));
                    }
                    let x = rect.left() + 9.0 + depth as f32 * 15.0;
                    if e.directory {
                        let center = egui::pos2(x + 4.0, rect.center().y);
                        let points = if self
                            .expanded
                            .get(&session)
                            .is_some_and(|dirs| dirs.contains(&e.path))
                        {
                            [
                                center + egui::vec2(-3.0, -1.5),
                                center + egui::vec2(0.0, 1.5),
                                center + egui::vec2(3.0, -1.5),
                            ]
                        } else {
                            [
                                center + egui::vec2(-1.5, -3.0),
                                center + egui::vec2(1.5, 0.0),
                                center + egui::vec2(-1.5, 3.0),
                            ]
                        };
                        painter.line_segment(
                            [points[0], points[1]],
                            egui::Stroke::new(1.0_f32, theme::MUTED),
                        );
                        painter.line_segment(
                            [points[1], points[2]],
                            egui::Stroke::new(1.0_f32, theme::MUTED),
                        );
                    }
                    let (icon, color) = if e.directory {
                        (
                            Icon::Folder,
                            if selected {
                                theme::ACCENT
                            } else {
                                theme::MUTED
                            },
                        )
                    } else {
                        theme::file_icon(&e.path)
                    };
                    theme::paint_icon(
                        &painter,
                        egui::Rect::from_center_size(
                            egui::pos2(x + 22.0, rect.center().y),
                            Vec2::splat(16.0),
                        ),
                        icon,
                        color,
                    );
                    let text_rect = egui::Rect::from_min_max(
                        egui::pos2(x + 36.0, rect.top()),
                        rect.right_bottom() - egui::vec2(18.0, 0.0),
                    );
                    painter.with_clip_rect(text_rect).text(
                        egui::pos2(x + 36.0, rect.center().y),
                        egui::Align2::LEFT_CENTER,
                        &name,
                        FontId::proportional(12.5),
                        if selected {
                            theme::TEXT
                        } else {
                            Color32::from_rgb(178, 186, 199)
                        },
                    );
                    if let Some(doc) = self.documents.iter().find(|d| d.path == e.path)
                        && (doc.dirty() || doc.conflict)
                    {
                        painter.circle_filled(
                            egui::pos2(rect.right() - 10.0, rect.center().y),
                            2.5,
                            if doc.conflict {
                                Color32::LIGHT_RED
                            } else {
                                theme::AMBER
                            },
                        );
                    }
                    let response = response.on_hover_text(e.path.display().to_string());
                    if response.clicked() {
                        if e.directory {
                            let expanded = self.expanded.entry(session).or_default();
                            if !expanded.remove(&e.path) {
                                expanded.insert(e.path.clone());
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
    fn close_document(&mut self, index: usize) {
        self.documents.remove(index);
        if index < self.document {
            self.document -= 1;
        }
        self.document = self.document.min(self.documents.len().saturating_sub(1));
    }
    fn request_document_close(&mut self, index: usize) {
        if self.documents[index].dirty() {
            self.closing_document = Some(self.documents[index].path.clone());
        } else {
            self.close_document(index);
        }
    }
    fn editor(&mut self, ui: &mut egui::Ui) {
        let mut close_tab = None;
        let mut save_tab = None;
        theme::frame(theme::BAR, 0).show(ui, |ui| {
            egui::ScrollArea::horizontal()
                .id_salt("document-tabs")
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        for (i, d) in self.documents.iter().enumerate() {
                            let name = d.path.file_name().unwrap_or_default().to_string_lossy();
                            let (icon, _) = theme::file_icon(&d.path);
                            let (response, closed) =
                                theme::tab(ui, &name, icon, i == self.document, d.dirty(), true);
                            if response.clicked() {
                                self.document = i;
                            }
                            if closed {
                                close_tab = Some(i);
                            }
                            response
                                .on_hover_text(d.path.display().to_string())
                                .context_menu(|ui| {
                                    if ui.button("Save").clicked() {
                                        save_tab = Some(i);
                                        ui.close();
                                    }
                                    if ui.button("Copy file path").clicked() {
                                        ui.ctx().copy_text(d.path.display().to_string());
                                        ui.close();
                                    }
                                    if ui.button("Close document").clicked() {
                                        close_tab = Some(i);
                                        ui.close();
                                    }
                                });
                        }
                    });
                });
        });
        if let Some(i) = save_tab
            && let Err(e) = self.documents[i].save()
        {
            self.status = e.to_string();
        }
        if let Some(i) = close_tab {
            self.request_document_close(i);
        }
        let Some(d) = self.documents.get_mut(self.document) else {
            return;
        };
        let mut close = false;
        let mut close_after_recovery = false;
        theme::frame(theme::BG, 8).show(ui, |ui| {
            ui.horizontal(|ui| {
                let relative = d
                    .path
                    .strip_prefix(&self.settings.root)
                    .unwrap_or(&d.path)
                    .display()
                    .to_string();
                ui.add(
                    egui::Label::new(RichText::new(relative).size(10.5).color(theme::MUTED))
                        .truncate(),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if theme::icon_button(ui, Icon::Close, false, "Close document").clicked() {
                        close = true;
                    }
                    if theme::icon_button(ui, Icon::Play, false, "Run script…").clicked() {
                        self.dialog = Some(Dialog {
                            action: Action::Run(d.path.clone()),
                            value: String::new(),
                        });
                    }
                    if theme::icon_button(ui, Icon::Save, d.dirty(), "Save · Ctrl+S").clicked()
                        && let Err(e) = d.save()
                    {
                        self.status = e.to_string();
                    }
                });
            });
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
                            close_after_recovery = true;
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
        theme::frame(theme::BG, 14).show(ui, |ui| {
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
                                    .frame(egui::Frame::NONE)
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
                                .frame(egui::Frame::NONE)
                                .desired_width(f32::INFINITY)
                                .desired_rows(30)
                                .layouter(&mut layouter),
                        );
                    });
            }
        });
        if close_after_recovery {
            self.close_document(self.document);
        } else if close {
            self.request_document_close(self.document);
        }
    }
    fn execute_dialog(&mut self, dialog: Dialog, ctx: &egui::Context) -> Result<()> {
        let explorer_root = self.explorer_root();
        match dialog.action {
            Action::NewFile(parent) => {
                let p = platform::safe_child(&explorer_root, &parent, &dialog.value)?;
                std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&p)?;
                self.open(&p);
            }
            Action::NewDir(parent) => {
                std::fs::create_dir(platform::safe_child(
                    &explorer_root,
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
                    platform::safe_child(&explorer_root, p.parent().unwrap(), &dialog.value)?;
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
                    p.canonicalize()?.starts_with(explorer_root.canonicalize()?),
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
                self.terminals.push(terminal);
                self.select_terminal(self.terminals.len() - 1);
            }
            Action::ExplorerFolder(id) => {
                let terminal = self
                    .terminals
                    .iter_mut()
                    .find(|t| t.id == id)
                    .ok_or_else(|| anyhow::anyhow!("Terminal session has closed"))?;
                let input = dialog.value.trim();
                terminal.explorer_dir = if input.is_empty() {
                    None
                } else {
                    let requested = PathBuf::from(input);
                    let path = if requested.is_absolute() {
                        requested
                    } else {
                        terminal
                            .explorer_dir
                            .clone()
                            .or_else(|| terminal.integration.lock().unwrap().cwd.clone())
                            .unwrap_or_else(|| self.settings.root.clone())
                            .join(requested)
                    };
                    anyhow::ensure!(path.is_dir(), "Choose an existing directory");
                    Some(path.canonicalize()?)
                };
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
                self.terminals.clear();
                self.expanded.clear();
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
                self.restore_terminals(ctx);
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
            let labels = [
                (
                    "New PowerShell terminal",
                    "Terminal",
                    "Ctrl+Shift+T",
                    Icon::Terminal,
                ),
                ("New CMD terminal", "Terminal", "", Icon::Terminal),
                ("Toggle split", "Layout", "", Icon::Split),
                ("Toggle explorer", "Layout", "", Icon::Files),
                ("Toggle editor", "Layout", "", Icon::Preview),
                ("Command history", "Workspace", "", Icon::History),
                ("Prompt library", "Workspace", "", Icon::Library),
                ("Preferences", "Workspace", "", Icon::Settings),
            ];
            let mut open = true;
            let mut chosen = None;
            let down =
                ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown));
            let up = ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp));
            let enter = ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
            let escape = ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
            let screen = ctx.viewport_rect();
            let palette_response = egui::Window::new("Commands")
                .id(egui::Id::new("nova-command-palette"))
                .title_bar(false)
                .collapsible(false)
                .resizable(false)
                .open(&mut open)
                .fixed_pos(egui::pos2(
                    (screen.center().x - 280.0).max(10.0),
                    screen.top() + 82.0,
                ))
                .default_width(560.0)
                .frame(
                    theme::frame(theme::SIDE, 14)
                        .stroke(egui::Stroke::new(1.0_f32, theme::BORDER))
                        .corner_radius(9),
                )
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("COMMAND PALETTE")
                                .size(10.0)
                                .color(theme::MUTED)
                                .strong(),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new("Esc to close").size(10.0).color(theme::MUTED));
                        });
                    });
                    ui.add_space(7.0);
                    let before = self.search.clone();
                    theme::frame(theme::BG, 10).corner_radius(5).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (r, _) =
                                ui.allocate_exact_size(Vec2::splat(20.0), egui::Sense::hover());
                            theme::paint_icon(ui.painter(), r, Icon::Search, theme::ACCENT);
                            ui.add(
                                egui::TextEdit::singleline(&mut self.search)
                                    .font(FontId::proportional(15.0))
                                    .hint_text("Find a command…")
                                    .desired_width(f32::INFINITY)
                                    .frame(egui::Frame::NONE),
                            )
                            .request_focus();
                        });
                    });
                    if self.search != before {
                        self.palette_index = 0;
                    }
                    let q = self.search.to_lowercase();
                    let filtered: Vec<_> = labels
                        .iter()
                        .enumerate()
                        .filter(|(_, c)| c.0.to_lowercase().contains(&q))
                        .collect();
                    if down {
                        self.palette_index =
                            (self.palette_index + 1).min(filtered.len().saturating_sub(1));
                    }
                    if up {
                        self.palette_index = self.palette_index.saturating_sub(1);
                    }
                    self.palette_index = self.palette_index.min(filtered.len().saturating_sub(1));
                    ui.add_space(9.0);
                    ui.spacing_mut().item_spacing.y = 2.0;
                    for (row, (index, (label, group, shortcut, icon))) in
                        filtered.iter().enumerate()
                    {
                        let (rect, response) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), 40.0),
                            egui::Sense::click(),
                        );
                        if row == self.palette_index || response.hovered() {
                            ui.painter().rect_filled(
                                rect,
                                5.0,
                                if row == self.palette_index {
                                    theme::SELECT
                                } else {
                                    theme::HOVER
                                },
                            );
                        }
                        theme::paint_icon(
                            ui.painter(),
                            egui::Rect::from_center_size(
                                rect.left_center() + egui::vec2(20.0, 0.0),
                                Vec2::splat(18.0),
                            ),
                            *icon,
                            if row == self.palette_index {
                                theme::ACCENT
                            } else {
                                theme::MUTED
                            },
                        );
                        ui.painter().text(
                            rect.left_center() + egui::vec2(40.0, -5.0),
                            egui::Align2::LEFT_CENTER,
                            *label,
                            FontId::proportional(13.0),
                            theme::TEXT,
                        );
                        ui.painter().text(
                            rect.left_center() + egui::vec2(40.0, 10.0),
                            egui::Align2::LEFT_CENTER,
                            *group,
                            FontId::proportional(10.0),
                            theme::MUTED,
                        );
                        ui.painter().text(
                            rect.right_center() - egui::vec2(12.0, 0.0),
                            egui::Align2::RIGHT_CENTER,
                            *shortcut,
                            FontId::monospace(10.0),
                            theme::MUTED,
                        );
                        if response.clicked() || (enter && row == self.palette_index) {
                            chosen = Some(*index);
                        }
                    }
                    if filtered.is_empty() {
                        ui.add_space(15.0);
                        ui.label(RichText::new("No matching commands").color(theme::MUTED));
                    }
                    ui.add_space(9.0);
                    ui.separator();
                    ui.label(
                        RichText::new("Up / Down  Navigate        Enter  Run")
                            .size(10.0)
                            .color(theme::MUTED),
                    );
                });
            if let Some(response) = palette_response
                && ctx.input(|i| {
                    i.pointer.any_pressed()
                        && i.pointer
                            .interact_pos()
                            .is_some_and(|p| !response.response.rect.contains(p))
                })
            {
                open = false;
            }
            if let Some(index) = chosen {
                match index {
                    0 => self.new_terminal("PowerShell 7", ctx),
                    1 => self.new_terminal("CMD", ctx),
                    2 => self.toggle_split(ctx),
                    3 => self.settings.explorer = !self.settings.explorer,
                    4 => self.settings.editor = !self.settings.editor,
                    5 => {
                        self.history = true;
                        self.search.clear();
                    }
                    6 => self.library = true,
                    _ => self.preferences = true,
                }
                self.palette = false;
            }
            if !open || escape {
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
                Action::ExplorerFolder(_) => "Change session folder",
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
                    Action::ExplorerFolder(_) => {
                        ui.label("Explorer folder for this terminal session");
                        ui.add(egui::TextEdit::singleline(&mut dialog.value).desired_width(385.0));
                        if ui.button("Follow terminal directory").clicked() {
                            dialog.value.clear();
                            confirm = true;
                        }
                    }
                    _ => {
                        ui.text_edit_singleline(&mut dialog.value);
                    }
                }
                ui.horizontal(|ui| {
                    confirm |= ui.button("Confirm").clicked();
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
            let modal = egui::Modal::new(egui::Id::new("close-nova")).show(ctx, |ui| {
                ui.heading("Unsaved changes");
                ui.label("Close Nova Terminal and discard unsaved edits?");
                ui.horizontal(|ui| {
                    let recovery = ui.button("Save recovery copies and close").clicked();
                    let discard = ui.button("Close without saving").clicked();
                    let cancel = ui.button("Cancel").clicked();
                    (recovery, discard, cancel)
                })
                .inner
            });
            let (recovery, discard, cancel) = modal.inner;
            if recovery || discard {
                let result = (|| -> Result<()> {
                    if recovery {
                        for document in self.documents.iter().filter(|d| d.dirty()) {
                            document.recovery()?;
                        }
                    }
                    self.persist()
                })();
                match result {
                    Ok(()) => self.close_requested = true,
                    Err(e) => {
                        self.status = e.to_string();
                        self.close_dialog = false;
                    }
                }
            } else if cancel || modal.should_close() {
                self.close_dialog = false;
            }
        } else if let Some(path) = &self.closing_document {
            let index = self.documents.iter().position(|d| &d.path == path);
            if let Some(index) = index {
                let modal = egui::Modal::new(egui::Id::new("close-document")).show(ctx, |ui| {
                    ui.heading("Unsaved changes");
                    ui.label(format!(
                        "Close {} and discard unsaved edits?",
                        path.file_name().unwrap_or_default().to_string_lossy()
                    ));
                    ui.horizontal(|ui| {
                        let save = ui.button("Save and close").clicked();
                        let discard = ui.button("Close without saving").clicked();
                        let cancel = ui.button("Cancel").clicked();
                        (save, discard, cancel)
                    })
                    .inner
                });
                let (save, discard, cancel) = modal.inner;
                if discard || save {
                    self.closing_document = None;
                    if save && let Err(e) = self.documents[index].save() {
                        self.status = e.to_string();
                    } else {
                        self.close_document(index);
                    }
                } else if cancel || modal.should_close() {
                    self.closing_document = None;
                }
            } else {
                self.closing_document = None;
            }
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
            let attributes = Window::default_attributes()
                .with_title("Nova Terminal")
                .with_theme(Some(winit::window::Theme::Dark))
                .with_window_icon(Some(crate::brand::window_icon()))
                .with_visible(!std::env::args().any(|a| a == "--unattended"))
                .with_inner_size(winit::dpi::LogicalSize::new(1280.0, 800.0));
            #[cfg(windows)]
            let attributes = {
                use winit::platform::windows::{BackdropType, Color, WindowAttributesExtWindows};
                attributes
                    .with_system_backdrop(BackdropType::None)
                    .with_title_background_color(Some(Color::from_rgb(21, 23, 28)))
                    .with_title_text_color(Color::from_rgb(184, 194, 205))
                    .with_border_color(Some(Color::from_rgb(43, 47, 55)))
                    .with_taskbar_icon(Some(crate::brand::taskbar_icon()))
            };
            let window = Rc::new(event_loop.create_window(attributes)?);
            let context = softbuffer::Context::new(event_loop.owned_display_handle())
                .map_err(|e| anyhow::anyhow!(e.to_string()))?;
            let surface = softbuffer::Surface::new(&context, window.clone())
                .map_err(|e| anyhow::anyhow!(e.to_string()))?;
            theme::install(&self.ctx);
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
            if !std::env::args().any(|a| a.starts_with("--review="))
                && let Some(w) = &mut self.workspace
            {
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
