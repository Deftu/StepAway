mod warning;

use gpui::{AsyncApp, WindowHandle};

use crate::action::Action;
use warning::Warning;

/// Owns the countdown window, which only exists while a warning is up.
#[derive(Default)]
pub struct Overlay {
    window: Option<WindowHandle<Warning>>,
}

impl Overlay {
    pub async fn show(&mut self, remaining: u64, action: Action, cx: &mut AsyncApp) {
        let updated = self.window.is_some_and(|window| {
            window
                .update(cx, |warning, _, cx| warning.count(remaining, action, cx))
                .is_ok()
        });
        if updated {
            return;
        }

        match Warning::open(remaining, action, cx).await {
            Ok(window) => self.window = Some(window),
            Err(err) => log::error!("Failed to open the warning overlay: {err:#}"),
        }
    }

    pub fn fade_out(&mut self, cx: &mut AsyncApp) {
        if let Some(window) = self.window {
            let _ = window.update(cx, |warning, window, cx| warning.fade_out(window, cx));
        }
    }

    pub fn close(&mut self, cx: &mut AsyncApp) {
        if let Some(window) = self.window.take() {
            let _ = window.update(cx, |_, window, _| window.remove_window());
        }
    }
}
