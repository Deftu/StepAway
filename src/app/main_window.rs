use gpui::{App, Entity, Global, WindowHandle};

use crate::state::AppState;
use crate::ui::SettingsWindow;
use crate::updater::Updater;

/// The settings window, which is created when asked for and destroyed when closed.
pub struct MainWindow {
    state: Entity<AppState>,
    updater: Entity<Updater>,
    handle: Option<WindowHandle<SettingsWindow>>,
    opening: bool,
}

impl Global for MainWindow {}

impl MainWindow {
    pub fn register(state: Entity<AppState>, updater: Entity<Updater>, cx: &mut App) {
        cx.set_global(Self {
            state,
            updater,
            handle: None,
            opening: false,
        });
    }

    /// Brings the window to the front, opening it first if needed.
    pub fn show(cx: &mut App) {
        if Self::activate(cx) || cx.global::<Self>().opening {
            return;
        }

        let this = cx.global_mut::<Self>();
        this.opening = true;
        let (state, updater) = (this.state.clone(), this.updater.clone());

        let window = SettingsWindow::open(state, updater, cx);
        cx.spawn(async move |cx| {
            let window = window.await;
            cx.update(|cx| {
                let this = cx.global_mut::<Self>();
                this.opening = false;
                match window {
                    Ok(handle) => {
                        this.handle = Some(handle);
                        cx.activate(true);
                    }
                    Err(err) => log::error!("Failed to open the settings window: {err:#}"),
                }
            });
        })
        .detach();
    }

    /// Returns false when there is no open window to activate.
    fn activate(cx: &mut App) -> bool {
        let Some(handle) = cx.global::<Self>().handle else {
            return false;
        };

        let activated = handle
            .update(cx, |_, window, _| window.activate_window())
            .is_ok();
        if activated {
            cx.activate(true);
        }
        activated
    }
}
