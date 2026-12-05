mod cli;
mod native;
mod original;
mod units;

use std::ffi::OsString;
use std::process::ExitCode;

fn main() -> ExitCode {
    original::report_fallbacks();
    let argv: Vec<OsString> = std::env::args_os().collect();
    if std::env::var_os("RUST_ANYTHING_MODE").is_none_or(|mode| mode != "old")
        && let Ok(matches) = cli::command().try_get_matches_from(&argv)
    {
        let (command, sub) = matches.subcommand().unwrap_or((cli::ROOT, &matches));
        if let Some(code) = units::dispatch(command, sub) {
            return code;
        }
    }
    let mut leftover = None;
    if let Some(code) = native::try_run(&argv[1..], &mut leftover) {
        return code;
    }
    if let Some(input) = leftover {
        return original::run_with_stdin(&argv[1..], &input);
    }
    original::run(&argv[1..])
}
