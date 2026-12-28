use gpui::App;
use std::thread;

use futures::channel::oneshot;

use crate::action::Action;
use crate::{notifications, sys};

/// Runs `action` and notifies the user if it fails.
pub fn run(action: Action, cx: &mut App) {
    log::info!("Running {action:?}");

    // Actions can block for seconds, so they get their own thread instead of a shared worker.
    let (sender, result) = oneshot::channel();
    thread::spawn(move || sender.send(sys::perform(action)));

    cx.spawn(async move |cx| {
        if let Ok(Err(err)) = result.await {
            log::error!("{action:?} failed: {err:#}");
            cx.update(|cx| notifications::failure(action.failure_message(), cx));
        }
    })
    .detach();
}
