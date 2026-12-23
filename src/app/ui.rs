mod controller;

slint::include_modules!();

pub(crate) fn run() -> Result<(), Box<dyn std::error::Error>> {
    let ui = MainWindow::new()?;
    controller::run(super::create_app(), ui)
}
