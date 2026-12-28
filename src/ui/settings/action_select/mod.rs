mod menu;

use gpui::{
    AnimationExt, App, Bounds, Context, Entity, FocusHandle, Focusable, InteractiveElement,
    IntoElement, KeyDownEvent, MouseButton, ParentElement, Pixels, Render, Role, SpringAnimation,
    SpringConfig, StatefulInteractiveElement, Styled, Subscription, Transformation, Window, canvas,
    div, percentage, prelude::FluentBuilder, px,
};

use crate::action::Action;
use crate::state::AppState;
use crate::ui::components::{Icon, icon};
use crate::ui::theme::{CONTROL_MD, RADIUS_MD, TextStyles, Theme};

/// Dropdown for the action that runs on timeout.
pub struct ActionSelect {
    state: Entity<AppState>,
    /// Index of the highlighted option while the menu is open.
    highlighted: Option<usize>,
    trigger_bounds: Bounds<Pixels>,
    focus: FocusHandle,
    _subscriptions: [Subscription; 2],
}

impl ActionSelect {
    pub fn new(state: Entity<AppState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle().tab_stop(true);
        let subscriptions = [
            cx.on_blur(&focus, window, |this, _, cx| this.close(cx)),
            cx.observe(&state, |_, _, cx| cx.notify()),
        ];

        Self {
            state,
            highlighted: None,
            trigger_bounds: Bounds::default(),
            focus,
            _subscriptions: subscriptions,
        }
    }

    fn selected(&self, cx: &App) -> Action {
        self.state.read(cx).settings().action
    }

    fn open(&mut self, cx: &mut Context<Self>) {
        let selected = self.selected(cx);
        self.highlighted = Action::ALL.iter().position(|action| *action == selected);
        cx.notify();
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        self.highlighted = None;
        cx.notify();
    }

    fn select(&mut self, action: Action, cx: &mut Context<Self>) {
        self.state.update(cx, |state, cx| {
            state.change(|settings| settings.action = action, cx);
        });
        self.close(cx);
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let last = Action::ALL.len() - 1;
        match (event.keystroke.key.as_str(), self.highlighted) {
            ("enter" | "space" | "up" | "down", None) => self.open(cx),
            ("enter" | "space", Some(index)) => self.select(Action::ALL[index], cx),
            ("escape", Some(_)) => self.close(cx),
            ("up", Some(index)) => self.highlighted = Some(index.saturating_sub(1)),
            ("down", Some(index)) => self.highlighted = Some((index + 1).min(last)),
            ("home", Some(_)) => self.highlighted = Some(0),
            ("end", Some(_)) => self.highlighted = Some(last),
            _ => return,
        }

        cx.stop_propagation();
        cx.notify();
    }
}

impl Focusable for ActionSelect {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for ActionSelect {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(window);
        let is_open = self.highlighted.is_some();
        let this = cx.entity();

        div()
            .id("action-select")
            .role(Role::ComboBox)
            .aria_label("Action on Timeout")
            .aria_value(self.selected(cx).label())
            .aria_expanded(is_open)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key_down))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| match this.highlighted {
                    Some(_) => this.close(cx),
                    None => this.open(cx),
                }),
            )
            .relative()
            .flex()
            .items_center()
            .justify_between()
            .w_full()
            .h(CONTROL_MD)
            .px(px(12.))
            .border_1()
            .border_color(theme.border_default)
            .rounded(RADIUS_MD)
            .bg(theme.background_sunken)
            .body_base()
            .cursor_pointer()
            .map(|this| {
                if is_open {
                    this.border_color(theme.border_focus)
                } else {
                    this.hover(|style| style.border_color(theme.border_strong))
                        .focus_visible(|style| style.shadow(theme.focus_ring()))
                }
            })
            .child(
                canvas(
                    move |bounds, _, cx| this.update(cx, |this, _| this.trigger_bounds = bounds),
                    |_, _, _, _| {},
                )
                .absolute()
                .top(px(-1.))
                .left(px(-1.))
                .right(px(-1.))
                .bottom(px(-1.)),
            )
            .child(self.selected(cx).label())
            .child(
                icon(Icon::ChevronDown, px(16.), theme.text_muted).with_spring(
                    "chevron",
                    SpringAnimation::new(SpringConfig::new(400., 40., 1.))
                        .to(if is_open { 0.5_f32 } else { 0. })
                        .with_epsilon(0.002),
                    |icon, turn| icon.with_transformation(Transformation::rotate(percentage(turn))),
                ),
            )
            .children(
                self.highlighted
                    .map(|index| self.render_menu(index, theme, cx)),
            )
    }
}
