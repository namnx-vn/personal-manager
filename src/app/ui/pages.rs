use super::super::{App, Page};
use super::components::*;
use super::theme::*;
use crate::features::network::ConnectionState;
use eframe::egui;
use zeroize::Zeroize;

impl App {
    pub(crate) fn show_topbar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("workspace_topbar")
            .exact_height(54.0)
            .frame(
                egui::Frame::new()
                    .fill(SIDEBAR)
                    .stroke(egui::Stroke::new(1.0_f32, BORDER))
                    .inner_margin(egui::Margin::symmetric(20, 8)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("PERSONAL MANAGER").strong());
                    ui.label(egui::RichText::new("· Local workspace").color(MUTED));
                    let available = ui.available_width();
                    let search_width = available.min(440.0).min((available - 160.0).max(220.0));
                    ui.add_space(((available - search_width - 150.0) * 0.5).max(8.0));
                    ui.add_enabled(
                        false,
                        egui::Button::new("⌕  Search or run command…  Ctrl+K · Planned")
                            .min_size(egui::vec2(search_width, 34.0)),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("⚙  Settings").clicked() {
                            self.page = Page::Settings;
                        }
                        ui.label(
                            egui::RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                                .size(12.0)
                                .color(MUTED),
                        );
                    });
                });
            });
    }

    pub(crate) fn show_sidebar(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("navigation")
            .exact_width(226.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(SIDEBAR)
                    .inner_margin(egui::Margin::symmetric(14, 16)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            egui::Frame::new()
                                .fill(TEAL_TINT)
                                .corner_radius(8)
                                .inner_margin(egui::Margin::same(8))
                                .show(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new("▦").size(20.0).strong().color(TEAL),
                                    );
                                });
                            ui.vertical(|ui| {
                                ui.label(egui::RichText::new("Personal Manager").strong());
                                ui.label(
                                    egui::RichText::new("Personal OS").size(12.0).color(MUTED),
                                );
                            });
                        });

                        ui.add_space(20.0);
                        if navigation_button(ui, self.page == Page::Overview, "⌂  Overview")
                            .clicked()
                        {
                            self.page = Page::Overview;
                        }

                        section_label(ui, "WORKSPACE");
                        sidebar_planned(ui, "▱  Projects");
                        sidebar_planned(ui, "▦  Tasks & Calendar");

                        section_label(ui, "DEVELOPER");
                        if navigation_button(ui, self.page == Page::Vpn, "⬡  Network & VPN")
                            .clicked()
                        {
                            self.page = Page::Vpn;
                        }
                        if navigation_button(ui, self.page == Page::ChromeDev, "◉  Browsers")
                            .clicked()
                        {
                            self.page = Page::ChromeDev;
                        }
                        sidebar_planned(ui, "⑂  Git Manager");
                        sidebar_planned(ui, "›_  Script Runner");
                        sidebar_planned(ui, "▱  Developer Toolbox");
                        sidebar_planned(ui, "{}  API Requests");

                        section_label(ui, "AI & AUTOMATION");
                        sidebar_planned(ui, "♧  AI Agent Launcher");
                        sidebar_planned(ui, "⌘  Automation Engine");
                        sidebar_planned(ui, "▱  Work Mode Manager");

                        section_label(ui, "PERSONAL");
                        sidebar_planned(ui, "▤  Knowledge Base");
                        sidebar_planned(ui, "▱  File Manager & Backup");
                        sidebar_planned(ui, "▣  Personal Finance");
                        sidebar_planned(ui, "▢  Secure Vault");

                        ui.add_space(16.0);
                        if navigation_button(ui, self.page == Page::Settings, "⚙  Settings")
                            .clicked()
                        {
                            self.page = Page::Settings;
                        }
                        ui.add_space(8.0);
                        ui.label(egui::RichText::new("Runs locally").size(12.0).color(MUTED));
                    });
            });
    }

    pub(crate) fn show_statusbar(&self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("workspace_statusbar")
            .exact_height(34.0)
            .frame(
                egui::Frame::new()
                    .fill(SIDEBAR)
                    .stroke(egui::Stroke::new(1.0_f32, BORDER))
                    .inner_margin(egui::Margin::symmetric(18, 6)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.colored_label(TEAL, "●");
                    ui.label(egui::RichText::new("Runs locally").size(12.0));
                    ui.separator();
                    ui.label(
                        egui::RichText::new("Internal network access is not tested")
                            .size(12.0)
                            .color(MUTED),
                    );
                });
            });
    }

    pub(crate) fn show_overview_page(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.heading("My Workspace");
                ui.label(
                    egui::RichText::new("Personal OS — your local productivity workspace")
                        .color(MUTED),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new("VPN · Proxy · Chrome Dev")
                        .size(12.0)
                        .color(MUTED),
                );
            });
        });
        ui.add_space(18.0);

        let state_color = match self.state {
            ConnectionState::Connected => GOOD,
            ConnectionState::Interrupted => BAD,
            _ if self.busy || self.stopping => WARN,
            _ => MUTED,
        };
        let proxy_summary = match self.health {
            Some(health) => {
                let passed = [health.tunnel, health.tinyproxy, health.windows_port]
                    .into_iter()
                    .filter(|value| *value)
                    .count();
                format!("{passed}/3 local checks passed")
            }
            None => "Not checked".into(),
        };
        let vpn_description = format!("Managed WSL session · {}", self.cfg.distro);
        let proxy_color = match self.health {
            Some(health) if health.tunnel && health.tinyproxy && health.windows_port => GOOD,
            Some(_) => WARN,
            None => MUTED,
        };
        let chrome_description = "C:\\chrome-dev · web security disabled";
        let statuses = [
            (
                "VPN",
                "Company VPN",
                self.state.label(),
                vpn_description.as_str(),
                state_color,
                "Details",
            ),
            (
                "NET",
                "Proxy diagnostics",
                proxy_summary.as_str(),
                "tun0 · Tinyproxy · localhost:8888",
                proxy_color,
                "Details",
            ),
            (
                "DEV",
                "Chrome Dev",
                "Launch on demand",
                chrome_description,
                TEAL,
                "Open",
            ),
        ];
        let columns_count = if ui.available_width() >= 930.0 { 3 } else { 2 };
        let mut destination = None;
        let mut launch_chrome = false;
        for row in statuses.chunks(columns_count) {
            ui.columns(columns_count, |columns| {
                for (index, (icon, title, status, description, color, action)) in
                    row.iter().enumerate()
                {
                    if dashboard_status_card(
                        &mut columns[index],
                        icon,
                        title,
                        status,
                        description,
                        *color,
                        action,
                    ) {
                        if *title == "Chrome Dev" {
                            launch_chrome = true;
                        } else {
                            destination = Some(Page::Vpn);
                        }
                    }
                }
            });
        }
        if let Some(page) = destination {
            self.page = page;
        }
        if launch_chrome {
            self.open_chrome_dev();
        }

        ui.add_space(22.0);
        ui.horizontal(|ui| {
            ui.heading("Functional Modules");
            ui.label(
                egui::RichText::new("Implemented now · others are planned")
                    .size(12.0)
                    .color(MUTED),
            );
        });
        ui.add_space(8.0);

        let modules = [
            (
                "VPN",
                "VPN Manager",
                "WSL tunnel and connection log.",
                Some(Page::Vpn),
            ),
            (
                "NET",
                "Proxy Diagnostics",
                "tun0, Tinyproxy, localhost checks.",
                Some(Page::Vpn),
            ),
            (
                "DEV",
                "Chrome Dev",
                "Isolated development profile.",
                Some(Page::ChromeDev),
            ),
            (
                "PRJ",
                "Project Workspace",
                "Project folders and launcher.",
                None,
            ),
            ("⌘", "Command Palette", "Search and run commands.", None),
            (">_", "Script Runner", "Approved local scripts.", None),
            ("GIT", "Git Manager", "Repositories, branches, sync.", None),
            ("SYS", "System Monitor", "CPU, memory, disk, network.", None),
            ("{}", "Developer Toolbox", "JSON, Base64, JWT, regex.", None),
            ("AI", "AI Agent Launcher", "Local agent launchers.", None),
            (
                "↗",
                "Automation Engine",
                "Workflows, schedules, triggers.",
                None,
            ),
            ("MODE", "Work Mode Manager", "Work and focus presets.", None),
            ("KB", "Knowledge Base", "Notes, docs, snippets.", None),
            (
                "API",
                "API Request Manager",
                "Requests and collections.",
                None,
            ),
            ("TASK", "Tasks & Calendar", "Tasks and reminders.", None),
            ("FILE", "File Manager & Backup", "Files and backups.", None),
            ("$", "Personal Finance", "Expenses and subscriptions.", None),
            ("LOCK", "Secure Vault", "Credentials and API keys.", None),
        ];
        let column_count = if ui.available_width() >= 930.0 { 3 } else { 2 };
        let mut destination = None;
        for row in modules.chunks(column_count) {
            ui.columns(column_count, |columns| {
                for (index, (icon, title, description, page)) in row.iter().enumerate() {
                    if let Some(page) =
                        dashboard_module_card(&mut columns[index], icon, title, description, *page)
                    {
                        destination = Some(page);
                    }
                    columns[index].add_space(8.0);
                }
            });
        }
        if let Some(page) = destination {
            self.page = page;
        }
        ui.add_space(8.0);
        ui.label(
            egui::RichText::new(
                "VPN status reflects this app's managed session. Proxy checks are local; internal network access is not tested.",
            )
            .size(12.0)
            .color(MUTED),
        );
        show_notice(ui, &self.notice);
    }

    pub(crate) fn show_vpn_page(&mut self, ui: &mut egui::Ui) {
        page_heading(
            ui,
            "VPN connection",
            "Manage the WSL tunnel and check its local services.",
        );

        let state = self.state.label();
        let busy = self.busy;
        let stopping = self.stopping;
        let health = self.health;
        let status_color = match self.state {
            ConnectionState::Connected => GOOD,
            ConnectionState::Interrupted => BAD,
            _ if busy || stopping => WARN,
            _ => MUTED,
        };
        let mut connect_clicked = false;
        let mut disconnect_clicked = false;

        card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Connection status").color(MUTED));
                    ui.label(
                        egui::RichText::new(state)
                            .size(19.0)
                            .strong()
                            .color(status_color),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add_enabled(!stopping, egui::Button::new("Disconnect"))
                        .clicked()
                    {
                        disconnect_clicked = true;
                    }
                    let connect =
                        egui::Button::new(egui::RichText::new("Connect").color(ON_ACCENT))
                            .fill(TEAL)
                            .stroke(egui::Stroke::NONE)
                            .corner_radius(7);
                    if ui.add_enabled(!busy && !stopping, connect).clicked() {
                        connect_clicked = true;
                    }
                });
            });

            ui.add_space(18.0);
            ui.separator();
            ui.add_space(8.0);
            ui.label(egui::RichText::new("Health checks").strong());
            ui.add_space(4.0);
            health_row(ui, "VPN tunnel (tun0)", health.map(|h| h.tunnel));
            health_row(ui, "Tinyproxy service", health.map(|h| h.tinyproxy));
            health_row(ui, "Windows proxy port", health.map(|h| h.windows_port));
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new("Internal network access is not tested.")
                    .size(12.0)
                    .color(MUTED),
            );
        });

        if connect_clicked {
            self.connect();
        }
        if disconnect_clicked {
            self.stop();
        }
        show_notice(ui, &self.notice);
        ui.add_space(16.0);

        egui::CollapsingHeader::new("Connection log")
            .default_open(false)
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .max_height(220.0)
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        for line in &self.log {
                            ui.monospace(format!("{:?}  {}", line.stream, line.message));
                        }
                    });
            });
    }

    pub(crate) fn show_chrome_page(&mut self, ui: &mut egui::Ui) {
        page_heading(
            ui,
            "Chrome Dev",
            "Open your separate browser profile for development work.",
        );

        let mut open_clicked = false;
        card(ui, |ui| {
            ui.label(
                egui::RichText::new("Development profile")
                    .size(17.0)
                    .strong(),
            );
            ui.label("Uses the dedicated C:\\chrome-dev profile.");
            ui.add_space(12.0);
            let open = egui::Button::new(egui::RichText::new("Open Chrome Dev").color(ON_ACCENT))
                .fill(TEAL)
                .stroke(egui::Stroke::NONE)
                .corner_radius(7);
            if ui.add(open).clicked() {
                open_clicked = true;
            }
            ui.add_space(10.0);
            ui.label(
                egui::RichText::new(
                    "Web security is disabled. Use this profile only for development.",
                )
                .color(WARN),
            );
            ui.label(
                egui::RichText::new(
                    "Extensions and proxy settings are separate from regular Chrome.",
                )
                .size(12.0)
                .color(MUTED),
            );
        });

        if open_clicked {
            self.open_chrome_dev();
        }
        show_notice(ui, &self.notice);
    }

    pub(crate) fn show_settings_page(&mut self, ui: &mut egui::Ui) {
        page_heading(
            ui,
            "Settings",
            "Choose the WSL profile and manage saved credentials.",
        );

        let enabled = !self.busy && !self.stopping;
        let mut save_clicked = false;
        let mut delete_clicked = false;
        card(ui, |ui| {
            ui.add_enabled_ui(enabled, |ui| {
                ui.label(egui::RichText::new("WSL distribution").color(MUTED));
                ui.add_sized(
                    [ui.available_width(), 34.0],
                    egui::TextEdit::singleline(&mut self.cfg.distro),
                );
                ui.add_space(8.0);

                ui.label(egui::RichText::new("Trusted Linux .ovpn path").color(MUTED));
                ui.add_sized(
                    [ui.available_width(), 34.0],
                    egui::TextEdit::singleline(&mut self.cfg.profile),
                );
                ui.add_space(8.0);

                ui.label(egui::RichText::new("VPN username").color(MUTED));
                ui.add_sized(
                    [ui.available_width(), 34.0],
                    egui::TextEdit::singleline(&mut self.cfg.username),
                );
                ui.add_space(8.0);

                ui.label(egui::RichText::new("Password").color(MUTED));
                ui.add_sized(
                    [ui.available_width(), 34.0],
                    egui::TextEdit::singleline(&mut *self.password).password(true),
                );
                ui.add_space(8.0);
                ui.checkbox(&mut self.cfg.auto, "Connect automatically when app opens");
                ui.add_space(12.0);

                ui.horizontal(|ui| {
                    let save =
                        egui::Button::new(egui::RichText::new("Save settings").color(ON_ACCENT))
                            .fill(TEAL)
                            .stroke(egui::Stroke::NONE)
                            .corner_radius(7);
                    if ui.add(save).clicked() {
                        save_clicked = true;
                    }
                    if ui.button("Delete saved password").clicked() {
                        delete_clicked = true;
                    }
                });
            });
        });

        if save_clicked {
            self.notice = match self.save() {
                Ok(()) => "Saved".into(),
                Err(e) => e,
            };
        }
        if delete_clicked {
            self.password.zeroize();
            self.notice = match self.credentials.delete_password() {
                Ok(()) => "Deleted".into(),
                Err(e) => e,
            };
        }
        show_notice(ui, &self.notice);
    }
}
