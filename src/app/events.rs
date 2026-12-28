use futures::StreamExt;
use futures::channel::mpsc::UnboundedReceiver;
use gpui::AsyncApp;

use super::main_window::MainWindow;
use super::quit;
use crate::idle::IdleEvent;
use crate::overlay::Overlay;
use crate::{notifications, power};

/// Messages from the tray, the idle worker and other launches, which all live on their own threads.
pub enum AppEvent {
    ShowSettings,
    Quit,
    Idle(IdleEvent),
}

pub async fn handle(mut receiver: UnboundedReceiver<AppEvent>, cx: &mut AsyncApp) {
    let mut overlay = Overlay::default();

    while let Some(event) = receiver.next().await {
        match event {
            AppEvent::ShowSettings => cx.update(MainWindow::show),
            AppEvent::Quit => cx.update(quit),
            AppEvent::Idle(event) => handle_idle(event, &mut overlay, cx).await,
        }
    }
}

async fn handle_idle(event: IdleEvent, overlay: &mut Overlay, cx: &mut AsyncApp) {
    match event {
        IdleEvent::Warning { remaining, action } => overlay.show(remaining, action, cx).await,
        IdleEvent::WarningCancelled => overlay.fade_out(cx),
        IdleEvent::Triggered(action) => {
            overlay.close(cx);
            cx.update(|cx| power::run(action, cx));
        }
        IdleEvent::Returned { minutes_away } => {
            cx.update(|cx| notifications::welcome_back(minutes_away, cx));
        }
    }
}
