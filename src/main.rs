// Without this, Windows opens a console next to the app in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod action;
mod actions;
mod app;
mod autostart;
mod identity;
mod idle;
mod logging;
mod notifications;
mod overlay;
mod paths;
mod power;
mod settings;
mod state;
mod sys;
mod tray;
mod ui;
mod updater;

use futures::channel::mpsc;
use std::process::ExitCode;

fn main() -> ExitCode {
    if let Some(code) = sys::run_setup() {
        return code;
    }

    let (events, receiver) = mpsc::unbounded();

    let launches = events.clone();
    if !sys::claim_instance(move |event| launches.unbounded_send(event).is_ok()) {
        return ExitCode::SUCCESS;
    }

    logging::init();
    app::run(events, receiver);
    ExitCode::SUCCESS
}
