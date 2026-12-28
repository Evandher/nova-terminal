//! Static pixel art. One small nearest-neighbour texture, reused across frames and splits.
use crate::palette::{Base, Palette, mix, p};
use egui::{Align2, Color32, FontId, Rect, TextureHandle, Ui, vec2};

#[derive(Default)]
pub struct Landscape(Option<(Palette, TextureHandle)>);
impl Landscape {
    pub fn show(&mut self, ui: &mut Ui, shell: &str) {
        let c = p();
        let w = ui.available_width();
        if w < 310. || ui.available_height() < 340. {
            return;
        }
        if self.0.as_ref().is_none_or(|(prev, _)| *prev != c) {
            self.0 = Some((
                c,
                ui.ctx()
                    .load_texture("Nova skyline", image(c), egui::TextureOptions::NEAREST),
            ));
        }
        let height = (w * 0.14).clamp(82., 146.);
        let (r, _) = ui.allocate_exact_size(vec2(w, height), egui::Sense::hover());
        let paint = ui.painter();
        let id = self.0.as_ref().unwrap().1.id();
        paint.image(
            id,
            r,
            Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.)),
            Color32::WHITE,
        );
        let unit = (height / 23.).floor().clamp(3., 6.);
        let origin = r.left_center() + vec2(10., -3.5 * unit - 10.);
        for (y, row) in [
            "10001 01110 10001 01110    1",
            "11001 11011 10001 11011    1",
            "11101 10001 10001 10001   111",
            "10111 10001 10001 11111 1111111",
            "10011 10001 11011 10001   111",
            "10001 11011 01110 10001    1",
            "10001 01110 00100 10001    1",
        ]
        .iter()
        .enumerate()
        {
            for (x, v) in row.bytes().enumerate() {
                if v == b'1' {
                    paint.rect_filled(
                        Rect::from_min_size(
                            origin + vec2(x as f32, y as f32) * unit,
                            vec2(unit, unit),
                        ),
                        0.,
                        c.accent,
                    );
                }
            }
        }
        let label = if w < 530. {
            shell.to_owned()
        } else {
            format!("{shell}  ·  v{}", env!("CARGO_PKG_VERSION"))
        };
        paint.text(
            origin + vec2(0., 7. * unit + 8.),
            Align2::LEFT_TOP,
            label,
            FontId::monospace(12.),
            c.muted,
        );
        paint.hline(
            r.x_range(),
            r.bottom(),
            egui::Stroke::new(1.0_f32, c.border),
        );
        ui.add_space(9.);
    }
}
fn image(c: Palette) -> egui::ColorImage {
    let mut out = egui::ColorImage::filled([512, 68], c.bg);
    let mut seed = 332u32;
    let mut rand = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 24) as i32
    };
    let mut pixel = |x: i32, y: i32, color| {
        if (0..512).contains(&x) && (0..68).contains(&y) {
            out[(x as usize, y as usize)] = color;
        }
    };
    let shade = |v| mix(c.bg, c.accent, v);
    for _ in 0..100 {
        let x = 154 + rand() * 358 / 256;
        let y = rand() * 50 / 256;
        if (x - 387).pow(2) + (y - 21).pow(2) < 196 {
            continue;
        }
        let col = shade((25 + rand() % 66) as u16);
        pixel(x, y, col);
        if rand() % 10 == 0 {
            for i in -2..=2 {
                pixel(x, y + i, col);
            }
            pixel(x - 1, y, col);
            pixel(x + 1, y, col);
        }
    }
    for x in -10i32..=10 {
        for y in -10i32..=10 {
            if x * x + y * y <= 100
                && (c.base != Base::Luna || (x - 5).pow(2) + (y + 4).pow(2) > 80)
            {
                pixel(
                    387 + x,
                    21 + y,
                    if c.light {
                        Color32::from_rgb(255, 164, 91)
                    } else {
                        mix(c.accent, Color32::WHITE, 62)
                    },
                );
            }
        }
    }
    let layers: &[&[(i32, i32)]] = &[
        &[
            (130, 68),
            (197, 59),
            (226, 49),
            (241, 51),
            (289, 29),
            (325, 47),
            (344, 36),
            (385, 53),
            (431, 27),
            (450, 33),
            (465, 22),
            (512, 49),
        ],
        &[
            (137, 68),
            (192, 61),
            (224, 53),
            (262, 59),
            (303, 41),
            (351, 56),
            (376, 47),
            (403, 52),
            (443, 41),
            (464, 47),
            (496, 29),
            (512, 34),
        ],
        &[
            (165, 68),
            (231, 61),
            (268, 65),
            (315, 54),
            (343, 58),
            (362, 54),
            (397, 61),
            (457, 50),
            (512, 45),
        ],
        &[
            (180, 68),
            (253, 65),
            (279, 62),
            (316, 66),
            (342, 61),
            (399, 67),
            (470, 57),
            (512, 53),
        ],
    ];
    for (l, points) in layers.iter().enumerate() {
        let mut noise = 0;
        for pair in points.windows(2) {
            let ((a, b), (d, e)) = (pair[0], pair[1]);
            for x in a..d {
                noise = (noise * 8 / 10 + rand() % 15 - 7).clamp(-22, 22);
                let y = b + (e - b) * (x - a) / (d - a) + noise / 8;
                let depth = ([48, 31, 18, 7][l] * (x - 130).min(140) / 140) as u16;
                let col = shade(depth);
                let crest = shade(if b > e { depth * 6 / 5 } else { depth * 3 / 4 });
                let reach = y + rand() % 7 + 1;
                for yy in y..68 {
                    pixel(x, yy, if l < 2 && yy < reach { crest } else { col });
                }
                if l >= 2 && rand() % 3 == 0 {
                    let h = 2 + rand().pow(2) * if l == 3 { 22 } else { 11 } * x / (65536 * 512);
                    for i in 0..h {
                        let spread = if i > h * 9 / 10 { 0 } else { (i + i % 4) / 6 };
                        for dx in -spread..=spread {
                            pixel(x + dx, y - h + i, col);
                        }
                    }
                }
            }
        }
    }
    out
}
#[test]
fn artwork_is_small_and_deterministic() {
    let c = p();
    assert_eq!(image(c).pixels, image(c).pixels);
    assert!(image(c).pixels.len() * 4 < 150_000);
}
