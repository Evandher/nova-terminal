use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    #[serde(skip)]
    pub startup_warning: Option<String>,
    pub root: PathBuf,
    pub shells: Vec<String>,
    pub terminal_dirs: Vec<PathBuf>,
    pub explorer_dirs: Vec<PathBuf>,
    pub active_terminal: usize,
    pub active_document: usize,
    pub split: bool,
    pub split_ratio: f32,
    pub split_tabs: Option<[usize; 2]>,
    pub open_files: Vec<PathBuf>,
    pub theme: String,
    pub density: Option<crate::palette::Density>,
    pub art: Option<bool>,
    pub cursor: crate::palette::Cursor,
    pub default_shell: String,
    pub markdown_mode: u8,
    pub wrap: bool,
    pub font_size: f32,
    pub font_path: String,
    pub scrollback: usize,
    pub vm_mode: bool,
    pub fps: u32,
    pub explorer: bool,
    pub editor: bool,
    pub prompts: Vec<Prompt>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Prompt {
    pub name: String,
    pub text: String,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            startup_warning: None,
            root: std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
            shells: vec!["PowerShell 7".into()],
            terminal_dirs: vec![],
            explorer_dirs: vec![],
            active_terminal: 0,
            active_document: 0,
            split: false,
            split_ratio: 0.5,
            split_tabs: None,
            open_files: vec![],
            theme: "Luna".into(),
            density: None,
            art: None,
            cursor: Default::default(),
            default_shell: "PowerShell 7".into(),
            markdown_mode: 0,
            wrap: true,
            font_size: 14.0,
            font_path: String::new(),
            scrollback: 2000,
            vm_mode: true,
            fps: 30,
            explorer: true,
            editor: true,
            prompts: vec![Prompt {
                name: "Review changes".into(),
                text: "Review the current changes for bugs and regressions. Run relevant tests."
                    .into(),
            }],
        }
    }
}
pub fn data_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.join("data")))
        .unwrap_or_else(|| PathBuf::from("data"))
}
impl Settings {
    fn normalize(&mut self) {
        if !self.font_size.is_finite() {
            self.font_size = 14.0;
        }
        if !self.split_ratio.is_finite() {
            self.split_ratio = 0.5;
        }
        self.font_size = self.font_size.clamp(10.0, 28.0);
        self.scrollback = self.scrollback.min(100_000);
        self.fps = self.fps.clamp(5, 60);
        self.split_ratio = self.split_ratio.clamp(0.2, 0.8);
        if !crate::platform::SHELLS.contains(&self.default_shell.as_str()) {
            self.default_shell = "PowerShell 7".into();
        }
        self.markdown_mode = self.markdown_mode.min(2);
        self.shells.truncate(12);
        self.open_files.truncate(32);
    }
    pub fn load() -> Self {
        let mut s: Self = match std::fs::read_to_string(data_dir().join("session.toml")) {
            Ok(text) => match toml::from_str(&text) {
                Ok(s) => s,
                Err(e) => Self {
                    startup_warning: Some(format!("Invalid session configuration: {e}")),
                    ..Default::default()
                },
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Self::default(),
            Err(e) => Self {
                startup_warning: Some(format!("Cannot load session: {e}")),
                ..Default::default()
            },
        };
        s.normalize();
        s
    }
    pub fn for_root(root: PathBuf, mut defaults: Self) -> Self {
        let path = project_dir(&root).join("workspace.toml");
        if let Some(mut saved) = std::fs::read_to_string(path)
            .ok()
            .and_then(|s| toml::from_str::<Self>(&s).ok())
        {
            saved.root = root;
            saved.normalize();
            saved
        } else {
            defaults.root = root;
            defaults.shells = vec![defaults.default_shell.clone()];
            defaults.terminal_dirs.clear();
            defaults.explorer_dirs.clear();
            defaults.split_tabs = None;
            defaults.open_files.clear();
            defaults.active_terminal = 0;
            defaults.active_document = 0;
            defaults
        }
    }
    pub fn save(&self) -> anyhow::Result<()> {
        std::fs::create_dir_all(data_dir())?;
        let dir = project_dir(&self.root);
        std::fs::create_dir_all(&dir)?;
        atomic_write(
            &dir.join("workspace.toml"),
            toml::to_string_pretty(self)?.as_bytes(),
        )?;
        atomic_write(
            &data_dir().join("session.toml"),
            toml::to_string_pretty(self)?.as_bytes(),
        )
    }
}
pub fn project_dir(root: &Path) -> PathBuf {
    // Stable FNV-1a; do not depend on randomized HashMap state across runs.
    let mut hash = 0xcbf29ce484222325u64;
    for b in root.to_string_lossy().to_lowercase().bytes() {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    data_dir().join("workspaces").join(format!("{hash:016x}"))
}
pub fn atomic_write(path: &Path, bytes: &[u8]) -> anyhow::Result<()> {
    use std::io::Write;
    let temp = path.with_file_name(format!(
        ".{}.nova-{}.tmp",
        path.file_name().unwrap_or_default().to_string_lossy(),
        std::process::id()
    ));
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)?;
    if let Err(e) = (|| -> std::io::Result<()> {
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&temp, path)
    })() {
        let _ = std::fs::remove_file(&temp);
        return Err(e.into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_workspace_keeps_its_sessions_with_luna() {
        let mut s:Settings=toml::from_str("shells=['CMD','Git Bash']\nsplit_tabs=[1,0]\nfont_size=16.0\nexplorer_dirs=['','repo']\n").unwrap();
        assert_eq!(s.theme, "Luna");
        assert_eq!(s.font_size, 16.);
        s.theme = "Bosque".into();
        s.art = Some(false);
        s.density = Some(crate::palette::Density::Compact);
        let back: Settings = toml::from_str(&toml::to_string(&s).unwrap()).unwrap();
        assert_eq!(back.theme, "Bosque");
        assert_eq!(back.art, Some(false));
        assert_eq!(back.density, s.density);
        assert_eq!(back.shells, s.shells);
        assert_eq!(back.split_tabs, Some([1, 0]));
        assert_eq!(back.explorer_dirs, s.explorer_dirs);
    }
    #[test]
    fn configuration_roundtrip_and_limits() {
        let mut s = Settings {
            root: PathBuf::from("D:\\programación\\项目"),
            shells: vec!["PowerShell 7".into(), "CMD".into()],
            explorer_dirs: vec![PathBuf::new(), PathBuf::from("D:\\other-project")],
            split_tabs: Some([1, 0]),
            font_size: f32::NAN,
            fps: 0,
            ..Default::default()
        };
        s.normalize();
        assert_eq!(s.font_size, 14.0);
        assert_eq!(s.fps, 5);
        let saved = toml::to_string(&s).unwrap();
        let back: Settings = toml::from_str(&saved).unwrap();
        assert_eq!(back.root, s.root);
        assert_eq!(back.shells, s.shells);
        assert_eq!(back.explorer_dirs, s.explorer_dirs);
        assert_eq!(back.split_tabs, s.split_tabs);
        assert_eq!(project_dir(&s.root), project_dir(&back.root));
    }
}
