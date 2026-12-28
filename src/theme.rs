//! Small, opaque, event-driven visual system. No extra font assets, decoders or icon crates.
use crate::palette::{Base, p as colors};
use egui::{Color32, FontId, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2};

#[derive(Clone, Copy)]
pub enum Icon {
    Palette,
    Cpu,
    Keyboard,
    PowerShell,
    Rust,
    Blocks,
    Link,
    Files,
    Folder,
    Terminal,
    Branch,
    Search,
    Library,
    History,
    Settings,
    Split,
    Plus,
    Close,
    Save,
    Play,
    Markdown,
    Code,
    Database,
    Script,
    File,
    Preview,
}

pub fn install(ctx: &egui::Context) {
    ctx.set_theme(if colors().light {
        egui::Theme::Light
    } else {
        egui::Theme::Dark
    });
    ctx.set_visuals(if colors().light {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    });
    ctx.global_style_mut(|s| {
        s.animation_time = 0.0;
        s.visuals.error_fg_color = colors().red;
        s.visuals.warn_fg_color = colors().amber;
        s.spacing.item_spacing = egui::vec2(7.0, 7.0);
        s.spacing.button_padding = egui::vec2(9.0, 5.0);
        s.spacing.interact_size.y = 28.0;
        s.spacing.window_margin = egui::Margin::same(16);
        s.spacing.menu_margin = egui::Margin::same(7);
        s.spacing.indent = 16.0;
        s.spacing.scroll.bar_width = 5.0;
        s.spacing.scroll.floating = false;
        s.spacing.scroll.foreground_color = false;
        s.visuals.text_cursor.blink = false;
        s.visuals.text_cursor.stroke = Stroke::new(1.5_f32, colors().accent);
        s.visuals.override_text_color = Some(colors().text);
        s.visuals.panel_fill = colors().bg;
        s.visuals.window_fill = colors().side;
        s.visuals.extreme_bg_color = colors().bg;
        s.visuals.faint_bg_color = colors().raised;
        s.visuals.window_stroke = Stroke::new(1.0_f32, colors().border);
        s.visuals.window_corner_radius = egui::CornerRadius::same(9);
        s.visuals.window_shadow = egui::epaint::Shadow::NONE;
        s.visuals.popup_shadow = egui::epaint::Shadow::NONE;
        s.visuals.selection.bg_fill = colors().select;
        s.visuals.selection.stroke = Stroke::new(1.0_f32, colors().accent);
        s.visuals.hyperlink_color = colors().accent;
        for w in [
            &mut s.visuals.widgets.inactive,
            &mut s.visuals.widgets.noninteractive,
        ] {
            w.bg_fill = colors().raised;
            w.weak_bg_fill = colors().bar;
            w.bg_stroke = Stroke::NONE;
            w.fg_stroke = Stroke::new(1.0_f32, colors().text);
            w.corner_radius = egui::CornerRadius::same(5);
        }
        s.visuals.widgets.hovered.bg_fill = colors().hover;
        s.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, colors().border);
        s.visuals.widgets.hovered.weak_bg_fill = colors().hover;
        s.visuals.widgets.hovered.bg_stroke = Stroke::NONE;
        s.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, colors().text);
        s.visuals.widgets.active.bg_fill = colors().select;
        s.visuals.widgets.active.weak_bg_fill = colors().select;
        s.visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, colors().accent);
        s.visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, colors().accent);
        s.text_styles
            .insert(egui::TextStyle::Body, FontId::proportional(13.0));
        s.text_styles
            .insert(egui::TextStyle::Button, FontId::proportional(12.5));
        s.text_styles
            .insert(egui::TextStyle::Small, FontId::proportional(11.0));
        s.text_styles
            .insert(egui::TextStyle::Heading, FontId::proportional(19.0));
        s.text_styles
            .insert(egui::TextStyle::Monospace, FontId::monospace(13.0));
    });
}

pub fn frame(fill: Color32, margin: i8) -> egui::Frame {
    egui::Frame::new()
        .fill(fill)
        .inner_margin(egui::Margin::same(margin))
}

pub fn paint_icon(p: &egui::Painter, rect: Rect, icon: Icon, color: Color32) {
    let r = Rect::from_center_size(
        rect.center(),
        Vec2::splat(rect.width().min(rect.height()).min(20.0)),
    );
    let xy = |x: f32, y: f32| r.min + egui::vec2(x, y) * r.width() / 20.0;
    let stroke = Stroke::new(1.35_f32, color);
    let line = |a: (f32, f32), b: (f32, f32)| {
        p.line_segment([xy(a.0, a.1), xy(b.0, b.1)], stroke);
    };
    let box_ = |a: (f32, f32), b: (f32, f32)| {
        p.rect_stroke(
            Rect::from_min_max(xy(a.0, a.1), xy(b.0, b.1)),
            2.0,
            stroke,
            egui::StrokeKind::Inside,
        );
    };
    match icon {
        Icon::PowerShell => {
            p.rect_filled(r.shrink2(egui::vec2(0., 2.)), 2., colors().blue);
            let stroke = Stroke::new(1.5_f32, colors().bg);
            for (a, b) in [
                ((6., 6.), (10., 10.)),
                ((10., 10.), (5., 14.)),
                ((11., 14.), (15., 14.)),
            ] {
                p.line_segment([xy(a.0, a.1), xy(b.0, b.1)], stroke);
            }
        }
        Icon::Palette => {
            p.circle_stroke(r.center(), r.width() * 0.42, stroke);
            for (x, y) in [(5., 10.), (8., 6.), (13., 6.), (14., 12.)] {
                p.circle_filled(xy(x, y), 1.35, color);
            }
        }
        Icon::Rust => {
            p.circle_stroke(r.center(), r.width() * 0.43, stroke);
            p.text(
                r.center(),
                egui::Align2::CENTER_CENTER,
                "R",
                FontId::monospace(r.width() * 0.73),
                color,
            );
        }
        Icon::Cpu => {
            box_((4., 4.), (16., 16.));
            box_((7., 7.), (13., 13.));
            for i in [7., 13.] {
                line((i, 2.), (i, 4.));
                line((i, 16.), (i, 18.));
                line((2., i), (4., i));
                line((16., i), (18., i));
            }
        }
        Icon::Keyboard => {
            box_((1., 4.), (19., 16.));
            for y in [7., 10.] {
                for x in [4., 8., 12., 16.] {
                    line((x, y), (x + 0.3, y));
                }
            }
            line((7., 13.), (13., 13.));
        }
        Icon::Blocks => {
            for y in [5., 10., 15.] {
                line((2., y), (10., y + 3.));
                line((10., y + 3.), (18., y));
            }
            line((2., 5.), (10., 2.));
            line((10., 2.), (18., 5.));
        }
        Icon::Link => {
            p.circle_stroke(xy(6., 14.), 4., stroke);
            p.circle_stroke(xy(14., 6.), 4., stroke);
            line((6., 14.), (14., 6.));
        }

        Icon::Terminal => {
            box_((2.0, 3.0), (18.0, 17.0));
            line((5.0, 7.0), (8.0, 10.0));
            line((8.0, 10.0), (5.0, 13.0));
            line((11.0, 13.0), (15.0, 13.0));
        }
        Icon::Files => {
            box_((6.0, 5.0), (17.0, 18.0));
            line((3.0, 14.0), (3.0, 2.0));
            line((3.0, 2.0), (13.0, 2.0));
        }
        Icon::Folder => {
            line((2.0, 6.0), (2.0, 16.0));
            line((2.0, 16.0), (18.0, 16.0));
            line((18.0, 16.0), (18.0, 6.0));
            line((18.0, 6.0), (10.0, 6.0));
            line((10.0, 6.0), (8.0, 4.0));
            line((8.0, 4.0), (2.0, 4.0));
            line((2.0, 4.0), (2.0, 6.0));
        }
        Icon::Branch => {
            for (x, y) in [(5.0, 4.0), (15.0, 5.0), (5.0, 16.0)] {
                p.circle_stroke(xy(x, y), 2.0, stroke);
            }
            line((5.0, 6.0), (5.0, 14.0));
            line((5.0, 11.0), (15.0, 9.0));
            line((15.0, 9.0), (15.0, 7.0));
        }
        Icon::Search => {
            p.circle_stroke(xy(8.0, 8.0), 5.0 * r.width() / 20.0, stroke);
            line((12.0, 12.0), (17.0, 17.0));
        }
        Icon::Library => {
            for x in [4.0, 9.0, 15.0] {
                line((x, 3.0), (x, 17.0));
            }
            line((3.0, 17.0), (17.0, 17.0));
        }
        Icon::History => {
            p.circle_stroke(xy(10.0, 10.0), 7.0 * r.width() / 20.0, stroke);
            line((10.0, 5.0), (10.0, 10.0));
            line((10.0, 10.0), (14.0, 12.0));
        }
        Icon::Settings => {
            p.circle_stroke(xy(10.0, 10.0), 3.0 * r.width() / 20.0, stroke);
            p.circle_stroke(xy(10.0, 10.0), 6.0 * r.width() / 20.0, stroke);
            for (a, b) in [
                ((10.0, 1.0), (10.0, 4.0)),
                ((10.0, 16.0), (10.0, 19.0)),
                ((1.0, 10.0), (4.0, 10.0)),
                ((16.0, 10.0), (19.0, 10.0)),
            ] {
                line(a, b);
            }
        }
        Icon::Split => {
            box_((2.0, 3.0), (18.0, 17.0));
            line((10.0, 3.0), (10.0, 17.0));
        }
        Icon::Plus => {
            line((10.0, 4.0), (10.0, 16.0));
            line((4.0, 10.0), (16.0, 10.0));
        }
        Icon::Close => {
            line((6.0, 6.0), (14.0, 14.0));
            line((14.0, 6.0), (6.0, 14.0));
        }
        Icon::Save => {
            box_((3.0, 3.0), (17.0, 17.0));
            box_((6.0, 3.0), (13.0, 8.0));
            line((6.0, 16.0), (6.0, 12.0));
            line((6.0, 12.0), (14.0, 12.0));
            line((14.0, 12.0), (14.0, 16.0));
        }
        Icon::Play => {
            line((6.0, 3.0), (16.0, 10.0));
            line((16.0, 10.0), (6.0, 17.0));
            line((6.0, 17.0), (6.0, 3.0));
        }
        Icon::Code | Icon::Script => {
            line((7.0, 5.0), (3.0, 10.0));
            line((3.0, 10.0), (7.0, 15.0));
            line((13.0, 5.0), (17.0, 10.0));
            line((17.0, 10.0), (13.0, 15.0));
            line((11.0, 3.0), (9.0, 17.0));
        }
        Icon::Markdown => {
            box_((1.0, 4.0), (19.0, 16.0));
            line((4.0, 13.0), (4.0, 7.0));
            line((4.0, 7.0), (7.0, 10.0));
            line((7.0, 10.0), (10.0, 7.0));
            line((10.0, 7.0), (10.0, 13.0));
            line((15.0, 7.0), (15.0, 13.0));
            line((13.0, 11.0), (15.0, 13.0));
            line((15.0, 13.0), (17.0, 11.0));
        }
        Icon::Database => {
            p.add(egui::epaint::EllipseShape::stroke(
                xy(10.0, 5.0),
                egui::vec2(7.0, 3.0) * r.width() / 20.0,
                stroke,
            ));
            line((3.0, 5.0), (3.0, 15.0));
            line((17.0, 5.0), (17.0, 15.0));
            line((3.0, 15.0), (10.0, 18.0));
            line((10.0, 18.0), (17.0, 15.0));
            line((3.0, 10.0), (10.0, 13.0));
            line((10.0, 13.0), (17.0, 10.0));
        }
        Icon::File => {
            box_((4.0, 2.0), (16.0, 18.0));
            line((7.0, 8.0), (13.0, 8.0));
            line((7.0, 12.0), (13.0, 12.0));
        }
        Icon::Preview => {
            box_((2.0, 4.0), (18.0, 16.0));
            line((10.0, 4.0), (10.0, 16.0));
        }
    }
}

pub fn icon_button(ui: &mut Ui, icon: Icon, selected: bool, tip: &str) -> Response {
    let (r, response) = ui.allocate_exact_size(egui::vec2(28.0, 28.0), Sense::click());
    if selected || response.hovered() {
        ui.painter().rect_filled(
            r,
            5.0,
            if selected {
                colors().select
            } else {
                colors().hover
            },
        );
    }
    paint_icon(
        ui.painter(),
        r.shrink(5.0),
        icon,
        if selected {
            colors().accent
        } else if response.hovered() {
            colors().text
        } else {
            colors().muted
        },
    );
    response.on_hover_text(tip)
}

pub fn activity(ui: &mut Ui, icon: Icon, active: bool, tip: &str) -> Response {
    let (r, response) = ui.allocate_exact_size(egui::vec2(53.0, 46.0), Sense::click());
    if active || response.hovered() {
        ui.painter().rect_filled(
            r.shrink2(egui::vec2(7., 4.)),
            9.,
            if active {
                colors().select
            } else {
                colors().hover
            },
        );
    }
    if active {
        ui.painter().rect_filled(
            Rect::from_min_size(r.min + egui::vec2(0.0, 12.0), egui::vec2(2.0, 22.0)),
            1.0,
            colors().accent,
        );
    }
    paint_icon(
        ui.painter(),
        r.shrink(13.0),
        icon,
        if active {
            colors().accent
        } else {
            colors().muted
        },
    );
    response.on_hover_text(tip)
}

pub fn file_icon(path: &std::path::Path) -> (Icon, Color32) {
    match path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "md" | "markdown" => (Icon::Markdown, colors().blue),
        "sql" => (Icon::Database, colors().amber),
        "ps1" | "sh" | "bat" | "cmd" => (Icon::Script, colors().blue),
        "json" | "yaml" | "yml" | "toml" | "xml" => (Icon::Code, colors().accent),
        "rs" => (Icon::Rust, colors().amber),
        "ts" | "tsx" | "js" | "jsx" | "py" => (Icon::Code, colors().green),
        _ => (Icon::File, colors().muted),
    }
}

pub fn tab(
    ui: &mut Ui,
    label: &str,
    icon: Icon,
    active: bool,
    dirty: bool,
    closable: bool,
) -> (Response, bool) {
    let c = colors();
    let font = FontId::proportional(13.);
    let width = (ui
        .fonts_mut(|f| f.layout_no_wrap(label.to_owned(), font.clone(), c.text))
        .size()
        .x
        + 73.)
        .clamp(114., 228.);
    let (r, response) = ui.allocate_exact_size(egui::vec2(width, c.tab()), Sense::click());
    let paint = ui.painter();
    let pill = c.base == Base::Bosque;
    let area = if pill {
        r.shrink2(egui::vec2(3., 7.))
    } else {
        r
    };
    let fill = if active {
        if pill { c.select } else { c.bg }
    } else if response.hovered() {
        c.hover
    } else {
        c.side
    };
    paint.rect_filled(area, if pill { 8. } else { 0. }, fill);
    if !pill {
        paint.vline(r.right(), r.y_range(), Stroke::new(1.0_f32, c.border));
        if active {
            let y = if c.base == Base::Alba {
                r.bottom() - 1.
            } else {
                r.top() + 1.
            };
            paint.hline(r.x_range(), y, Stroke::new(2.0_f32, c.accent));
        }
    }
    let color = match icon {
        Icon::Markdown | Icon::Script => c.blue,
        Icon::Rust => c.amber,
        _ if active => c.accent,
        _ => c.muted,
    };
    paint_icon(
        paint,
        Rect::from_center_size(r.left_center() + egui::vec2(21., 0.), Vec2::splat(17.)),
        icon,
        color,
    );
    let clip = paint.with_clip_rect(r.shrink2(egui::vec2(32., 0.)));
    clip.text(
        r.left_center() + egui::vec2(35., 0.),
        egui::Align2::LEFT_CENTER,
        label,
        font,
        if active { c.text } else { c.muted },
    );
    let mut close = false;
    if closable {
        let cr = Rect::from_center_size(Pos2::new(r.max.x - 15.0, r.center().y), Vec2::splat(18.0));
        let c = ui.interact(cr, response.id.with("close"), Sense::click());
        if dirty && !c.hovered() {
            ui.painter()
                .circle_filled(cr.center(), 2.5, colors().accent);
        } else if active || response.hovered() || c.hovered() {
            paint_icon(
                ui.painter(),
                cr,
                Icon::Close,
                if c.hovered() {
                    colors().text
                } else {
                    colors().muted
                },
            );
        }
        close = c
            .on_hover_text(if dirty {
                "Cerrar pestaña con cambios"
            } else {
                "Cerrar pestaña"
            })
            .clicked();
    } else if dirty {
        ui.painter().circle_filled(
            r.right_center() - egui::vec2(14.0, 0.0),
            2.5,
            colors().accent,
        );
    }
    (response, close)
}

pub fn search(ui: &mut Ui) -> Response {
    let c = colors();
    let width = ui.available_width().min(365.);
    let (r, response) = ui.allocate_exact_size(egui::vec2(width, 30.), Sense::click());
    let paint = ui.painter().with_clip_rect(r);
    paint.rect_filled(r, 7., if response.hovered() { c.hover } else { c.side });
    paint.rect_stroke(
        r,
        7.,
        Stroke::new(1.0_f32, c.border),
        egui::StrokeKind::Inside,
    );
    paint_icon(
        &paint,
        Rect::from_center_size(r.left_center() + egui::vec2(17., 0.), Vec2::splat(16.)),
        Icon::Search,
        c.muted,
    );
    paint.text(
        r.left_center() + egui::vec2(32., 0.),
        egui::Align2::LEFT_CENTER,
        "Buscar comandos",
        FontId::proportional(12.),
        c.muted,
    );
    if width > 178. {
        let key =
            Rect::from_center_size(r.right_center() - egui::vec2(28., 0.), egui::vec2(43., 20.));
        paint.rect_filled(key, 4., c.raised);
        paint.text(
            key.center(),
            egui::Align2::CENTER_CENTER,
            "Ctrl K",
            FontId::proportional(11.),
            c.muted,
        );
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn chevron(paint: &egui::Painter, c: Pos2) {
    let stroke = Stroke::new(1.2_f32, colors().muted);
    let base = c + egui::vec2(0., 2.);
    for x in [-4., 4.] {
        paint.line_segment([c + egui::vec2(x, -2.), base], stroke);
    }
}
pub fn logo(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(Vec2::splat(24.), Sense::hover());
    let c = colors();
    let paint = ui.painter();
    paint.rect_filled(r.shrink2(egui::vec2(0., 1.)), 5., c.accent);
    for (a, b) in [
        ((5., 8.), (9., 12.)),
        ((9., 12.), (5., 16.)),
        ((12., 16.), (18., 16.)),
    ] {
        paint.line_segment(
            [r.min + egui::vec2(a.0, a.1), r.min + egui::vec2(b.0, b.1)],
            Stroke::new(2.0_f32, c.bg),
        );
    }
    let star = r.min + egui::vec2(17., 8.);
    for a in [egui::vec2(3., 0.), egui::vec2(0., 3.)] {
        paint.line_segment([star - a, star + a], Stroke::new(1.5_f32, c.bg));
    }
}
