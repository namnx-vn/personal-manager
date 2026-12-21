use crate::platform::process::{self, ProcessSpec};
use std::process::Stdio;

const CHROME: &str = r"C:\Program Files\Google\Chrome\Application\chrome.exe";
const CHROME_ARGS: [&str; 2] = ["--disable-web-security", r"--user-data-dir=C:\chrome-dev"];

pub(crate) trait BrowserPort {
    fn open_chrome_dev(&self) -> Result<(), String>;
}

#[derive(Default)]
pub(crate) struct ChromeDevLauncher;

impl BrowserPort for ChromeDevLauncher {
    fn open_chrome_dev(&self) -> Result<(), String> {
        process::spawn(
            ProcessSpec::new(CHROME).args(CHROME_ARGS),
            Stdio::inherit(),
            Stdio::inherit(),
            Stdio::inherit(),
        )
        .map(|_| ())
        .map_err(|error| format!("Could not launch Chrome Dev: {error}"))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn dev_profile_keeps_the_existing_security_warning_flag() {
        assert!(super::CHROME_ARGS.contains(&"--disable-web-security"));
        assert!(super::CHROME_ARGS.contains(&r"--user-data-dir=C:\chrome-dev"));
    }
}
