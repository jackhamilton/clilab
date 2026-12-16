use owo_colors::OwoColorize;

pub fn print_version() {
    println!(
        "{} v{} by {}",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION").yellow(),
        env!("CARGO_PKG_AUTHORS"),
    )
}
