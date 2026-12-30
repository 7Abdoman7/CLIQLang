use std::ffi::OsString;
use std::process::ExitCode;

/// `cliq ... | head` closes the pipe early: stop quietly, with the usual status for that,
/// instead of reporting the failed print as a crash.
fn quiet_on_closed_pipe() {
    let report = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let said = info.payload().downcast_ref::<String>();
        // Unix says "Broken pipe", Windows error 232 or 109
        if said.is_some_and(|s| {
            s.starts_with("failed printing to std")
                && ["Broken pipe", "os error 232", "os error 109"]
                    .iter()
                    .any(|e| s.contains(e))
        }) {
            std::process::exit(141);
        }
        report(info);
    }));
}

fn main() -> ExitCode {
    quiet_on_closed_pipe();
    let argv: Vec<OsString> = std::env::args_os().skip(1).collect();
    cliq::run(&argv)
}
