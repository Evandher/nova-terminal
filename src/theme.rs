//! Small, opaque, event-driven visual system. No extra font assets, decoders or icon crates.
use egui::{Color32, FontId, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2};

pub const BG: Color32 = Color32::from_rgb(24, 26, 31);
pub const BAR: Color32 = Color32::from_rgb(21, 23, 28);
pub const SIDE: Color32 = Color32::from_rgb(28, 30, 36);
pub const RAISED: Color32 = Color32::from_rgb(35, 38, 45);
pub const HOVER: Color32 = Color32::from_rgb(41, 45, 52);
pub const BORDER: Color32 = Color32::from_rgb(43, 47, 55);
pub const TEXT: Color32 = Color32::from_rgb(213, 219, 227);
pub const MUTED: Color32 = Color32::from_rgb(132, 142, 157);
pub const ACCENT: Color32 = Color32::from_rgb(150, 211, 187);
pub const SELECT: Color32 = Color32::from_rgb(37, 55, 53);
pub const AMBER: Color32 = Color32::from_rgb(220, 183, 124);

#[derive(Clone, Copy)]
pub enum Icon {
    Nova,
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
    ctx.set_visuals(egui::Visuals::dark());
    ctx.global_style_mut(|s| {
        s.animation_time = 0.0;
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
        s.visuals.text_cursor.stroke = Stroke::new(1.5_f32, ACCENT);
        s.visuals.override_text_color = Some(TEXT);
        s.visuals.panel_fill = BG;
        s.visuals.window_fill = SIDE;
        s.visuals.extreme_bg_color = BG;
        s.visuals.faint_bg_color = RAISED;
        s.visuals.window_stroke = Stroke::new(1.0_f32, BORDER);
        s.visuals.window_corner_radius = egui::CornerRadius::same(9);
        s.visuals.window_shadow = egui::epaint::Shadow::NONE;
        s.visuals.popup_shadow = egui::epaint::Shadow::NONE;
        s.visuals.selection.bg_fill = SELECT;
        s.visuals.selection.stroke = Stroke::new(1.0_f32, ACCENT);
        s.visuals.hyperlink_color = ACCENT;
        for w in [
            &mut s.visuals.widgets.inactive,
            &mut s.visuals.widgets.noninteractive,
        ] {
            w.bg_fill = RAISED;
            w.weak_bg_fill = BAR;
            w.bg_stroke = Stroke::NONE;
            w.fg_stroke = Stroke::new(1.0_f32, TEXT);
            w.corner_radius = egui::CornerRadius::same(5);
        }
        s.visuals.widgets.hovered.bg_fill = HOVER;
        s.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
        s.visuals.widgets.hovered.weak_bg_fill = HOVER;
        s.visuals.widgets.hovered.bg_stroke = Stroke::NONE;
        s.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT);
        s.visuals.widgets.active.bg_fill = SELECT;
        s.visuals.widgets.active.weak_bg_fill = SELECT;
        s.visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT);
        s.visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, ACCENT);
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
        Icon::Nova | Icon::Terminal => {
            box_((2.0, 3.0), (18.0, 17.0));
            line((5.0, 7.0), (8.0, 10.0));
            line((8.0, 10.0), (5.0, 13.0));
            line((11.0, 13.0), (15.0, 13.0));
            if matches!(icon, Icon::Nova) {
                p.circle_filled(xy(17.0, 3.0), 2.0, color);
            }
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
        ui.painter()
            .rect_filled(r, 5.0, if selected { SELECT } else { HOVER });
    }
    paint_icon(
        ui.painter(),
        r.shrink(5.0),
        icon,
        if selected {
            ACCENT
        } else if response.hovered() {
            TEXT
        } else {
            MUTED
        },
    );
    response.on_hover_text(tip)
}

pub fn activity(ui: &mut Ui, icon: Icon, active: bool, tip: &str) -> Response {
    let (r, response) = ui.allocate_exact_size(egui::vec2(46.0, 46.0), Sense::click());
    if response.hovered() {
        ui.painter().rect_filled(r.shrink(5.0), 6.0, HOVER);
    }
    if active {
        ui.painter().rect_filled(
            Rect::from_min_size(r.min + egui::vec2(0.0, 12.0), egui::vec2(2.0, 22.0)),
            1.0,
            ACCENT,
        );
    }
    paint_icon(
        ui.painter(),
        r.shrink(13.0),
        icon,
        if active { ACCENT } else { MUTED },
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
        "md" | "markdown" => (Icon::Markdown, Color32::from_rgb(144, 184, 217)),
        "sql" => (Icon::Database, Color32::from_rgb(200, 177, 128)),
        "ps1" | "sh" | "bat" | "cmd" => (Icon::Script, Color32::from_rgb(135, 172, 216)),
        "json" | "yaml" | "yml" | "toml" | "xml" => (Icon::Code, AMBER),
        "rs" => (Icon::Code, Color32::from_rgb(210, 155, 125)),
        "ts" | "tsx" | "js" | "jsx" | "py" => (Icon::Code, Color32::from_rgb(153, 183, 150)),
        _ => (Icon::File, MUTED),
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
    let width = (ui
        .fonts_mut(|f| f.layout_no_wrap(label.to_owned(), FontId::proportional(12.0), TEXT))
        .size()
        .x
        + 65.0)
        .clamp(112.0, 220.0);
    let (r, response) = ui.allocate_exact_size(egui::vec2(width, 36.0), Sense::click());
    ui.painter().rect_filled(
        r,
        0.0,
        if active {
            BG
        } else if response.hovered() {
            RAISED
        } else {
            BAR
        },
    );
    if active {
        ui.painter().line_segment(
            [
                r.left_top() + egui::vec2(9.0, 0.0),
                r.right_top() - egui::vec2(9.0, 0.0),
            ],
            Stroke::new(2.0_f32, ACCENT),
        );
    }
    paint_icon(
        ui.painter(),
        Rect::from_min_size(r.min + egui::vec2(10.0, 9.0), Vec2::splat(17.0)),
        icon,
        if active { ACCENT } else { MUTED },
    );
    let clip = ui
        .painter()
        .with_clip_rect(r.shrink2(egui::vec2(33.0, 0.0)));
    clip.text(
        r.min + egui::vec2(33.0, 18.0),
        egui::Align2::LEFT_CENTER,
        label,
        FontId::proportional(12.0),
        if active { TEXT } else { MUTED },
    );
    let mut close = false;
    if closable {
        let cr = Rect::from_center_size(Pos2::new(r.max.x - 15.0, r.center().y), Vec2::splat(18.0));
        let c = ui.interact(cr, response.id.with("close"), Sense::click());
        if dirty && !c.hovered() {
            ui.painter().circle_filled(cr.center(), 2.5, ACCENT);
        } else if active || response.hovered() || c.hovered() {
            paint_icon(
                ui.painter(),
                cr,
                Icon::Close,
                if c.hovered() { TEXT } else { MUTED },
            );
        }
        close = c
            .on_hover_text(if dirty {
                "Unsaved changes — save before closing"
            } else {
                "Close tab"
            })
            .clicked();
    } else if dirty {
        ui.painter()
            .circle_filled(r.right_center() - egui::vec2(14.0, 0.0), 2.5, ACCENT);
    }
    (response, close)
}
