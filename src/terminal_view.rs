use crate::palette::{Cursor, p as colors};
use crate::terminal::{self, Terminal};
use egui::{FontId, Vec2};
pub fn show(
    ui: &mut egui::Ui,
    t: &mut Terminal,
    font_size: f32,
    input_allowed: bool,
    cursor: Cursor,
    active: bool,
) -> bool {
    use alacritty_terminal::{
        grid::Scroll,
        index::{Column, Line, Point, Side},
        selection::{Selection, SelectionType},
        term::{TermMode, cell::Flags},
    };
    let font = FontId::monospace(font_size);
    let cw = ui.fonts_mut(|f| f.glyph_width(&font, 'M'));
    let ch = (font_size * 1.35).ceil();
    let size = ui.available_size();
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click_and_drag());
    if response.clicked() || response.drag_started() || (t.request_focus && input_allowed) {
        response.request_focus();
        t.request_focus = false;
    }
    if response.has_focus() {
        ui.memory_mut(|m| {
            m.set_focus_lock_filter(
                response.id,
                egui::EventFilter {
                    tab: true,
                    horizontal_arrows: true,
                    vertical_arrows: true,
                    escape: true,
                },
            )
        });
    }
    if let Err(e) = t.resize((size.x / cw) as usize, (size.y / ch) as usize) {
        ui.painter().text(
            rect.min,
            egui::Align2::LEFT_TOP,
            e.to_string(),
            font.clone(),
            crate::palette::p().red,
        );
    }
    let prompt = t.integration.lock().unwrap().prompt;
    let mut term = t.term.lock().unwrap();
    let mode = *term.mode();
    let offset = term.grid().display_offset();
    let pointer = response
        .interact_pointer_pos()
        .or_else(|| ui.input(|i| i.pointer.hover_pos()));
    let point = pointer.map(|p| {
        Point::new(
            Line(((p.y - rect.min.y) / ch).floor().max(0.0) as i32 - offset as i32),
            Column(((p.x - rect.min.x) / cw).floor().max(0.0) as usize),
        )
    });
    let mouse = mode.intersects(TermMode::MOUSE_MODE) && !ui.input(|i| i.modifiers.shift);
    if !mouse {
        if response.drag_started()
            && let Some(p) = point
        {
            term.selection = Some(Selection::new(SelectionType::Simple, p, Side::Left));
        }
        if response.dragged()
            && let (Some(s), Some(p)) = (&mut term.selection, point)
        {
            s.update(p, Side::Right);
        }
    }
    if response.hovered() {
        let scroll = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll.abs() > 0.0 && !mouse {
            term.scroll_display(Scroll::Delta((scroll / ch) as i32));
        }
    }
    let content = term.renderable_content();
    let painter = ui.painter().with_clip_rect(rect);
    let palette = colors();
    painter.rect_filled(rect, 0.0, palette.bg);
    // Only decorate the real shell cursor row. Never reserve cells or paint over a TUI.
    let at_prompt =
        prompt && offset == 0 && !mode.intersects(TermMode::ALT_SCREEN | TermMode::MOUSE_MODE);
    if at_prompt {
        let row = content.cursor.point.line.0 as f32;
        let strip = egui::Rect::from_min_size(
            rect.min + egui::vec2(0., row * ch),
            egui::vec2(rect.width(), ch),
        );
        let outer = strip.expand2(egui::vec2(7., if row == 0. { 7. } else { 1. }));
        let paint = ui.painter();
        paint.rect_filled(
            outer,
            6.,
            crate::palette::mix(palette.bg, palette.accent, 6),
        );
        let edge = if active {
            crate::palette::mix(palette.border, palette.accent, 45)
        } else {
            palette.border
        };
        if palette.base == crate::palette::Base::Alba {
            paint.vline(
                outer.left(),
                outer.y_range(),
                egui::Stroke::new(2.0_f32, edge),
            );
        } else {
            paint.rect_stroke(
                outer,
                6.,
                egui::Stroke::new(1.0_f32, edge),
                egui::StrokeKind::Inside,
            );
        }
    }
    for indexed in content.display_iter {
        let row = indexed.point.line.0 + content.display_offset as i32;
        if row < 0 {
            continue;
        }
        let p = egui::pos2(
            rect.min.x + indexed.point.column.0 as f32 * cw,
            rect.min.y + row as f32 * ch,
        );
        let cell = indexed.cell;
        let (mut fg, mut bg) = (terminal::color(cell.fg), terminal::color(cell.bg));
        if cell.flags.contains(Flags::INVERSE) {
            std::mem::swap(&mut fg, &mut bg);
        }
        if content
            .selection
            .as_ref()
            .is_some_and(|s| s.contains(indexed.point))
        {
            bg = crate::palette::p().select;
        }
        let cell_rect = egui::Rect::from_min_size(
            p,
            Vec2::new(
                cw * if cell.flags.contains(Flags::WIDE_CHAR) {
                    2.0
                } else {
                    1.0
                },
                ch,
            ),
        );
        if bg != palette.bg {
            painter.rect_filled(cell_rect, 0.0, bg);
        }
        if cell.c != ' '
            && !cell
                .flags
                .intersects(Flags::WIDE_CHAR_SPACER | Flags::HIDDEN)
        {
            let mut text = cell.c.to_string();
            if let Some(z) = cell.zerowidth() {
                text.extend(z);
            }
            painter.text(p, egui::Align2::LEFT_TOP, text, font.clone(), fg);
        }
        if cell.flags.intersects(Flags::ALL_UNDERLINES) {
            painter.line_segment(
                [p + Vec2::new(0.0, ch - 2.0), p + Vec2::new(cw, ch - 2.0)],
                egui::Stroke::new(1.0_f32, fg),
            );
        }
    }
    if (response.has_focus() || (active && at_prompt && input_allowed))
        && mode.contains(TermMode::SHOW_CURSOR)
    {
        let p = content.cursor.point;
        let row = p.line.0 + content.display_offset as i32;
        if row >= 0 {
            let r = egui::Rect::from_min_size(
                rect.min + Vec2::new(p.column.0 as f32 * cw, row as f32 * ch),
                Vec2::new(cw, ch),
            );
            let r = match cursor {
                Cursor::Block => r,
                Cursor::Bar => egui::Rect::from_min_size(r.min, egui::vec2(2., ch)),
                Cursor::Underline => egui::Rect::from_min_size(
                    r.left_bottom() - egui::vec2(0., 2.),
                    egui::vec2(cw, 2.),
                ),
            };
            painter.rect_stroke(
                r,
                0.0,
                egui::Stroke::new(1.0_f32, colors().accent),
                egui::StrokeKind::Inside,
            );
        }
    }
    let mut writes = vec![];
    if mode.contains(TermMode::FOCUS_IN_OUT) {
        if response.gained_focus() {
            writes.push(b"\x1b[I".to_vec());
        }
        if response.lost_focus() {
            writes.push(b"\x1b[O".to_vec());
        }
    }
    if response.has_focus() && input_allowed {
        for event in ui.input(|i| i.events.clone()) {
            match event {
                egui::Event::Text(s) => {
                    let mut b = s.into_bytes();
                    if ui.input(|i| i.modifiers.alt) {
                        b.insert(0, 27);
                    }
                    writes.push(b);
                }
                egui::Event::Paste(s) => {
                    let s = s.replace("\x1b[201~", "");
                    writes.push(if mode.contains(TermMode::BRACKETED_PASTE) {
                        format!("\x1b[200~{s}\x1b[201~").into_bytes()
                    } else {
                        s.replace('\n', "\r").into_bytes()
                    });
                }
                egui::Event::Copy => {
                    if let Some(s) = term.selection_to_string() {
                        ui.ctx().copy_text(s);
                    } else if !ui.input(|i| i.modifiers.shift)
                        && let Some(b) =
                            terminal::key(egui::Key::C, ui.input(|i| i.modifiers), mode)
                    {
                        writes.push(b);
                    }
                }
                egui::Event::Cut => writes.push(vec![24]),
                egui::Event::WindowFocused(focused) if mode.contains(TermMode::FOCUS_IN_OUT) => {
                    writes.push(if focused {
                        b"\x1b[I".to_vec()
                    } else {
                        b"\x1b[O".to_vec()
                    })
                }
                egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } => {
                    if modifiers.ctrl && modifiers.shift && key == egui::Key::C {
                        if let Some(s) = term.selection_to_string() {
                            ui.ctx().copy_text(s);
                        }
                    } else if let Some(b) = terminal::key(key, modifiers, mode) {
                        writes.push(b);
                    }
                }
                _ => {}
            }
        }
    }
    if mouse && response.hovered() {
        let pos = pointer.unwrap_or(rect.min);
        let x = ((pos.x - rect.min.x) / cw) as usize + 1;
        let y = ((pos.y - rect.min.y) / ch) as usize + 1;
        for event in ui.input(|i| i.events.clone()) {
            let button = match event {
                egui::Event::PointerButton {
                    button, pressed, ..
                } => Some((
                    match button {
                        egui::PointerButton::Primary => 0,
                        egui::PointerButton::Middle => 1,
                        _ => 2,
                    },
                    pressed,
                )),
                egui::Event::MouseWheel { delta, .. } => {
                    Some((if delta.y > 0.0 { 64 } else { 65 }, true))
                }
                egui::Event::PointerMoved(_)
                    if mode.contains(TermMode::MOUSE_MOTION)
                        || (mode.contains(TermMode::MOUSE_DRAG)
                            && ui.input(|i| i.pointer.any_down())) =>
                {
                    Some((
                        if ui.input(|i| i.pointer.primary_down()) {
                            32
                        } else if ui.input(|i| i.pointer.secondary_down()) {
                            34
                        } else {
                            35
                        },
                        true,
                    ))
                }
                _ => None,
            };
            if let Some((b, pressed)) = button {
                if mode.contains(TermMode::SGR_MOUSE) {
                    writes.push(
                        format!("\x1b[<{b};{x};{y}{}", if pressed { 'M' } else { 'm' })
                            .into_bytes(),
                    );
                } else if x < 224 && y < 224 {
                    writes.push(vec![
                        27,
                        b'[',
                        b'M',
                        32 + if pressed { b } else { 3 },
                        32 + x as u8,
                        32 + y as u8,
                    ]);
                }
            }
        }
    }
    drop(term);
    for bytes in writes {
        if let Err(e) = t.write(&bytes) {
            *t.error.lock().unwrap() = Some(e.to_string());
        }
    }
    if let Some(error) = &*t.error.lock().unwrap() {
        painter.text(
            rect.left_bottom(),
            egui::Align2::LEFT_BOTTOM,
            error,
            font,
            crate::palette::p().red,
        );
    }
    response.gained_focus() || response.clicked() || response.drag_started()
}
