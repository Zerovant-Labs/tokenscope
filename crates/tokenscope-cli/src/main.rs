//! `tokenscope` binary entry point.

struct QuietRuntimeLogger;

impl log::Log for QuietRuntimeLogger {
    fn enabled(&self, _: &log::Metadata<'_>) -> bool {
        false
    }

    fn log(&self, _: &log::Record<'_>) {}

    fn flush(&self) {}
}

fn main() {
    if std::env::var_os("RUST_LOG").is_none() {
        let _ = log::set_logger(&QuietRuntimeLogger);
    }

    let code = tokenscope_cli::run(
        std::env::args_os(),
        &mut std::io::stdout(),
        &mut std::io::stderr(),
    );
    std::process::exit(code);
}
