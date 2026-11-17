mod app;
mod app_state;
mod config;
mod features;
mod infra;
mod shared;
mod startup;

use std::process::ExitCode;

fn main() -> ExitCode {
    match startup::run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{}", error.report());
            ExitCode::FAILURE
        }
    }
}
