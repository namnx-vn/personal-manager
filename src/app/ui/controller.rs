use super::{MainWindow, ProjectEntry};
use crate::{
    app::{App, Page},
    features::projects::ProjectEditor,
    settings::Config,
};
use slint::{ComponentHandle, ModelRc, SharedString, Timer, TimerMode, VecModel, Weak};
use std::{cell::RefCell, rc::Rc, time::Duration};
use zeroize::{Zeroize, Zeroizing};

pub(crate) fn run(app: App, ui: MainWindow) -> Result<(), Box<dyn std::error::Error>> {
    let controller = Rc::new(RefCell::new(Controller {
        app,
        ui: ui.as_weak(),
    }));
    Controller::bind(&controller, &ui);
    {
        let controller = controller.borrow_mut();
        controller.sync_settings_fields();
        controller.refresh();
    }

    let controller_weak = Rc::downgrade(&controller);
    let timer = Timer::default();
    timer.start(TimerMode::Repeated, Duration::from_millis(250), move || {
        if let Some(controller) = controller_weak.upgrade() {
            let mut controller = controller.borrow_mut();
            if controller.app.update_events_and_checks() {
                controller.refresh();
            }
        }
    });

    ui.run()?;
    drop(timer);
    Ok(())
}

struct Controller {
    app: App,
    ui: Weak<MainWindow>,
}

impl Controller {
    fn bind(controller: &Rc<RefCell<Self>>, ui: &MainWindow) {
        let weak = Rc::downgrade(controller);
        ui.on_navigate(move |page| {
            if let Some(controller) = weak.upgrade() {
                let mut controller = controller.borrow_mut();
                controller.navigate(page.as_str());
                controller.refresh();
            }
        });

        let weak = Rc::downgrade(controller);
        ui.on_connect(move || {
            if let Some(controller) = weak.upgrade() {
                let mut controller = controller.borrow_mut();
                controller.app.connect();
                controller.refresh();
            }
        });

        let weak = Rc::downgrade(controller);
        ui.on_disconnect(move || {
            if let Some(controller) = weak.upgrade() {
                let mut controller = controller.borrow_mut();
                controller.app.stop();
                controller.refresh();
            }
        });

        let weak = Rc::downgrade(controller);
        ui.on_open_chrome(move || {
            if let Some(controller) = weak.upgrade() {
                let mut controller = controller.borrow_mut();
                controller.app.open_chrome_dev();
                controller.refresh();
            }
        });

        let weak = Rc::downgrade(controller);
        ui.on_save_settings(move |distro, profile, username, password, auto_connect| {
            if let Some(controller) = weak.upgrade() {
                let mut controller = controller.borrow_mut();
                controller.save_settings(distro, profile, username, password, auto_connect);
                controller.refresh();
            }
        });

        let weak = Rc::downgrade(controller);
        ui.on_delete_password(move || {
            if let Some(controller) = weak.upgrade() {
                let mut controller = controller.borrow_mut();
                controller.app.password.zeroize();
                controller.app.notice = match controller.app.credentials.delete_password() {
                    Ok(()) => "Deleted".into(),
                    Err(error) => error,
                };
                controller.refresh();
            }
        });

        let weak = Rc::downgrade(controller);
        ui.on_refresh_projects(move || {
            if let Some(controller) = weak.upgrade() {
                let mut controller = controller.borrow_mut();
                controller.app.load_projects();
                controller.refresh();
            }
        });

        let weak = Rc::downgrade(controller);
        ui.on_open_project(move |index, open_in_vscode| {
            if let Some(controller) = weak.upgrade() {
                let mut controller = controller.borrow_mut();
                let editor = if open_in_vscode {
                    ProjectEditor::VsCode
                } else {
                    ProjectEditor::Explorer
                };
                if index >= 0 {
                    controller.app.open_project(index as usize, editor);
                }
                controller.refresh();
            }
        });
    }

    fn navigate(&mut self, page: &str) {
        let Some(ui) = self.ui.upgrade() else {
            return;
        };
        if self.app.page == Page::Settings && page != "settings" {
            self.app.cfg.distro = ui.get_distro().to_string();
            self.app.cfg.profile = ui.get_profile().to_string();
            self.app.cfg.username = ui.get_username().to_string();
            self.app.cfg.auto = ui.get_auto_connect();
        }
        self.app.page = match page {
            "vpn" => Page::Vpn,
            "browser" => Page::ChromeDev,
            "projects" => Page::Projects,
            "settings" => Page::Settings,
            _ => Page::Overview,
        };
        if self.app.page == Page::Projects {
            self.app.load_projects();
        }
    }

    fn sync_settings_fields(&self) {
        let Some(ui) = self.ui.upgrade() else {
            return;
        };
        ui.set_distro(self.app.cfg.distro.clone().into());
        ui.set_profile(self.app.cfg.profile.clone().into());
        ui.set_username(self.app.cfg.username.clone().into());
        ui.set_auto_connect(self.app.cfg.auto);
    }

    fn save_settings(
        &mut self,
        distro: SharedString,
        profile: SharedString,
        username: SharedString,
        password: SharedString,
        auto_connect: bool,
    ) {
        self.app.cfg = Config {
            distro: distro.to_string(),
            profile: profile.to_string(),
            username: username.to_string(),
            auto: auto_connect,
        };
        self.app.password = Zeroizing::new(password.to_string());
        self.app.notice = match self.app.save() {
            Ok(()) => "Saved".into(),
            Err(error) => error,
        };
    }

    fn refresh(&self) {
        let Some(ui) = self.ui.upgrade() else {
            return;
        };
        let app = &self.app;
        let vpn_state = app.state.label();
        let proxy_state = match app.health {
            Some(health) => {
                let passed = [health.tunnel, health.tinyproxy, health.windows_port]
                    .into_iter()
                    .filter(|value| *value)
                    .count();
                format!("{passed}/3 local checks passed")
            }
            None => "Not checked".into(),
        };
        let health_label = |value: Option<bool>| match value {
            Some(true) => "Available",
            Some(false) => "Unavailable",
            None => "Not checked",
        };
        let proxy_health = app.health;
        let projects = app
            .project_folders
            .iter()
            .enumerate()
            .map(|(index, project)| ProjectEntry {
                index: index as i32,
                name: project.name.clone().into(),
                path: project.path.display().to_string().into(),
            })
            .collect::<Vec<_>>();
        let logs = app
            .log
            .iter()
            .map(|entry| format!("{:?}  {}", entry.stream, entry.message).into())
            .collect::<Vec<SharedString>>();
        let recent_logs = app
            .log
            .iter()
            .rev()
            .take(4)
            .rev()
            .map(|entry| format!("{:?}  {}", entry.stream, entry.message).into())
            .collect::<Vec<SharedString>>();

        ui.set_page(page_name(app.page).into());
        ui.set_version(format!("v{}", env!("CARGO_PKG_VERSION")).into());
        ui.set_vpn_state(vpn_state.into());
        ui.set_vpn_detail(format!("Managed WSL session · {}", app.cfg.distro).into());
        ui.set_proxy_state(proxy_state.into());
        ui.set_proxy_detail("tun0 · Tinyproxy · localhost:8888".into());
        ui.set_tunnel_status(health_label(proxy_health.map(|health| health.tunnel)).into());
        ui.set_proxy_health_status(
            health_label(proxy_health.map(|health| health.tinyproxy)).into(),
        );
        ui.set_port_status(health_label(proxy_health.map(|health| health.windows_port)).into());
        ui.set_logs(ModelRc::new(VecModel::from(logs)));
        ui.set_recent_logs(ModelRc::new(VecModel::from(recent_logs)));
        ui.set_projects(ModelRc::new(VecModel::from(projects)));
        ui.set_busy(app.busy);
        ui.set_starting(app.starting);
        ui.set_stopping(app.stopping);
        ui.set_notice(app.notice.clone().into());
    }
}

fn page_name(page: Page) -> &'static str {
    match page {
        Page::Overview => "overview",
        Page::Vpn => "vpn",
        Page::ChromeDev => "browser",
        Page::Projects => "projects",
        Page::Settings => "settings",
    }
}
