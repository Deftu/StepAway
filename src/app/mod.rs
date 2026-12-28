mod events;
mod fonts;
mod main_window;

use futures::channel::mpsc::{UnboundedReceiver, UnboundedSender};
use gpui::{App, AppContext, KeyBinding, QuitMode};

use crate::actions::{FocusNext, FocusPrevious, Quit};
use crate::identity::{APP_ID, APP_NAME};
use crate::idle;
use crate::state::AppState;
use crate::sys;
use crate::tray::Tray;
use crate::updater::Updater;

pub use events::AppEvent;
use main_window::MainWindow;

/// Starts the app in the tray without opening its window.
pub const MINIMIZED_FLAG: &str = "--minimized";

pub fn run(events: UnboundedSender<AppEvent>, receiver: UnboundedReceiver<AppEvent>) {
    let start_minimized = std::env::args().any(|arg| arg == MINIMIZED_FLAG);

    // The app lives in the tray, so closing the last window must not end it.
    let application = gpui_platform::application().with_quit_mode(QuitMode::Explicit);
    application.on_reopen(MainWindow::show);
    application.run(move |cx| {
        cx.set_app_identity(APP_ID, APP_NAME);
        fonts::load(cx);
        bind_actions(cx);

        let state = cx.new(AppState::new);
        let updater = cx.new(|cx| Updater::new(state.clone(), cx));

        let idle_events = events.clone();
        idle::start_worker(state.read(cx).shared_settings(), move |event| {
            idle_events.unbounded_send(AppEvent::Idle(event)).is_ok()
        });

        Tray::install(events, cx);
        MainWindow::register(state, updater, cx);
        cx.spawn(async move |cx| events::handle(receiver, cx).await)
            .detach();

        if !start_minimized {
            MainWindow::show(cx);
        }
    });
}

fn bind_actions(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("tab", FocusNext, None),
        KeyBinding::new("shift-tab", FocusPrevious, None),
    ]);
    cx.on_action(|_: &Quit, cx| quit(cx));
    sys::install_app_menu(cx);
}

fn quit(cx: &mut App) {
    let tray = Tray::take(cx);
    cx.spawn(async move |cx| {
        // Windows keeps showing the icon after the process ends unless it is removed first. That
        // sends messages to the open window, which fail while the app is borrowed.
        drop(tray);
        cx.update(|cx| cx.quit());
    })
    .detach();
}
