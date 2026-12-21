use super::process::ProcessSpec;

pub(crate) fn command(distro: &str) -> ProcessSpec {
    ProcessSpec::new("wsl.exe")
        .args(["-d", distro, "-u", "root", "--exec"])
        .windows_creation_flags(0x08000000)
}
