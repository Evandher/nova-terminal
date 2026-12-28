use super::*;
use crate::appearance::primary;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Tool {
    Git,
    History,
    Blocks,
    Library,
}
impl Tool {
    pub(super) fn title(self) -> &'static str {
        match self {
            Self::Git => "Cambios de Git",
            Self::History => "Historial de comandos",
            Self::Blocks => "Bloques de comandos",
            Self::Library => "Biblioteca de prompts",
        }
    }
}
impl Workspace {
    pub(super) fn set_tool(&mut self, tool: Option<Tool>) {
        self.tool = tool;
        self.filter.clear();
        if tool.is_some() {
            self.preferences = false;
        }
        if tool == Some(Tool::Git) {
            let _ = self.git_tx.try_send(self.settings.root.clone());
        }
        if tool.is_none()
            && let Some(t) = self.terminals.get_mut(self.active)
        {
            t.request_focus = true;
        }
    }
    pub(super) fn tools_page(&mut self, ui: &mut egui::Ui, tool: Tool) {
        egui::CentralPanel::default()
            .frame(theme::frame(colors().bg, 22))
            .show_inside(ui, |ui| {
                ui.set_max_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new(tool.title()).size(23.).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if theme::icon_button(ui, Icon::Close, false, "Volver · Esc").clicked() {
                            self.set_tool(None);
                        }
                        match tool {
                            Tool::Git => {
                                if ui.button("Actualizar").clicked() {
                                    let _ = self.git_tx.try_send(self.settings.root.clone());
                                }
                            }
                            Tool::Library => {
                                if primary(ui, "+  Nuevo prompt") {
                                    self.adding_prompt = !self.adding_prompt;
                                }
                            }
                            _ => {
                                if ui
                                    .selectable_label(tool == Tool::Blocks, "Bloques")
                                    .clicked()
                                {
                                    self.tool = Some(Tool::Blocks);
                                }
                                if ui
                                    .selectable_label(tool == Tool::History, "Historial")
                                    .clicked()
                                {
                                    self.tool = Some(Tool::History);
                                }
                            }
                        }
                    });
                });
                ui.add_space(6.);
                if tool == Tool::Git {
                    self.git_page(ui);
                    return;
                }
                ui.small(if tool == Tool::Library {
                    "Insertar envía texto a la sesión activa sin pulsar Enter."
                } else {
                    "PowerShell y Git Bash · Se excluye la pantalla alternativa de las TUI."
                });
                theme::frame(colors().side, 9)
                    .corner_radius(7)
                    .stroke(egui::Stroke::new(1.0_f32, colors().border))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (r, _) =
                                ui.allocate_exact_size(Vec2::splat(17.), egui::Sense::hover());
                            theme::paint_icon(ui.painter(), r, Icon::Search, colors().muted);
                            ui.add(
                                egui::TextEdit::singleline(&mut self.filter)
                                    .desired_width(f32::INFINITY)
                                    .frame(egui::Frame::NONE)
                                    .hint_text("Buscar…"),
                            );
                        });
                    });
                ui.add_space(6.);
                let query = self.filter.to_lowercase();
                let mut insert = None;
                if tool == Tool::Library {
                    let mut remove = None;
                    egui::ScrollArea::vertical()
                        .id_salt("library")
                        .show(ui, |ui| {
                            if self.adding_prompt {
                                theme::frame(colors().side, 14)
                                    .corner_radius(8)
                                    .show(ui, |ui| {
                                        ui.add(
                                            egui::TextEdit::singleline(&mut self.prompt_name)
                                                .desired_width(f32::INFINITY)
                                                .hint_text("Nombre"),
                                        );
                                        ui.add(
                                            egui::TextEdit::multiline(&mut self.prompt_text)
                                                .desired_width(f32::INFINITY)
                                                .hint_text("Texto del prompt o comando"),
                                        );
                                        ui.horizontal(|ui| {
                                            if primary(ui, "Añadir")
                                                && !self.prompt_name.trim().is_empty()
                                            {
                                                self.settings.prompts.insert(
                                                    0,
                                                    state::Prompt {
                                                        name: std::mem::take(&mut self.prompt_name),
                                                        text: std::mem::take(&mut self.prompt_text),
                                                    },
                                                );
                                                self.adding_prompt = false;
                                                self.filter.clear();
                                            }
                                            if ui.button("Cancelar").clicked() {
                                                self.adding_prompt = false;
                                            }
                                        });
                                    });
                            }
                            for (i, p) in
                                self.settings.prompts.iter().enumerate().filter(|(_, p)| {
                                    p.name.to_lowercase().contains(&query)
                                        || p.text.to_lowercase().contains(&query)
                                })
                            {
                                theme::frame(colors().side, 14)
                                    .corner_radius(8)
                                    .show(ui, |ui| {
                                        ui.set_min_width(ui.available_width());
                                        ui.horizontal_wrapped(|ui| {
                                            ui.strong(&p.name);
                                            if ui.button("Copiar").clicked() {
                                                ui.ctx().copy_text(p.text.clone());
                                            }
                                            if ui.button("Insertar").clicked() {
                                                insert = Some(p.text.clone());
                                            }
                                            if ui.button("Eliminar").clicked() {
                                                remove = Some(i);
                                            }
                                        });
                                        ui.colored_label(colors().muted, &p.text);
                                    });
                            }
                        });
                    if let Some(i) = remove {
                        self.settings.prompts.remove(i);
                    }
                } else {
                    // Snapshot commands only. Copy output for a single selected block, never all scrollback.
                    let mut items: Vec<_> = self
                        .history_records
                        .iter()
                        .map(|b| (b.command.clone(), b.exit, None))
                        .collect();
                    for (i, t) in self.terminals.iter().enumerate() {
                        let int = t.integration.lock().unwrap();
                        items.extend(int.blocks.iter().enumerate().map(|(j, b)| {
                            (
                                b.command.clone(),
                                b.exit,
                                Some((i, int.blocks.len() - 1 - j)),
                            )
                        }));
                    }
                    items.retain(|b| b.0.to_lowercase().contains(&query));
                    items.reverse();
                    if items.is_empty() {
                        ui.weak("No hay comandos que mostrar.");
                        return;
                    }
                    let list_height = if tool == Tool::Blocks {
                        ui.available_height() * 0.43
                    } else {
                        ui.available_height()
                    };
                    egui::ScrollArea::vertical()
                        .max_height(list_height)
                        .id_salt("history-list")
                        .show_rows(ui, 32., items.len(), |ui, range| {
                            for i in range {
                                let (command, exit, _) = &items[i];
                                ui.horizontal(|ui| {
                                    ui.set_height(32.);
                                    let color = match exit {
                                        Some(0) => colors().green,
                                        Some(_) => colors().red,
                                        None => colors().muted,
                                    };
                                    ui.colored_label(
                                        color,
                                        exit.map_or_else(|| "…".into(), |x| format!("{x:>3}")),
                                    );
                                    if ui
                                        .add_sized(
                                            [(ui.available_width() - 170.).max(80.), 30.],
                                            egui::Button::selectable(
                                                tool == Tool::Blocks && i == self.block_index,
                                                RichText::new(command).monospace(),
                                            )
                                            .truncate(),
                                        )
                                        .on_hover_text(command)
                                        .clicked()
                                    {
                                        self.block_index = i;
                                        self.tool = Some(Tool::Blocks);
                                    }
                                    if ui.button("Copiar").clicked() {
                                        ui.ctx().copy_text(command.clone());
                                    }
                                    if ui.button("Insertar").clicked() {
                                        insert = Some(command.clone());
                                    }
                                });
                            }
                        });
                    if tool == Tool::Blocks {
                        self.block_index = self.block_index.min(items.len() - 1);
                        let (name, exit, location) = &items[self.block_index];
                        ui.separator();
                        ui.horizontal(|ui| {
                            ui.colored_label(colors().accent, name);
                            ui.small(
                                exit.map_or_else(|| "En curso".into(), |e| format!("exit {e}")),
                            );
                        });
                        let output = location.and_then(|(i, n)| {
                            let int = self.terminals[i].integration.lock().unwrap();
                            int.blocks
                                .iter()
                                .rev()
                                .nth(n)
                                .filter(|b| b.command == *name)
                                .map(|b| b.output.clone())
                        });
                        egui::ScrollArea::both()
                            .id_salt(("block", self.block_index))
                            .show(ui, |ui| {
                                ui.monospace(output.as_deref().unwrap_or(
                                    "La salida solo está disponible en sesiones abiertas.",
                                ));
                            });
                    }
                }
                if let Some(text) = insert {
                    match self
                        .terminals
                        .get_mut(self.active)
                        .ok_or_else(|| anyhow::anyhow!("No hay una sesión activa"))
                        .and_then(|t| t.insert(&text))
                    {
                        Ok(()) => self.set_tool(None),
                        Err(e) => self.status = e.to_string(),
                    }
                }
            });
    }
    fn git_page(&mut self, ui: &mut egui::Ui) {
        if !self.git.error.is_empty() {
            ui.colored_label(colors().red, &self.git.error);
            return;
        }
        ui.colored_label(colors().accent, &self.git.branch);
        if self.git.status.is_empty() {
            ui.weak("Sin cambios pendientes.");
        }
        egui::ScrollArea::both()
            .id_salt("git-status")
            .max_height(ui.available_height() * 0.30)
            .show(ui, |ui| {
                ui.monospace(&self.git.status);
            });
        ui.separator();
        egui::ScrollArea::both().id_salt("git-diff").show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.;
            for line in self.git.diff.lines() {
                let c = if line.starts_with('+') {
                    colors().green
                } else if line.starts_with('-') {
                    colors().red
                } else if line.starts_with("@@") {
                    colors().accent
                } else {
                    colors().text
                };
                let mut text = RichText::new(line).monospace().color(c);
                if c != colors().text {
                    text = text.background_color(crate::palette::mix(colors().bg, c, 10));
                }
                ui.label(text);
            }
        });
    }
}
