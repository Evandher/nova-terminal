use crate::{
    palette::{self, BUILTINS, Base, Cursor, Density, Theme, p},
    state::Settings,
    theme::{self, Icon},
};
use egui::{Align2, FontId, Rect, RichText, Sense, Stroke, Ui, vec2};
use std::path::Path;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    General,
    Appearance,
    Terminal,
    Editor,
    Performance,
    Keys,
    Creator,
}
use Page::*;
const PAGES: [(Page, Icon, &str); 6] = [
    (General, Icon::Settings, "General"),
    (Appearance, Icon::Palette, "Apariencia"),
    (Terminal, Icon::Terminal, "Terminal"),
    (Editor, Icon::Code, "Editor"),
    (Performance, Icon::Cpu, "Rendimiento"),
    (Keys, Icon::Keyboard, "Atajos"),
];
pub struct Appearance {
    pub page: Page,
    current: Theme,
    draft: Theme,
    name: String,
    path: String,
    custom: Vec<String>,
    message: String,
    pub landscape: crate::landscape::Landscape,
}
impl Appearance {
    pub fn load(s: &Settings, ctx: &egui::Context, status: &mut String) -> Self {
        let mut current = Theme::resolve(&s.theme).unwrap_or_else(|e| {
            status.push_str(&format!(" {e:#} · Using Luna"));
            Theme::builtin(0)
        });
        current.density = s.density.unwrap_or(current.density);
        current.art = s.art.unwrap_or(current.art);
        palette::apply(current, ctx);
        let mut out = Self {
            current,
            draft: current,
            page: Appearance,
            name: String::new(),
            path: String::new(),
            custom: vec![],
            message: String::new(),
            landscape: Default::default(),
        };
        out.refresh();
        out
    }
    pub fn art(&self) -> bool {
        self.current.art
    }
    fn refresh(&mut self) {
        match palette::names() {
            Ok(list) => self.custom = list,
            Err(e) => self.message = e.to_string(),
        }
    }
    pub fn choose(
        &mut self,
        name: &str,
        s: &mut Settings,
        ctx: &egui::Context,
        status: &mut String,
    ) {
        match Theme::resolve(name) {
            Ok(t) => {
                s.theme = name.into();
                s.art = None;
                s.density = None;
                self.current = t;
                self.page = Appearance;
                self.message.clear();
                palette::apply(t, ctx)
            }
            Err(e) => *status = format!("Theme: {e:#}"),
        }
    }
    pub fn quick(&mut self, ui: &mut Ui, s: &mut Settings, open: &mut bool, status: &mut String) {
        let mut pick = None;
        let menu = ui
            .menu_button(
                RichText::new(format!(
                    "       {}       ",
                    s.theme.chars().take(18).collect::<String>()
                ))
                .color(p().accent)
                .size(13.),
                |ui| {
                    ui.set_min_width(215.);
                    ui.small("DISEÑOS DE NOVA");
                    for (i, (name, _)) in BUILTINS.iter().enumerate() {
                        let c = Theme::builtin(i).colors;
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(vec2(21., 21.), Sense::hover());
                            ui.painter().rect_filled(r, 5., c.bg.color());
                            ui.painter().circle_filled(r.center(), 5., c.accent.color());
                            if ui.selectable_label(s.theme == *name, *name).clicked() {
                                pick = Some(name.to_string());
                                ui.close();
                            }
                        });
                    }
                    if !self.custom.is_empty() {
                        ui.separator();
                        egui::ScrollArea::vertical()
                            .max_height(162.)
                            .show(ui, |ui| {
                                for name in &self.custom {
                                    if ui.selectable_label(s.theme == *name, name).clicked() {
                                        pick = Some(name.clone());
                                        ui.close();
                                    }
                                }
                            });
                    }
                    ui.separator();
                    if ui.button("Apariencia y temas").clicked() {
                        self.page = Appearance;
                        *open = true;
                        ui.close();
                    }
                    if ui.button("+  Crear mi tema").clicked() {
                        self.create();
                        *open = true;
                        ui.close();
                    }
                },
            )
            .response
            .on_hover_text("Cambiar diseño");
        let r = menu.rect;
        theme::paint_icon(
            ui.painter(),
            Rect::from_center_size(r.left_center() + vec2(13., 0.), vec2(16., 16.)),
            Icon::Palette,
            p().accent,
        );
        theme::chevron(ui.painter(), r.right_center() - vec2(11., 0.));
        if let Some(name) = pick {
            self.choose(&name, s, ui.ctx(), status)
        }
    }
    pub fn create(&mut self) {
        self.page = Creator;
        self.draft = self.current;
        self.name.clear();
        self.message.clear();
    }
    pub fn preferences(
        &mut self,
        ui: &mut Ui,
        s: &mut Settings,
        open: &mut bool,
        status: &mut String,
    ) {
        egui::Panel::left("settings-nav")
            .exact_size(192.)
            .resizable(false)
            .frame(theme::frame(p().side, 13))
            .show_inside(ui, |ui| {
                ui.add_space(6.);
                ui.heading("Configuración");
                ui.add_space(12.);
                for (page, ic, title) in PAGES {
                    let active = self.page == page || (page == Appearance && self.page == Creator);
                    let (r, res) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 36.), Sense::click());
                    if active || res.hovered() {
                        ui.painter().rect_filled(
                            r,
                            7.,
                            if active { p().select } else { p().hover },
                        );
                    }
                    let c = if active { p().accent } else { p().text };
                    theme::paint_icon(
                        ui.painter(),
                        Rect::from_center_size(r.left_center() + vec2(18., 0.), vec2(18., 18.)),
                        ic,
                        c,
                    );
                    ui.painter().text(
                        r.left_center() + vec2(36., 0.),
                        Align2::LEFT_CENTER,
                        title,
                        FontId::proportional(13.5),
                        c,
                    );
                    if res.clicked() {
                        self.page = page;
                    }
                }
                ui.separator();
                if ui.button("Volver a terminal    Esc").clicked() {
                    *open = false;
                }
            });
        egui::CentralPanel::default()
            .frame(theme::frame(p().bg, 20))
            .show_inside(ui, |ui| {
                egui::ScrollArea::both()
                    .id_salt(("settings", self.page as u8))
                    .show(ui, |ui| {
                        let w = ui.available_width().clamp(430., 844.);
                        let margin = ((ui.available_width() - w) / 2.).max(0.);
                        ui.horizontal_top(|ui| {
                            ui.add_space(margin);
                            ui.vertical(|ui| {
                                ui.set_width(w - 10.);
                                let title = PAGES
                                    .iter()
                                    .find(|t| t.0 == self.page)
                                    .map_or("Crear un tema", |t| t.2);
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(title).size(24.).strong());
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if theme::icon_button(
                                                ui,
                                                Icon::Close,
                                                false,
                                                "Volver · Esc",
                                            )
                                            .clicked()
                                            {
                                                *open = false;
                                            }
                                            if self.page == Appearance
                                                && primary(ui, "+  Crear tema")
                                            {
                                                self.create();
                                            }
                                        },
                                    );
                                });
                                ui.add_space(5.);
                                self.section(ui, s, status);
                                ui.add_space(8.);
                                if !self.message.is_empty() {
                                    ui.colored_label(p().amber, &self.message);
                                }
                            });
                        });
                    });
            });
    }
    fn section(&mut self, ui: &mut Ui, s: &mut Settings, status: &mut String) {
        match self.page {
            Appearance => self.gallery(ui, s, status),
            Creator => self.creator(ui, s, status),
            General => {
                ui.label(RichText::new(s.root.display().to_string()).color(p().muted));
                heading(ui, "Espacio de trabajo");
                option(ui, "Shell para pestañas nuevas", |ui| {
                    egui::ComboBox::from_id_salt("shell")
                        .selected_text(&s.default_shell)
                        .show_ui(ui, |ui| {
                            for name in crate::platform::SHELLS {
                                ui.selectable_value(&mut s.default_shell, name.to_string(), *name);
                            }
                        });
                });
                option(ui, "Explorador de archivos", |ui| {
                    switch(ui, &mut s.explorer)
                });
                option(ui, "Panel de documentos", |ui| switch(ui, &mut s.editor));
                ui.small(
                    "Las sesiones, carpetas, documentos y preferencias se restauran por proyecto.",
                );
            }
            Terminal => {
                sample(ui, self.current, s.font_size);
                heading(ui, "Tipografía y cursor");
                option(ui, "Tamaño de letra", |ui| {
                    ui.add(
                        egui::Slider::new(&mut s.font_size, 10.0..=28.0)
                            .step_by(1.)
                            .suffix(" px"),
                    );
                });
                option(ui, "Cursor", |ui| {
                    for (c, label) in [
                        (Cursor::Underline, "Línea"),
                        (Cursor::Bar, "Barra"),
                        (Cursor::Block, "Bloque"),
                    ] {
                        ui.selectable_value(&mut s.cursor, c, label);
                    }
                });
                heading(ui, "Fuente monoespaciada · requiere reiniciar");
                ui.add(
                    egui::TextEdit::singleline(&mut s.font_path)
                        .desired_width(f32::INFINITY)
                        .hint_text("Ruta al archivo .ttf"),
                );
            }
            Editor => {
                sample(ui, self.current, s.font_size);
                heading(ui, "Documentos");
                option(ui, "Ajustar líneas", |ui| switch(ui, &mut s.wrap));
                option(ui, "Markdown al abrir", |ui| {
                    for (i, label) in [(2, "Dividida"), (1, "Vista previa"), (0, "Editar")] {
                        ui.selectable_value(&mut s.markdown_mode, i, label);
                    }
                });
                ui.small("Si un archivo con cambios locales se modifica en disco, Nova te pedirá revisar el conflicto.");
            }
            Performance => {
                heading(ui, "Renderizado");
                option(ui, "Modo VM", |ui| switch(ui, &mut s.vm_mode));
                option(ui, "Límite en modo VM", |ui| {
                    ui.add_enabled(
                        s.vm_mode,
                        egui::Slider::new(&mut s.fps, 5..=60).suffix(" FPS"),
                    );
                });
                ui.small("Renderizado por software bajo demanda. El límite se aplica durante la actividad.");
                heading(ui, "Memoria");
                option(ui, "Líneas por terminal nueva", |ui| {
                    ui.add(egui::Slider::new(&mut s.scrollback, 100..=100_000).logarithmic(true));
                });
            }
            Keys => {
                heading(ui, "Navegación y edición");
                for (name, key) in [
                    ("Paleta de comandos", "Ctrl + K"),
                    ("Nueva terminal", "Ctrl + Mayús + T"),
                    ("Guardar documento", "Ctrl + S"),
                    ("Copiar selección", "Ctrl + Mayús + C"),
                    ("Pegar", "Ctrl + V"),
                    ("Seleccionar en una TUI", "Mayús + arrastrar"),
                    ("Cerrar preferencias", "Esc"),
                ] {
                    option(ui, name, |ui| {
                        ui.label(RichText::new(key).monospace().color(p().accent));
                    });
                }
            }
        }
    }
    fn gallery(&mut self, ui: &mut Ui, s: &mut Settings, status: &mut String) {
        ui.label(RichText::new("Elige un diseño para este espacio de trabajo.").color(p().muted));
        ui.add_space(8.);
        let mut selected = None;
        ui.columns(3, |cols| {
            for (i, col) in cols.iter_mut().enumerate() {
                let name = BUILTINS[i].0;
                if card(col, name, Theme::builtin(i), s.theme == name) {
                    selected = Some(name.to_owned());
                }
            }
        });
        heading(ui, "Interfaz");
        let before = self.current;
        option(ui, "Densidad", |ui| {
            for (v, l) in [
                (Density::Airy, "Amplia"),
                (Density::Normal, "Normal"),
                (Density::Compact, "Compacta"),
            ] {
                ui.selectable_value(&mut self.current.density, v, l);
            }
        });
        option(ui, "Ilustración de inicio", |ui| {
            switch(ui, &mut self.current.art)
        });
        if before != self.current {
            s.art = Some(self.current.art);
            s.density = Some(self.current.density);
            palette::apply(self.current, ui.ctx());
        }
        heading(ui, "Temas de la comunidad");
        ui.horizontal_wrapped(|ui| {
            if ui.button("Importar TOML").clicked() {
                self.create();
            }
            if ui
                .button("Copiar TOML")
                .on_hover_text("Exportar tema al portapapeles")
                .clicked()
            {
                match toml::to_string_pretty(&self.current) {
                    Ok(text) => {
                        ui.ctx().copy_text(text);
                        self.message = "TOML copiado".into()
                    }
                    Err(e) => self.message = e.to_string(),
                }
            }
            if ui.button("Actualizar lista").clicked() {
                self.message.clear();
                self.refresh();
            }
            for name in &self.custom {
                if ui.selectable_label(s.theme == *name, name).clicked() {
                    selected = Some(name.clone())
                }
            }
        });
        ui.small(palette::directory().display().to_string());
        if let Some(name) = selected {
            self.choose(&name, s, ui.ctx(), status);
        }
    }
    fn creator(&mut self, ui: &mut Ui, s: &mut Settings, status: &mut String) {
        ui.label("Parte del diseño actual o importa un archivo TOML local.");
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.path)
                    .desired_width(ui.available_width() - 120.)
                    .hint_text("Ruta completa al tema .toml"),
            );
            if ui.button("Importar").clicked() {
                let path = Path::new(self.path.trim().trim_matches('"'));
                match Theme::read(path) {
                    Ok(t) => {
                        self.draft = t;
                        self.name = path
                            .file_stem()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .to_string();
                        self.message.clear();
                    }
                    Err(e) => self.message = format!("{e:#}"),
                }
            }
        });
        sample(ui, self.draft, 14.);
        let c = &mut self.draft.colors;
        ui.columns(2, |cols| {
            for (i, (label, hex)) in [
                ("Terminal", &mut c.bg),
                ("Paneles", &mut c.panel),
                ("Barras", &mut c.chrome),
                ("Separadores", &mut c.line),
                ("Texto", &mut c.text),
                ("Secundario", &mut c.muted),
                ("Acento", &mut c.accent),
                ("Éxito", &mut c.green),
                ("Avisos", &mut c.orange),
                ("Información", &mut c.blue),
            ]
            .into_iter()
            .enumerate()
            {
                theme::frame(p().side, 9)
                    .corner_radius(7)
                    .show(&mut cols[i % 2], |ui| {
                        ui.horizontal(|ui| {
                            ui.color_edit_button_srgb(&mut hex.0);
                            ui.label(label);
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.monospace(hex.code());
                                },
                            );
                        });
                    });
            }
        });
        ui.add_space(10.);
        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.name)
                    .hint_text("Nombre único")
                    .desired_width(175.),
            );
            if primary(ui, "Guardar y aplicar") {
                match self.draft.save_new(&palette::directory(), self.name.trim()) {
                    Ok(()) => {
                        self.refresh();
                        let name = std::mem::take(&mut self.name);
                        self.choose(name.trim(), s, ui.ctx(), status);
                    }
                    Err(e) => self.message = format!("{e:#}"),
                }
            }
            if ui.button("Restablecer").clicked() {
                self.draft = self.current;
            }
            if ui.button("Cancelar").clicked() {
                self.page = Appearance;
                self.message.clear();
            }
        });
    }
}
fn sample(ui: &mut Ui, t: Theme, size: f32) {
    let c = t.colors;
    theme::frame(c.bg.color(), 16)
        .stroke(Stroke::new(1.0_f32, c.line.color()))
        .corner_radius(9)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                for (text, color) in [
                    ("nova-terminal", c.accent),
                    ("main", c.green),
                    (">", c.accent),
                    ("cargo build", c.text),
                ] {
                    ui.label(
                        RichText::new(text)
                            .monospace()
                            .size(size)
                            .color(color.color()),
                    );
                }
            });
            ui.label(
                RichText::new("Finished  release")
                    .monospace()
                    .size(size)
                    .color(c.green.color()),
            );
        });
}
fn card(ui: &mut Ui, name: &str, t: Theme, selected: bool) -> bool {
    let (r, res) = ui.allocate_exact_size(vec2(ui.available_width(), 144.), Sense::click());
    let paint = ui.painter();
    let c = t.colors;
    paint.rect_filled(r, 10., p().side);
    paint.rect_stroke(
        r,
        10.,
        Stroke::new(
            if selected { 2.0_f32 } else { 1.0_f32 },
            if selected || res.hovered() {
                p().accent
            } else {
                p().border
            },
        ),
        egui::StrokeKind::Inside,
    );
    let area = Rect::from_min_size(r.min + vec2(7., 7.), vec2(r.width() - 14., 98.));
    paint.rect_filled(area, 5., c.bg.color());
    let rect = |x: f32, y: f32, w: f32, h: f32| {
        Rect::from_min_size(
            area.min + vec2(x * area.width(), y),
            vec2(w * area.width(), h),
        )
    };
    paint.rect_filled(rect(0., 0., 1., 13.), 3., c.chrome.color());
    paint.rect_filled(rect(0., 13., 0.24, 85.), 0., c.panel.color());
    for i in 0..8 {
        paint.rect_filled(
            rect(0.03, 23. + 8. * i as f32, 0.17, 2.),
            1.,
            if i == 2 {
                c.accent.color()
            } else {
                c.muted.color()
            },
        );
    }
    let y = if t.base == Base::Alba { 22. } else { 15. };
    paint.rect_filled(
        rect(0.28, y, 0.22, 25. - y),
        if t.base == Base::Bosque { 4. } else { 0. },
        c.accent.color(),
    );
    for (i, (w, color)) in [
        (0.37, c.accent),
        (0.52, c.text),
        (0.23, c.green),
        (0.42, c.muted),
    ]
    .into_iter()
    .enumerate()
    {
        paint.rect_filled(rect(0.28, 36. + 8. * i as f32, w, 3.), 1., color.color());
    }
    paint.rect_stroke(
        rect(0.28, 74., 0.66, 13.),
        3.,
        Stroke::new(1.0_f32, c.accent.color()),
        egui::StrokeKind::Inside,
    );
    paint.text(
        r.left_bottom() + vec2(13., -20.),
        Align2::LEFT_CENTER,
        name,
        FontId::proportional(14.),
        p().text,
    );
    if selected {
        paint.circle_filled(r.right_bottom() + vec2(-17., -19.), 4., p().accent);
    }
    res.on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}
fn heading(ui: &mut Ui, label: &str) {
    ui.add_space(11.);
    ui.label(RichText::new(label).strong().size(15.));
}
fn option(ui: &mut Ui, label: &str, control: impl FnOnce(&mut Ui)) {
    theme::frame(p().side, 10)
        .corner_radius(8)
        .stroke(Stroke::new(1.0_f32, p().border))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(label);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), control);
            });
        });
}
pub fn primary(ui: &mut Ui, label: &str) -> bool {
    ui.add(
        egui::Button::new(RichText::new(label).color(p().bg).strong())
            .fill(p().accent)
            .min_size(vec2(0., 32.)),
    )
    .clicked()
}
fn switch(ui: &mut Ui, value: &mut bool) {
    let (r, res) = ui.allocate_exact_size(vec2(36., 20.), Sense::click());
    if res.clicked() {
        *value = !*value;
    }
    ui.painter()
        .rect_filled(r, 10., if *value { p().accent } else { p().muted });
    ui.painter().circle_filled(
        r.center() + vec2(if *value { 8. } else { -8. }, 0.),
        7.,
        p().bg,
    );
    res.on_hover_cursor(egui::CursorIcon::PointingHand);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_settings_render_in_every_theme() {
        let ctx = egui::Context::default();
        let mut settings = Settings::default();
        let mut status = String::new();
        let mut appearance = Appearance::load(&settings, &ctx, &mut status);
        for (name, _) in BUILTINS {
            appearance.choose(name, &mut settings, &ctx, &mut status);
            assert_eq!(settings.theme, name);
            assert_eq!(
                crate::terminal::indexed(0),
                appearance.current.colors.bg.color()
            );
            for page in PAGES.map(|entry| entry.0).into_iter().chain([Creator]) {
                appearance.page = page;
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(1050., 690.))),
                    ..Default::default()
                };
                let output = ctx.run_ui(input, |ui| {
                    appearance.preferences(ui, &mut settings, &mut true, &mut status);
                });
                assert!(!output.shapes.is_empty());
            }
        }
        let old = p();
        appearance.choose("../bad", &mut settings, &ctx, &mut status);
        assert_eq!(p(), old);
        assert_eq!(settings.theme, "Alba");
        assert!(!status.is_empty());
    }
}
