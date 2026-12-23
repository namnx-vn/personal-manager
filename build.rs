fn main() {
    if let Err(error) = slint_build::compile("ui/app-window.slint") {
        eprintln!("Could not compile Slint UI: {error}");
        std::process::exit(1);
    }
}
