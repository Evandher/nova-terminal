use anyhow::{Result, bail};
use std::path::{Path, PathBuf};

pub const MAX_FILE: u64 = 4 * 1024 * 1024;
pub struct Document {
    pub path: PathBuf,
    pub text: String,
    base: Vec<u8>,
    pub conflict: bool,
    pub preview: u8,
    pub revision: u64,
    pub highlight: Option<(u64, std::sync::Arc<egui::Galley>)>,
    pub markdown: crate::markdown::Preview,
}
fn read(path: &Path) -> Result<Vec<u8>> {
    if std::fs::metadata(path)?.len() > MAX_FILE {
        bail!("File exceeds 4 MiB editor limit");
    }
    use std::io::Read;
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take(MAX_FILE + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_FILE {
        bail!("File exceeds 4 MiB editor limit");
    }
    if bytes.contains(&0) {
        bail!("Binary files are not supported");
    }
    Ok(bytes)
}
impl Document {
    pub fn open(path: &Path) -> Result<Self> {
        let base = read(path)?;
        let text = String::from_utf8(base.clone())?;
        Ok(Self {
            path: path.to_owned(),
            text,
            base,
            conflict: false,
            preview: 0,
            revision: 0,
            highlight: None,
            markdown: Default::default(),
        })
    }
    pub fn dirty(&self) -> bool {
        self.text.as_bytes() != self.base
    }
    pub fn refresh(&mut self) -> Result<()> {
        let bytes = match read(&self.path) {
            Ok(b) => b,
            Err(e) => {
                self.conflict = true;
                return Err(e);
            }
        };
        if bytes != self.base {
            if self.dirty() {
                self.conflict = true;
            } else {
                self.text = String::from_utf8(bytes.clone())?;
                self.base = bytes;
                self.revision += 1;
                self.conflict = false;
            }
        }
        Ok(())
    }
    pub fn reload(&mut self) -> Result<()> {
        *self = Self::open(&self.path)?;
        Ok(())
    }
    pub fn save(&mut self) -> Result<()> {
        if std::fs::read(&self.path).ok().as_deref() != Some(self.base.as_slice()) {
            self.conflict = true;
            bail!("External change detected. Reload or save a recovery copy; original preserved.");
        }
        crate::state::atomic_write(&self.path, self.text.as_bytes())?;
        self.base = self.text.as_bytes().to_vec();
        self.conflict = false;
        Ok(())
    }
    pub fn recovery(&self) -> Result<PathBuf> {
        let p = self.path.with_file_name(format!(
            "{}.nova-recovery-{}.txt",
            self.path.file_name().unwrap_or_default().to_string_lossy(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_nanos()
        ));
        crate::state::atomic_write(&p, self.text.as_bytes())?;
        Ok(p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn external_changes_never_overwrite_dirty_text() {
        let p = std::env::temp_dir().join(format!("nova-conflict-{}.txt", std::process::id()));
        std::fs::write(&p, "original").unwrap();
        let mut doc = Document::open(&p).unwrap();
        doc.text = "local".into();
        std::fs::write(&p, "agent").unwrap();
        doc.refresh().unwrap();
        assert!(doc.conflict);
        assert!(doc.save().is_err());
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "agent");
        assert_eq!(doc.text, "local");
        doc.reload().unwrap();
        doc.text = "saved".into();
        doc.save().unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "saved");
        std::fs::remove_file(p).unwrap();
    }
    #[test]
    fn clean_document_follows_agent() {
        let p = std::env::temp_dir().join(format!("nova-refresh-{}.txt", std::process::id()));
        std::fs::write(&p, "a").unwrap();
        let mut d = Document::open(&p).unwrap();
        std::fs::write(&p, "b").unwrap();
        d.refresh().unwrap();
        assert_eq!(d.text, "b");
        std::fs::remove_file(p).unwrap();
    }
    #[test]
    fn native_watcher_detects_external_edit() {
        use notify::Watcher;
        let dir = std::env::temp_dir().join(format!("nova-watch-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("agent.txt");
        std::fs::write(&p, "before").unwrap();
        let mut doc = Document::open(&p).unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        let mut watcher = notify::recommended_watcher(move |e: notify::Result<notify::Event>| {
            let _ = tx.send(e);
        })
        .unwrap();
        watcher
            .watch(&dir, notify::RecursiveMode::NonRecursive)
            .unwrap();
        std::fs::write(&p, "agent edit").unwrap();
        rx.recv_timeout(std::time::Duration::from_secs(5))
            .unwrap()
            .unwrap();
        doc.refresh().unwrap();
        assert_eq!(doc.text, "agent edit");
        drop(watcher);
        std::fs::remove_file(p).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
}
