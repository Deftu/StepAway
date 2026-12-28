mod controls;
mod page;
mod pages;
mod sidebar;

use anyhow::Result;
use gpui::{
    Animation, AnimationExt, AnyElement, App, AppContext, Context, Entity, FocusHandle,
    IntoElement, ParentElement, Render, Styled, Subscription, Task, Window, WindowHandle,
    WindowOptions,
};

use super::shell;
use super::theme::{BASE, Theme, ease};
use crate::identity::{APP_ID, APP_NAME};
use crate::state::AppState;
use crate::updater::Updater;
use page::Page;
use pages::{GeneralPage, HoldOffPage, TimerPage};
use sidebar::Sidebar;

pub struct SettingsWindow {
    sidebar: Entity<Sidebar>,
    timer: Entity<TimerPage>,
    hold_off: Entity<HoldOffPage>,
    general: Entity<GeneralPage>,
    focus: FocusHandle,
    _subscriptions: [Subscription; 2],
}

impl SettingsWindow {
    pub fn open(
        state: Entity<AppState>,
        updater: Entity<Updater>,
        cx: &mut App,
    ) -> Task<Result<WindowHandle<Self>>> {
        let options = WindowOptions {
            app_id: Some(APP_ID.into()),
            ..shell::window_options(APP_NAME, cx)
        };
        cx.open_window(options, |window, cx| {
            cx.new(|cx| Self::new(state, updater, window, cx))
        })
    }

    fn new(
        state: Entity<AppState>,
        updater: Entity<Updater>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        // Focus starts on the window itself, so that Tab reaches the first control.
        let focus = cx.focus_handle();
        window.focus(&focus, cx);

        let sidebar = cx.new(|cx| Sidebar::new(updater.clone(), cx));
        Self {
            _subscriptions: [
                cx.observe(&sidebar, |_, _, cx| cx.notify()),
                cx.observe_window_appearance(window, |_, window, _| window.refresh()),
            ],
            sidebar,
            timer: cx.new(|cx| TimerPage::new(state.clone(), window, cx)),
            hold_off: cx.new(|cx| HoldOffPage::new(state.clone(), cx)),
            general: cx.new(|cx| GeneralPage::new(state, updater, cx)),
            focus,
        }
    }
}

impl Render for SettingsWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(window);
        let selected = self.sidebar.read(cx).selected();

        let content: AnyElement = match selected {
            Page::Timer => self.timer.clone().into_any_element(),
            Page::HoldOff => self.hold_off.clone().into_any_element(),
            Page::General => self.general.clone().into_any_element(),
        };
        let page = shell::page(selected.title(), &theme)
            .child(content)
            .with_animation(
                selected.title(),
                Animation::new(BASE).with_easing(ease),
                |page, progress| page.opacity(progress),
            );

        shell::frame(&self.focus, &theme)
            .child(shell::title_bar(Some(shell::brand(&theme)), true, &theme))
            .child(shell::body(
                self.sidebar.clone(),
                shell::sheet(&theme).child(page),
            ))
    }
}
