use egui::{Color32, FontId, TextFormat, text::LayoutJob};
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use std::hash::{Hash, Hasher};

#[derive(Default)]
pub struct Preview {
    key: u64,
    blocks: Vec<LayoutJob>,
    links: Vec<(String, String)>,
}
impl Preview {
    pub fn show(&mut self, ui: &mut egui::Ui, text: &str, font: f32) {
        let mut hash = std::collections::hash_map::DefaultHasher::new();
        text.hash(&mut hash);
        font.to_bits().hash(&mut hash);
        crate::palette::p().hash(&mut hash);
        let key = hash.finish();
        if self.key != key {
            self.key = key;
            let (blocks, links) = parse(text, font);
            self.blocks = blocks;
            self.links = links;
        }
        for job in &self.blocks {
            if job.text.starts_with("────────") {
                ui.separator();
                continue;
            }
            let mut job = job.clone();
            job.wrap.max_width = ui.available_width();
            ui.label(job);
            ui.add_space(9.0);
        }
        for (text, url) in &self.links {
            ui.hyperlink_to(text, url);
        }
    }
}
fn parse(text: &str, font: f32) -> (Vec<LayoutJob>, Vec<(String, String)>) {
    let mut blocks = vec![];
    let mut job = LayoutJob::default();
    let mut heading = 0;
    let mut code = false;
    let mut strong = false;
    let mut italic = false;
    let mut strike = false;
    let mut lists: Vec<Option<u64>> = vec![];
    let mut links = vec![];
    let mut link: Option<(String, String)> = None;
    fn flush(blocks: &mut Vec<LayoutJob>, job: &mut LayoutJob) {
        if !job.text.is_empty() {
            blocks.push(std::mem::take(job));
        }
    }
    let append = |job: &mut LayoutJob,
                  text: &str,
                  heading: u8,
                  code: bool,
                  strong: bool,
                  italic: bool,
                  strike: bool| {
        let size = if heading > 0 {
            font + 14.0 - (heading as f32 * 1.8)
        } else {
            font
        };
        job.append(
            text,
            0.0,
            TextFormat {
                font_id: if code {
                    FontId::monospace(size)
                } else {
                    FontId::proportional(size)
                },
                color: if code || strong {
                    crate::palette::p().accent
                } else {
                    crate::palette::p().text
                },
                italics: italic,
                strikethrough: if strike {
                    egui::Stroke::new(1.0_f32, Color32::GRAY)
                } else {
                    egui::Stroke::NONE
                },
                background: if code {
                    crate::palette::p().raised
                } else {
                    Color32::TRANSPARENT
                },
                ..Default::default()
            },
        );
    };
    for event in Parser::new_ext(
        text,
        Options::ENABLE_TABLES | Options::ENABLE_TASKLISTS | Options::ENABLE_STRIKETHROUGH,
    ) {
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                flush(&mut blocks, &mut job);
                heading = level as u8;
            }
            Event::End(TagEnd::Heading(_)) => {
                flush(&mut blocks, &mut job);
                heading = 0;
            }
            Event::Start(Tag::CodeBlock(_)) => {
                flush(&mut blocks, &mut job);
                code = true;
            }
            Event::End(TagEnd::CodeBlock) => {
                flush(&mut blocks, &mut job);
                code = false;
            }
            Event::Start(Tag::Strong) => strong = true,
            Event::End(TagEnd::Strong) => strong = false,
            Event::Start(Tag::Emphasis) => italic = true,
            Event::End(TagEnd::Emphasis) => italic = false,
            Event::Start(Tag::Strikethrough) => strike = true,
            Event::End(TagEnd::Strikethrough) => strike = false,
            Event::Start(Tag::List(n)) => {
                flush(&mut blocks, &mut job);
                lists.push(n);
            }
            Event::End(TagEnd::List(_)) => {
                flush(&mut blocks, &mut job);
                lists.pop();
            }
            Event::Start(Tag::Item) => {
                flush(&mut blocks, &mut job);
                let mut prefix = "  ".repeat(lists.len().saturating_sub(1));
                if let Some(Some(n)) = lists.last_mut() {
                    prefix.push_str(&format!("{n}. "));
                    *n += 1;
                } else {
                    prefix.push_str("• ");
                }
                append(&mut job, &prefix, heading, code, strong, italic, strike);
            }
            Event::End(TagEnd::Item)
            | Event::End(TagEnd::Paragraph)
            | Event::End(TagEnd::TableRow)
            | Event::End(TagEnd::TableHead) => flush(&mut blocks, &mut job),
            Event::End(TagEnd::TableCell) => {
                append(&mut job, "   |   ", heading, code, strong, italic, strike)
            }
            Event::Start(Tag::BlockQuote(_)) => {
                job.append(
                    " ",
                    0.0,
                    TextFormat {
                        font_id: FontId::proportional(font),
                        background: crate::palette::p().accent,
                        ..Default::default()
                    },
                );
                append(&mut job, "  ", heading, code, strong, italic, strike);
            }
            Event::Start(Tag::Link { dest_url, .. }) => {
                link = Some((String::new(), dest_url.into_string()))
            }
            Event::End(TagEnd::Link) => {
                if let Some((text, url)) = link.take()
                    && (url.starts_with("https://") || url.starts_with("http://"))
                {
                    links.push((text, url));
                }
            }
            Event::Text(t) => {
                if let Some((text, _)) = &mut link {
                    text.push_str(&t);
                }
                append(&mut job, &t, heading, code, strong, italic, strike);
            }
            Event::Code(t) => append(&mut job, &t, heading, true, strong, italic, strike),
            Event::SoftBreak => append(&mut job, " ", heading, code, strong, italic, strike),
            Event::HardBreak => append(&mut job, "\n", heading, code, strong, italic, strike),
            Event::Rule => {
                flush(&mut blocks, &mut job);
                append(
                    &mut job,
                    "────────────────────────",
                    0,
                    false,
                    false,
                    false,
                    false,
                );
                flush(&mut blocks, &mut job);
            }
            Event::TaskListMarker(checked) => append(
                &mut job,
                if checked { "[x] " } else { "[ ] " },
                heading,
                code,
                strong,
                italic,
                strike,
            ),
            _ => {}
        }
    }
    flush(&mut blocks, &mut job);
    (blocks, links)
}

#[cfg(test)]
mod tests {
    #[test]
    fn keeps_inline_text_together_and_rejects_active_links() {
        let (blocks, links) = super::parse(
            "# Heading\n\nHello **world**, `code`.\n\n[x](javascript:alert)\n\n[docs](https://example.com)",
            14.0,
        );
        assert_eq!(blocks[0].text, "Heading");
        assert_eq!(blocks[1].text, "Hello world, code.");
        assert_eq!(links.len(), 1);
    }
}
