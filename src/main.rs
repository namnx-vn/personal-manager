#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use eframe::egui;
use serde::{Deserialize, Serialize};
use std::{
    io::{BufRead, BufReader, Write},
    path::PathBuf,
    process::{Command, Stdio},
    sync::mpsc,
    thread,
};
use zeroize::Zeroize;
const SERVICE: &str = "PersonalVPNManager";
const START: &str = include_str!("../start.sh");
const STOP: &str = include_str!("../stop.sh");
#[derive(Serialize, Deserialize)]
#[serde(default)]
struct Config {
    distro: String,
    profile: String,
    username: String,
    auto: bool,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            distro: "Ubuntu-24.04".into(),
            profile: "/home/REPLACE_ME/vpn/company.ovpn".into(),
            username: String::new(),
            auto: false,
        }
    }
}
fn path() -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_else(|| ".".into()))
        .join(SERVICE)
        .join("config.json")
}
fn entry() -> Result<keyring::Entry, String> {
    keyring::Entry::new(SERVICE, "vpn-password").map_err(|e| e.to_string())
}
fn wsl(distro: &str) -> Command {
    let mut c = Command::new("wsl.exe");
    c.args(["-d", distro, "-u", "root", "--exec"]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x08000000);
    }
    c
}
enum Event {
    Line(String),
    End(String),
    Stop(String),
    Health(bool, bool, bool),
}
struct App {
    cfg: Config,
    password: String,
    state: String,
    log: Vec<String>,
    tx: mpsc::Sender<Event>,
    rx: mpsc::Receiver<Event>,
    busy: bool,
    stopping: bool,
    active_distro: String,
    notice: String,
    health: Option<(bool, bool, bool)>,
    checking: bool,
    last_check: std::time::Instant,
}
impl App {
    fn new() -> Self {
        let cfg = std::fs::read(path())
            .ok()
            .and_then(|v| serde_json::from_slice::<Config>(&v).ok())
            .unwrap_or_default();
        let (tx, rx) = mpsc::channel();
        let mut a = Self {
            cfg,
            password: String::new(),
            state: "Disconnected".into(),
            log: vec![],
            tx,
            rx,
            busy: false,
            stopping: false,
            active_distro: String::new(),
            notice: String::new(),
            health: None,
            checking: false,
            last_check: std::time::Instant::now(),
        };
        if a.cfg.auto {
            a.connect();
        }
        a
    }
    fn save(&mut self) -> Result<(), String> {
        if !self.password.is_empty() {
            entry()?
                .set_password(&self.password)
                .map_err(|e| e.to_string())?;
            self.password.zeroize();
        }
        let p = path();
        std::fs::create_dir_all(p.parent().unwrap()).map_err(|e| e.to_string())?;
        std::fs::write(
            p,
            serde_json::to_vec_pretty(&self.cfg).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())
    }
    fn connect(&mut self) {
        if self.busy || self.stopping {
            return;
        }
        let result = (|| -> Result<(), String> {
            if self.cfg.username.is_empty() || self.cfg.profile.contains("REPLACE_ME") {
                return Err("Set username and Linux profile path first".into());
            }
            self.save()?;
            let mut pw = entry()?.get_password().map_err(|e| e.to_string())?;
            if pw.contains(&['\n', '\r'][..]) || self.cfg.username.contains(&['\n', '\r'][..]) {
                pw.zeroize();
                return Err("Newlines in credentials are unsupported".into());
            }
            let mut child = wsl(&self.cfg.distro)
                .args(["bash", "-c", START, "vpn-manager", &self.cfg.profile])
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .map_err(|e| e.to_string())?;
            let mut input = child.stdin.take().unwrap();
            let sent = writeln!(input, "{}\n{}", self.cfg.username, pw);
            pw.zeroize();
            drop(input);
            if let Err(e) = sent {
                let _ = child.kill();
                return Err(e.to_string());
            }
            let tx = self.tx.clone();
            let err = child.stderr.take().unwrap();
            let out = child.stdout.take().unwrap();
            let t = tx.clone();
            thread::spawn(move || {
                for l in BufReader::new(err).lines().map_while(Result::ok) {
                    let _ = t.send(Event::Line(l));
                }
            });
            thread::spawn(move || {
                for l in BufReader::new(out).lines().map_while(Result::ok) {
                    let _ = tx.send(Event::Line(l));
                }
                let _ = tx.send(Event::End(format!("{:?}", child.wait())));
            });
            self.active_distro = self.cfg.distro.clone();
            self.health = None;
            self.busy = true;
            self.state = "Connecting".into();
            Ok(())
        })();
        if let Err(e) = result {
            self.notice = e;
        }
    }
    fn check(&mut self) {
        if self.checking {
            return;
        }
        self.checking = true;
        self.last_check = std::time::Instant::now();
        let tx = self.tx.clone();
        let d = self.active_distro.clone();
        thread::spawn(move || {
            let r=wsl(&d).args(["bash","-c","ip -o addr show dev tun0 2>/dev/null | grep -q ' inet ' && echo TUN; service tinyproxy status >/dev/null 2>&1 && echo PROXY"]).output();
            let out = r
                .ok()
                .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
                .unwrap_or_default();
            let port = std::net::TcpStream::connect_timeout(
                &std::net::SocketAddr::from(([127, 0, 0, 1], 8888)),
                std::time::Duration::from_secs(2),
            )
            .is_ok();
            let _ = tx.send(Event::Health(
                out.lines().any(|l| l.trim() == "TUN"),
                out.lines().any(|l| l.trim() == "PROXY"),
                port,
            ));
        });
    }
    fn stop(&mut self) {
        if self.stopping {
            return;
        }
        self.stopping = true;
        self.state = "Disconnecting".into();
        let tx = self.tx.clone();
        let d = if self.active_distro.is_empty() {
            self.cfg.distro.clone()
        } else {
            self.active_distro.clone()
        };
        thread::spawn(move || {
            let r = wsl(&d).args(["bash", "-c", STOP]).output();
            let msg = match r {
                Ok(o) if o.status.success() => "Stop requested".into(),
                Ok(o) => format!("Stop failed: {}", String::from_utf8_lossy(&o.stderr)),
                Err(e) => e.to_string(),
            };
            let _ = tx.send(Event::Stop(msg));
        });
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        while let Ok(e) = self.rx.try_recv() {
            match e {
                Event::Line(l) => {
                    if l.contains("Initialization Sequence Completed") && !self.stopping {
                        self.state = "Connected (OpenVPN reported)".into();
                    }
                    if l.contains("AUTH_FAILED")
                        || l.contains("SIGUSR1")
                        || l.contains("Inactivity timeout")
                    {
                        self.state = "VPN interrupted / authentication failed".into();
                    }
                    self.log.push(l);
                    if self.log.len() > 500 {
                        self.log.remove(0);
                    }
                }
                Event::Health(t, p, w) => {
                    self.checking = false;
                    if self.busy && !self.stopping {
                        self.health = Some((t, p, w));
                    }
                }
                Event::End(s) => {
                    self.health = None;
                    self.busy = false;
                    self.state = "Disconnected".into();
                    self.log.push(s);
                }
                Event::Stop(s) => {
                    self.stopping = false;
                    self.notice = s;
                    if !self.busy {
                        self.state = "Disconnected".into();
                    }
                }
            }
        }
        if self.busy && !self.stopping && !self.checking && self.last_check.elapsed().as_secs() >= 3
        {
            self.check();
        }
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Personal VPN Manager");
            let ready = self.state == "Connected (OpenVPN reported)";
            let color = if ready {
                egui::Color32::GREEN
            } else if self.busy {
                egui::Color32::YELLOW
            } else {
                egui::Color32::GRAY
            };
            ui.colored_label(color, &self.state);
            if let Some((t, p, w)) = self.health {
                for (name, ok) in [
                    ("VPN tunnel (tun0)", t),
                    ("Tinyproxy service", p),
                    ("Windows proxy port", w),
                ] {
                    ui.colored_label(
                        if ok {
                            egui::Color32::GREEN
                        } else {
                            egui::Color32::RED
                        },
                        format!("{}: {}", name, if ok { "OK" } else { "Unavailable" }),
                    );
                }
                if ready && t && p && w {
                    ui.colored_label(egui::Color32::GREEN, "VPN and proxy checks passed");
                } else {
                    ui.colored_label(egui::Color32::YELLOW, "Connection not fully verified");
                }
            } else {
                ui.label("Health checks pending / inactive");
            }
            ui.label("Internal network: not tested");
            ui.separator();
            ui.add_enabled_ui(!self.busy && !self.stopping, |ui| {
                ui.label("WSL distribution");
                ui.text_edit_singleline(&mut self.cfg.distro);
                ui.label("Trusted Linux .ovpn path");
                ui.text_edit_singleline(&mut self.cfg.profile);
                ui.label("VPN username");
                ui.text_edit_singleline(&mut self.cfg.username);
                ui.label("Password");
                ui.add(egui::TextEdit::singleline(&mut self.password).password(true));
                ui.checkbox(&mut self.cfg.auto, "Connect automatically when app opens");
                if ui.button("Save settings").clicked() {
                    self.notice = match self.save() {
                        Ok(()) => "Saved".into(),
                        Err(e) => e,
                    };
                }
                if ui.button("Delete saved password").clicked() {
                    self.password.zeroize();
                    self.notice = match entry()
                        .and_then(|e| e.delete_credential().map_err(|e| e.to_string()))
                    {
                        Ok(()) => "Deleted".into(),
                        Err(e) => e,
                    };
                }
            });
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(!self.busy && !self.stopping, egui::Button::new("Connect"))
                    .clicked()
                {
                    self.connect();
                }
                if ui
                    .add_enabled(
                        !self.stopping,
                        egui::Button::new("Disconnect / stop managed VPN"),
                    )
                    .clicked()
                {
                    self.stop();
                }
            });
            ui.label(&self.notice);
            ui.label("Chrome HTTP proxy: 127.0.0.1:8888 (FoxyProxy)");
            ui.separator();
            egui::ScrollArea::vertical()
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    for l in &self.log {
                        ui.monospace(l);
                    }
                });
        });
        ctx.request_repaint_after(std::time::Duration::from_millis(250));
    }
}
fn main() -> eframe::Result<()> {
    eframe::run_native(
        "Personal VPN Manager",
        eframe::NativeOptions::default(),
        Box::new(|_| Ok(Box::new(App::new()))),
    )
}
