mod bootstrap;
pub(crate) mod ui;

use crate::{
    core::cancellation::CancellationToken,
    features::{
        browser::BrowserPort,
        network::{ConnectionState, NetworkEvent, NetworkHealth, NetworkPort},
        projects::{ProjectEditor, ProjectFolder, ProjectsPort},
    },
    security::CredentialPort,
    settings::{Config, SettingsPort},
};
use std::{
    sync::{mpsc, Arc},
    thread,
    time::Instant,
};
use zeroize::Zeroizing;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Overview,
    Vpn,
    ChromeDev,
    Settings,
    Projects,
}

enum AppEvent {
    ConnectFinished {
        distro: String,
        result: Result<(), String>,
    },
}

pub(crate) struct App {
    cfg: Config,
    password: Zeroizing<String>,
    page: Page,
    state: ConnectionState,
    log: Vec<crate::features::network::NetworkLogEntry>,
    tx: mpsc::Sender<NetworkEvent>,
    rx: mpsc::Receiver<NetworkEvent>,
    app_tx: mpsc::Sender<AppEvent>,
    app_rx: mpsc::Receiver<AppEvent>,
    busy: bool,
    starting: bool,
    stopping: bool,
    active_distro: String,
    notice: String,
    health: Option<NetworkHealth>,
    checking: bool,
    last_check: Instant,
    check_cancellation: CancellationToken,
    settings: Arc<dyn SettingsPort>,
    credentials: Arc<dyn CredentialPort>,
    network: Arc<dyn NetworkPort>,
    browser: Box<dyn BrowserPort>,
    projects: Box<dyn ProjectsPort>,
    project_folders: Vec<ProjectFolder>,
}

impl App {
    pub(crate) fn new(
        settings: Arc<dyn SettingsPort>,
        credentials: Arc<dyn CredentialPort>,
        network: Arc<dyn NetworkPort>,
        browser: Box<dyn BrowserPort>,
        projects: Box<dyn ProjectsPort>,
    ) -> Self {
        let cfg = settings.load();
        let (tx, rx) = mpsc::channel();
        let (app_tx, app_rx) = mpsc::channel();
        let mut app = Self {
            cfg,
            password: Zeroizing::new(String::new()),
            page: Page::Overview,
            state: ConnectionState::Disconnected,
            log: vec![],
            tx,
            rx,
            app_tx,
            app_rx,
            busy: false,
            starting: false,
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
            projects,
            project_folders: Vec::new(),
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
        if self.busy || self.stopping || self.starting {
            return;
        }
        if self.cfg.username.trim().is_empty()
            || self.cfg.distro.trim().is_empty()
            || self.cfg.profile.trim().is_empty()
            || self.cfg.profile.contains("REPLACE_ME")
        {
            self.notice = "Set username and Linux profile path first".into();
            return;
        }
        if self.cfg.username.contains(&['\n', '\r', '\0'][..]) {
            self.notice = "Newlines and NUL bytes in credentials are unsupported".into();
            return;
        }

        let settings = Arc::clone(&self.settings);
        let credentials = Arc::clone(&self.credentials);
        let network = Arc::clone(&self.network);
        let config = self.cfg.clone();
        let password = Zeroizing::new(std::mem::take(&mut *self.password));
        let network_events = self.tx.clone();
        let app_events = self.app_tx.clone();
        let distro = config.distro.clone();
        self.health = None;
        self.busy = true;
        self.starting = true;
        self.state = ConnectionState::Connecting;
        self.notice.clear();

        let result = thread::Builder::new()
            .name("personal-manager-connect".into())
            .spawn(move || {
                let result = (|| -> Result<(), String> {
                    let mut password = password;
                    if !password.is_empty() {
                        credentials.save_password(&mut password)?;
                    }
                    settings.save(&config)?;
                    let stored_password = Zeroizing::new(credentials.get_password()?);
                    if stored_password.contains(&['\n', '\r', '\0'][..]) {
                        return Err("Newlines and NUL bytes in credentials are unsupported".into());
                    }
                    network
                        .connect(
                            &config.distro,
                            &config.profile,
                            &config.username,
                            stored_password.as_str(),
                            network_events,
                        )
                        .map_err(|error| error.to_string())
                })();
                let _ = app_events.send(AppEvent::ConnectFinished { distro, result });
            });

        if let Err(error) = result {
            self.starting = false;
            self.busy = false;
            self.state = ConnectionState::Disconnected;
            self.notice = format!("Could not start connection worker: {error}");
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
        if self.stopping || self.starting {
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

    fn load_projects(&mut self) {
        match self.projects.list_projects() {
            Ok(projects) => {
                self.project_folders = projects;
                self.notice.clear();
            }
            Err(error) => self.notice = error,
        }
    }

    fn open_project(&mut self, index: usize, editor: ProjectEditor) {
        if let Some(project) = self.project_folders.get(index) {
            if let Err(error) = self.projects.open_project(&project.path, editor) {
                self.notice = error;
            }
        }
    }

    fn update_events(&mut self) -> bool {
        let mut changed = false;
        while let Ok(event) = self.app_rx.try_recv() {
            changed = true;
            match event {
                AppEvent::ConnectFinished { distro, result } => {
                    self.starting = false;
                    match result {
                        Ok(()) => self.active_distro = distro,
                        Err(error) => {
                            self.busy = false;
                            self.state = ConnectionState::Disconnected;
                            self.health = None;
                            self.notice = error;
                        }
                    }
                }
            }
        }
        while let Ok(event) = self.rx.try_recv() {
            changed = true;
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
        changed
    }

    fn update_events_and_checks(&mut self) -> bool {
        let changed = self.update_events();
        if self.busy
            && !self.stopping
            && !self.starting
            && !self.checking
            && self.last_check.elapsed().as_secs() >= 3
        {
            self.check();
        }
        changed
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

    struct FakeProjects;

    impl crate::features::projects::ProjectsPort for FakeProjects {
        fn list_projects(&self) -> Result<Vec<crate::features::projects::ProjectFolder>, String> {
            Ok(Vec::new())
        }

        fn open_project(
            &self,
            _: &std::path::Path,
            _: crate::features::projects::ProjectEditor,
        ) -> Result<(), String> {
            Ok(())
        }
    }

    fn test_app(config: Config, network_calls: Arc<AtomicUsize>) -> App {
        App::new(
            Arc::new(FakeSettings(config)),
            Arc::new(FakeCredentials),
            Arc::new(FakeNetwork(network_calls)),
            Box::new(FakeBrowser),
            Box::new(FakeProjects),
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
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        while app.starting && std::time::Instant::now() < deadline {
            app.update_events();
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        app.update_events();
        assert!(!app.starting);
        assert_eq!(network_calls.load(Ordering::SeqCst), 1);
        assert!(app.busy);
        assert_eq!(
            app.state,
            crate::features::network::ConnectionState::Connecting
        );
    }
}
