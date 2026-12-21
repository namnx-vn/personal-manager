mod bootstrap;
pub(crate) mod ui;

use crate::{
    core::cancellation::CancellationToken,
    features::{
        browser::BrowserPort,
        network::{ConnectionState, NetworkEvent, NetworkHealth, NetworkPort},
    },
    security::CredentialPort,
    settings::{Config, SettingsPort},
};
use eframe::egui;
use std::{sync::mpsc, time::Instant};
use zeroize::Zeroizing;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Overview,
    Vpn,
    ChromeDev,
    Settings,
}

pub(crate) struct App {
    cfg: Config,
    password: Zeroizing<String>,
    page: Page,
    state: ConnectionState,
    log: Vec<crate::features::network::NetworkLogEntry>,
    tx: mpsc::Sender<NetworkEvent>,
    rx: mpsc::Receiver<NetworkEvent>,
    busy: bool,
    stopping: bool,
    active_distro: String,
    notice: String,
    health: Option<NetworkHealth>,
    checking: bool,
    last_check: Instant,
    check_cancellation: CancellationToken,
    settings: Box<dyn SettingsPort>,
    credentials: Box<dyn CredentialPort>,
    network: Box<dyn NetworkPort>,
    browser: Box<dyn BrowserPort>,
}

impl App {
    pub(crate) fn new(
        settings: Box<dyn SettingsPort>,
        credentials: Box<dyn CredentialPort>,
        network: Box<dyn NetworkPort>,
        browser: Box<dyn BrowserPort>,
    ) -> Self {
        let cfg = settings.load();
        let (tx, rx) = mpsc::channel();
        let mut app = Self {
            cfg,
            password: Zeroizing::new(String::new()),
            page: Page::Overview,
            state: ConnectionState::Disconnected,
            log: vec![],
            tx,
            rx,
            busy: false,
            stopping: false,
            active_distro: String::new(),
            notice: String::new(),
            health: None,
            checking: false,
            last_check: Instant::now(),
            check_cancellation: CancellationToken::default(),
            settings,
            credentials,
            network,
            browser,
        };
        if app.cfg.auto {
            app.connect();
        }
        app
    }

    fn save(&mut self) -> Result<(), String> {
        if !self.password.is_empty() {
            self.credentials.save_password(&mut self.password)?;
        }
        self.settings.save(&self.cfg)
    }

    fn connect(&mut self) {
        if self.busy || self.stopping {
            return;
        }
        let result = (|| -> Result<(), String> {
            if self.cfg.username.trim().is_empty()
                || self.cfg.distro.trim().is_empty()
                || self.cfg.profile.trim().is_empty()
                || self.cfg.profile.contains("REPLACE_ME")
            {
                return Err("Set username and Linux profile path first".into());
            }
            self.save()?;
            let password = Zeroizing::new(self.credentials.get_password()?);
            if password.contains(&['\n', '\r', '\0'][..])
                || self.cfg.username.contains(&['\n', '\r', '\0'][..])
            {
                return Err("Newlines and NUL bytes in credentials are unsupported".into());
            }
            self.network
                .connect(
                    &self.cfg.distro,
                    &self.cfg.profile,
                    &self.cfg.username,
                    password.as_str(),
                    self.tx.clone(),
                )
                .map_err(|error| error.to_string())?;
            self.active_distro = self.cfg.distro.clone();
            self.health = None;
            self.busy = true;
            self.state = ConnectionState::Connecting;
            Ok(())
        })();
        if let Err(error) = result {
            self.notice = error;
        }
    }

    fn check(&mut self) {
        if self.checking {
            return;
        }
        self.checking = true;
        self.last_check = Instant::now();
        self.check_cancellation = CancellationToken::default();
        self.network.check(
            &self.active_distro,
            self.tx.clone(),
            self.check_cancellation.clone(),
        );
    }

    fn stop(&mut self) {
        if self.stopping {
            return;
        }
        self.stopping = true;
        self.state = ConnectionState::Disconnecting;
        self.check_cancellation.cancel();
        let distro = if self.active_distro.is_empty() {
            &self.cfg.distro
        } else {
            &self.active_distro
        };
        self.network.stop(distro, self.tx.clone());
    }

    fn open_chrome_dev(&mut self) {
        self.notice = match self.browser.open_chrome_dev() {
            Ok(()) => "Chrome Dev launched (web security disabled)".into(),
            Err(error) => error,
        };
    }

    fn update_events(&mut self) {
        while let Ok(event) = self.rx.try_recv() {
            match event {
                NetworkEvent::Line(entry) => {
                    self.state.observe_log_line(&entry.message, self.stopping);
                    self.log.push(entry);
                    if self.log.len() > 500 {
                        self.log.remove(0);
                    }
                }
                NetworkEvent::Health(health) => {
                    self.checking = false;
                    if self.busy && !self.stopping {
                        self.health = Some(health);
                    }
                }
                NetworkEvent::End(message) => {
                    self.health = None;
                    self.busy = false;
                    self.state = ConnectionState::Disconnected;
                    self.log.push(crate::features::network::NetworkLogEntry {
                        stream: crate::features::network::OutputStream::Stdout,
                        message,
                    });
                }
                NetworkEvent::Stop(message) => {
                    self.stopping = false;
                    self.notice = message;
                    if !self.busy {
                        self.state = ConnectionState::Disconnected;
                    }
                }
            }
        }
    }

    fn render(&mut self, ctx: &egui::Context) {
        self.update_events();
        if self.busy && !self.stopping && !self.checking && self.last_check.elapsed().as_secs() >= 3
        {
            self.check();
        }

        self.show_topbar(ctx);
        self.show_sidebar(ctx);
        self.show_statusbar(ctx);
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(ui::BG)
                    .inner_margin(egui::Margin::symmetric(28, 24)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| match self.page {
                        Page::Overview => self.show_overview_page(ui),
                        Page::Vpn => self.show_vpn_page(ui),
                        Page::ChromeDev => self.show_chrome_page(ui),
                        Page::Settings => self.show_settings_page(ui),
                    });
            });

        ctx.request_repaint_after(std::time::Duration::from_millis(250));
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.render(ctx);
    }
}

pub(crate) use bootstrap::create_app;

#[cfg(test)]
mod tests {
    use super::App;
    use crate::{
        features::network::{NetworkError, NetworkEvent, NetworkPort},
        security::CredentialPort,
        settings::{Config, SettingsPort},
    };
    use std::sync::{
        atomic::{AtomicUsize, Ordering},
        mpsc, Arc,
    };
    use zeroize::Zeroize;

    struct FakeSettings(Config);

    impl SettingsPort for FakeSettings {
        fn load(&self) -> Config {
            Config {
                distro: self.0.distro.clone(),
                profile: self.0.profile.clone(),
                username: self.0.username.clone(),
                auto: self.0.auto,
            }
        }

        fn save(&self, _: &Config) -> Result<(), String> {
            Ok(())
        }
    }

    struct FakeCredentials;

    impl CredentialPort for FakeCredentials {
        fn save_password(&self, password: &mut String) -> Result<(), String> {
            password.zeroize();
            Ok(())
        }

        fn get_password(&self) -> Result<String, String> {
            Ok("synthetic-password".into())
        }

        fn delete_password(&self) -> Result<(), String> {
            Ok(())
        }
    }

    struct FakeNetwork(Arc<AtomicUsize>);

    impl NetworkPort for FakeNetwork {
        fn connect(
            &self,
            _: &str,
            _: &str,
            _: &str,
            _: &str,
            _: mpsc::Sender<NetworkEvent>,
        ) -> Result<(), NetworkError> {
            self.0.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }

        fn check(
            &self,
            _: &str,
            _: mpsc::Sender<NetworkEvent>,
            _: crate::core::cancellation::CancellationToken,
        ) {
        }

        fn stop(&self, _: &str, _: mpsc::Sender<NetworkEvent>) {}
    }

    struct FakeBrowser;

    impl crate::features::browser::BrowserPort for FakeBrowser {
        fn open_chrome_dev(&self) -> Result<(), String> {
            Ok(())
        }
    }

    fn test_app(config: Config, network_calls: Arc<AtomicUsize>) -> App {
        App::new(
            Box::new(FakeSettings(config)),
            Box::new(FakeCredentials),
            Box::new(FakeNetwork(network_calls)),
            Box::new(FakeBrowser),
        )
    }

    #[test]
    fn invalid_profile_does_not_start_network_service() {
        let network_calls = Arc::new(AtomicUsize::new(0));
        let mut app = test_app(Config::default(), Arc::clone(&network_calls));
        app.connect();
        assert_eq!(network_calls.load(Ordering::SeqCst), 0);
        assert!(!app.busy);
    }

    #[test]
    fn valid_connect_uses_injected_network_port() {
        let network_calls = Arc::new(AtomicUsize::new(0));
        let config = Config {
            distro: "Synthetic-WSL".into(),
            profile: "/synthetic/company.ovpn".into(),
            username: "synthetic-user".into(),
            auto: false,
        };
        let mut app = test_app(config, Arc::clone(&network_calls));
        app.connect();
        assert_eq!(network_calls.load(Ordering::SeqCst), 1);
        assert!(app.busy);
        assert_eq!(
            app.state,
            crate::features::network::ConnectionState::Connecting
        );
    }
}
