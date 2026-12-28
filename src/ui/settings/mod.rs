mod action_select;
mod quick_actions;
mod sections;
mod timeout_input;

use anyhow::Result;
use gpui::{
    App, AppContext, Bounds, Context, Entity, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Render, Styled, Subscription, Task, TitlebarOptions, Window, WindowBounds,
    WindowDecorations, WindowHandle, WindowOptions, div, point, px, size,
};

use super::components::section;
use super::theme::{FONT_SANS, TextStyles, Theme};
use super::title_bar::TitleBar;
use crate::actions::{FocusNext, FocusPrevious};
use crate::identity::{APP_ID, APP_NAME};
use crate::state::AppState;
use crate::updater::Updater;
use action_select::ActionSelect;
use quick_actions::QuickActions;
use timeout_input::TimeoutInput;

pub struct SettingsWindow {
    state: Entity<AppState>,
    title_bar: Entity<TitleBar>,
    quick_actions: Entity<QuickActions>,
    timeout_input: Entity<TimeoutInput>,
    action_select: Entity<ActionSelect>,
    focus: FocusHandle,
    _subscriptions: [Subscription; 2],
}

impl SettingsWindow {
    pub fn open(
        state: Entity<AppState>,
        updater: Entity<Updater>,
        cx: &mut App,
    ) -> Task<Result<WindowHandle<Self>>> {
        let size = size(px(760.), px(670.));
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size, cx))),
            window_min_size: Some(size),
            is_resizable: false,
            titlebar: Some(TitlebarOptions {
                title: Some(APP_NAME.into()),
                appears_transparent: true,
                traffic_light_position: Some(point(px(16.), px(13.))),
            }),
            app_owns_titlebar_drag: true,
            window_decorations: Some(WindowDecorations::Client),
            app_id: Some(APP_ID.into()),
            ..Default::default()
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

        Self {
            title_bar: cx.new(|cx| TitleBar::new(updater, cx)),
            quick_actions: cx.new(|_| QuickActions::default()),
            timeout_input: cx.new(|cx| TimeoutInput::new(state.clone(), window, cx)),
            action_select: cx.new(|cx| ActionSelect::new(state.clone(), window, cx)),
            focus,
            _subscriptions: [
                cx.observe(&state, |_, _, cx| cx.notify()),
                cx.observe_window_appearance(window, |_, window, _| window.refresh()),
            ],
            state,
        }
    }
}

impl Render for SettingsWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(window);

        let content = div()
            .flex()
            .flex_col()
            .gap(px(24.))
            .pt(px(16.))
            .px(px(24.))
            .pb(px(24.))
            .child(section("Quick Actions", theme).child(self.quick_actions.clone()))
            .child(self.render_timer(theme, cx))
            .children(self.render_hold_off(theme, cx))
            .child(self.render_general(theme, cx));

        div()
            .track_focus(&self.focus)
            .on_action(|_: &FocusNext, window, cx| window.focus_next(cx))
            .on_action(|_: &FocusPrevious, window, cx| window.focus_prev(cx))
            .size_full()
            .flex()
            .flex_col()
            .bg(theme.background_app)
            .font_family(FONT_SANS)
            .body_base()
            .text_color(theme.text_primary)
            .child(self.title_bar.clone())
            .child(content)
    }
}
