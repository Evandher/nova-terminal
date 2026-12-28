//! Portable v1 themes. The PTY threads never read UI state.
use anyhow::{Context, Result, ensure};
use egui::Color32;
use serde::{Deserialize, Serialize};
use std::{
    cell::Cell,
    io::{Read, Write},
    path::Path,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Base {
    Luna,
    Bosque,
    Alba,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Density {
    Compact,
    #[default]
    Normal,
    Airy,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cursor {
    #[default]
    Block,
    Bar,
    Underline,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hex(pub [u8; 3]);
impl Hex {
    pub fn color(self) -> Color32 {
        Color32::from_rgb(self.0[0], self.0[1], self.0[2])
    }
    pub fn code(self) -> String {
        let [r, g, b] = self.0;
        format!("#{r:02x}{g:02x}{b:02x}")
    }
}
impl Serialize for Hex {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.code())
    }
}
impl<'de> Deserialize<'de> for Hex {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        if s.len() != 7 || !s.starts_with('#') || !s[1..].bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(serde::de::Error::custom("Expected #RRGGBB"));
        }
        let [_, r, g, b] = u32::from_str_radix(&s[1..], 16)
            .map_err(serde::de::Error::custom)?
            .to_be_bytes();
        Ok(Self([r, g, b]))
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Colors {
    pub bg: Hex,
    pub panel: Hex,
    pub chrome: Hex,
    pub line: Hex,
    pub text: Hex,
    pub muted: Hex,
    pub accent: Hex,
    pub green: Hex,
    pub orange: Hex,
    pub blue: Hex,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Theme {
    pub version: u8,
    pub base: Base,
    pub density: Density,
    pub art: bool,
    pub colors: Colors,
}
pub const BUILTINS: [(&str, &str); 3] = [
    ("Luna", include_str!("../docs/themes/luna.toml")),
    ("Bosque", include_str!("../docs/themes/bosque.toml")),
    ("Alba", include_str!("../docs/themes/alba.toml")),
];
impl Theme {
    pub fn parse(s: &str) -> Result<Self> {
        ensure!(s.len() <= 16384, "Theme exceeds 16 KiB");
        let t: Self = toml::from_str(s.trim_start_matches('\u{feff}'))?;
        ensure!(t.version == 1, "Unsupported theme version");
        ensure!(
            t.colors.bg != t.colors.text
                && t.colors.panel != t.colors.text
                && t.colors.accent != t.colors.bg,
            "Text or accent matches its background"
        );
        Ok(t)
    }
    pub fn read(path: &Path) -> Result<Self> {
        ensure!(path.is_file(), "Select a TOML file");
        let mut s = String::new();
        std::fs::File::open(path)?
            .take(16385)
            .read_to_string(&mut s)?;
        Self::parse(&s)
    }
    pub fn builtin(i: usize) -> Self {
        Self::parse(BUILTINS[i].1).expect("tested built-in theme")
    }
    pub fn resolve(name: &str) -> Result<Self> {
        if let Some((i, _)) = BUILTINS.iter().enumerate().find(|(_, v)| v.0 == name) {
            return Ok(Self::builtin(i));
        }
        check_name(name)?;
        Self::read(&directory().join(format!("{name}.toml")))
            .with_context(|| format!("Theme {name}"))
    }
    pub fn save_new(self, dir: &Path, name: &str) -> Result<()> {
        check_name(name)?;
        let body = toml::to_string_pretty(&self)?;
        Self::parse(&body)?;
        std::fs::create_dir_all(dir)?;
        let path = dir.join(format!("{name}.toml"));
        let mut f = std::fs::File::create_new(path).context("Choose an unused theme name")?;
        f.write_all(body.as_bytes())?;
        f.sync_all()?;
        Ok(())
    }
}
fn check_name(name: &str) -> Result<()> {
    ensure!(
        !name.is_empty()
            && name.len() <= 64
            && name.trim() == name
            && name
                .chars()
                .all(|c| c.is_alphanumeric() || " -_".contains(c))
            && !BUILTINS.iter().any(|(s, _)| name.eq_ignore_ascii_case(s)),
        "Use a unique name with letters, numbers, spaces, - or _"
    );
    let upper = name.to_uppercase();
    ensure!(
        !matches!(upper.as_str(), "CON" | "AUX" | "PRN" | "NUL")
            && !(upper.chars().count() == 4
                && (upper.starts_with("COM") || upper.starts_with("LPT"))
                && upper.chars().last().is_some_and(char::is_numeric)),
        "Reserved Windows filename"
    );
    Ok(())
}
pub fn directory() -> std::path::PathBuf {
    crate::state::data_dir().join("themes")
}
pub fn names() -> Result<Vec<String>> {
    let dir = directory();
    if !dir.try_exists()? {
        return Ok(vec![]);
    }
    let mut names = vec![];
    for e in std::fs::read_dir(dir)? {
        let e = e?;
        if !e.file_type()?.is_file() {
            continue;
        }
        if let Some(name) = e.file_name().to_str().and_then(|v| v.strip_suffix(".toml"))
            && check_name(name).is_ok()
        {
            names.push(name.to_owned());
        }
    }
    names.sort();
    Ok(names)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Palette {
    pub bg: Color32,
    pub side: Color32,
    pub bar: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub green: Color32,
    pub amber: Color32,
    pub blue: Color32,
    pub raised: Color32,
    pub hover: Color32,
    pub select: Color32,
    pub red: Color32,
    pub base: Base,
    pub light: bool,
    pub density: Density,
}
pub fn mix(a: Color32, b: Color32, p: u16) -> Color32 {
    let channel = |x: u8, y: u8| ((x as u16 * (100 - p) + y as u16 * p) / 100) as u8;
    Color32::from_rgb(
        channel(a.r(), b.r()),
        channel(a.g(), b.g()),
        channel(a.b(), b.b()),
    )
}
impl From<Theme> for Palette {
    fn from(t: Theme) -> Self {
        let c = t.colors;
        let (side, text, accent, bg) = (
            c.panel.color(),
            c.text.color(),
            c.accent.color(),
            c.bg.color(),
        );
        let light = bg.intensity() > 0.5;
        Self {
            bg,
            side,
            text,
            accent,
            light,
            bar: c.chrome.color(),
            border: c.line.color(),
            muted: c.muted.color(),
            green: c.green.color(),
            amber: c.orange.color(),
            blue: c.blue.color(),
            raised: mix(side, text, 5),
            hover: mix(side, text, 8),
            select: mix(side, accent, 16),
            red: if light {
                Color32::from_rgb(185, 67, 72)
            } else {
                Color32::from_rgb(239, 136, 150)
            },
            base: t.base,
            density: t.density,
        }
    }
}
impl Palette {
    pub fn row(self) -> f32 {
        match self.density {
            Density::Compact => 24.,
            Density::Normal => 27.,
            Density::Airy => 30.,
        }
    }
    pub fn tab(self) -> f32 {
        self.row() * 2. - 9.
    }
}
thread_local! {static CURRENT:Cell<Palette>=Cell::new(Theme::builtin(0).into());}
#[inline]
pub fn p() -> Palette {
    CURRENT.with(Cell::get)
}
pub fn apply(t: Theme, ctx: &egui::Context) {
    CURRENT.with(|c| c.set(t.into()));
    crate::theme::install(ctx);
    ctx.request_repaint();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prototypes_roundtrip() {
        for (name, _) in BUILTINS {
            let t = Theme::resolve(name).unwrap();
            assert_eq!(Theme::parse(&toml::to_string(&t).unwrap()).unwrap(), t);
            assert_eq!(Palette::from(t).light, name == "Alba");
        }
    }
    #[test]
    fn malformed_themes_are_rejected() {
        let s = BUILTINS[0].1;
        for bad in [
            s.replace("#101117", "#0101gh"),
            s.replace("#101117", "#€123"),
            s.replace("version = 1", "version = 2"),
            s.repeat(90),
            format!("{s}\nscript = 'no'"),
        ] {
            assert!(Theme::parse(&bad).is_err());
        }
        for bad in [
            "../test",
            "a:b",
            "Luna",
            "NUL",
            "COM1",
            "",
            "a\\b",
            "file.toml",
        ] {
            assert!(check_name(bad).is_err())
        }
    }
    #[test]
    fn never_overwrite_a_theme() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(format!("theme-test-{}", std::process::id()));
        let t = Theme::builtin(2);
        t.save_new(&dir, "Café").unwrap();
        assert!(Theme::builtin(0).save_new(&dir, "Café").is_err());
        let file = dir.join("Café.toml");
        assert_eq!(Theme::read(&file).unwrap(), t);
        std::fs::remove_file(file).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
}
