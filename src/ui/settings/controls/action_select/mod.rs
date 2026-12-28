mod menu;

use gpui::{
    AnimationExt, App, Bounds, Context, Entity, FocusHandle, Focusable, FontWeight,
    InteractiveElement, IntoElement, KeyDownEvent, MouseButton, ParentElement, Pixels, Render,
    Role, StatefulInteractiveElement, Styled, Subscription, Transformation, Window, canvas, div,
    percentage, prelude::FluentBuilder, px,
};

use crate::action::Action;
use crate::state::AppState;
use crate::ui::action_icon;
use crate::ui::components::{Icon, focus_ring, icon};
use crate::ui::theme::{CONTROL_MD, Materials, RADIUS_CONTROL, TextStyles, Theme, settle};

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
        let shows_focus =
            !is_open && self.focus.is_focused(window) && window.last_input_was_keyboard();
        let selected = self.selected(cx);
        let this = cx.entity();

        div()
            .id("action-select")
            .role(Role::ComboBox)
            .aria_label("When time runs out")
            .aria_value(selected.label())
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
            .flex_none()
            .flex()
            .items_center()
            .gap(px(10.))
            .w(px(240.))
            .h(CONTROL_MD)
            .px(px(12.))
            .rounded(RADIUS_CONTROL)
            .well(&theme)
            .body_base()
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme.text_primary)
            .cursor_pointer()
            .when(shows_focus, |this| {
                this.child(focus_ring(RADIUS_CONTROL, &theme))
            })
            .child(
                canvas(
                    move |bounds, _, cx| this.update(cx, |this, _| this.trigger_bounds = bounds),
                    |_, _, _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .child(icon(action_icon(selected), px(16.), theme.text_muted))
            .child(div().flex_1().child(selected.label()))
            .child(
                icon(Icon::ChevronDown, px(16.), theme.text_muted).with_spring(
                    "chevron",
                    settle(if is_open { 0.5 } else { 0. }),
                    |icon, turn| icon.with_transformation(Transformation::rotate(percentage(turn))),
                ),
            )
            .children(
                self.highlighted
                    .map(|index| self.render_menu(index, theme, cx)),
            )
    }
}
