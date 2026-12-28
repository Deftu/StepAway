mod draft;

#[cfg(test)]
mod tests;

use gpui::{
    Animation, AnimationExt, App, ClipboardItem, Context, CursorStyle, Entity, FocusHandle,
    Focusable, InteractiveElement, IntoElement, KeyDownEvent, MouseButton, ParentElement, Render,
    Role, SharedString, StatefulInteractiveElement, Styled, Subscription, Window, div,
    prelude::FluentBuilder, px,
};
use std::time::Duration;

use crate::settings::TIMEOUT_MINUTES;
use crate::state::AppState;
use crate::ui::theme::{RADIUS_MD, TextStyles, Theme, ring};
use draft::Draft;

/// The idle timeout in minutes. Typing only takes effect on Enter or when focus leaves.
pub struct TimeoutInput {
    state: Entity<AppState>,
    draft: Draft,
    focus: FocusHandle,
    _subscriptions: [Subscription; 3],
}

impl TimeoutInput {
    pub fn new(state: Entity<AppState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle().tab_stop(true);
        let subscriptions = [
            cx.on_focus(&focus, window, |this, _, cx| {
                this.draft.select_all();
                cx.notify();
            }),
            cx.on_blur(&focus, window, |this, _, cx| this.commit(cx)),
            cx.observe(&state, |this, _, cx| this.reset(cx)),
        ];

        Self {
            draft: Draft::new(state.read(cx).settings().timeout_minutes),
            state,
            focus,
            _subscriptions: subscriptions,
        }
    }

    fn reset(&mut self, cx: &mut Context<Self>) {
        self.draft = Draft::new(self.state.read(cx).settings().timeout_minutes);
        cx.notify();
    }

    /// Anything that is not a number falls back to the current value.
    fn commit(&mut self, cx: &mut Context<Self>) {
        if let Ok(minutes) = self.draft.digits.parse() {
            self.state
                .update(cx, |state, cx| state.set_timeout_minutes(minutes, cx));
        }
        self.reset(cx);
    }

    fn step(&mut self, up: bool, cx: &mut Context<Self>) {
        self.state.update(cx, |state, cx| {
            let minutes = state.settings().timeout_minutes;
            let minutes = if up {
                minutes + 1
            } else {
                minutes.saturating_sub(1)
            };
            state.set_timeout_minutes(minutes, cx);
        });
        self.reset(cx);
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        let caret = self.draft.caret;

        if keystroke.modifiers.secondary(cx) {
            match keystroke.key.as_str() {
                "a" => self.draft.select_all(),
                "c" => cx.write_to_clipboard(ClipboardItem::new_string(self.draft.digits.clone())),
                "v" => {
                    if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                        self.draft.insert(&text);
                    }
                }
                _ => return,
            }
        } else {
            match keystroke.key.as_str() {
                "enter" => self.commit(cx),
                "escape" => self.reset(cx),
                "up" => self.step(true, cx),
                "down" => self.step(false, cx),
                "backspace" => self.draft.backspace(),
                "delete" => self.draft.delete(),
                "left" => self.draft.move_to(caret.saturating_sub(1)),
                "right" => self.draft.move_to(caret + 1),
                "home" => self.draft.move_to(0),
                "end" => self.draft.move_to(usize::MAX),
                _ => match &keystroke.key_char {
                    Some(text) => self.draft.insert(text),
                    None => return,
                },
            }
        }

        cx.stop_propagation();
        cx.notify();
    }

    fn render_digits(&self, focused: bool, theme: Theme) -> impl IntoElement {
        let (before, after) = self.draft.digits.split_at(self.draft.caret);
        let caret = (focused && !self.draft.all_selected).then(|| {
            div()
                .w(px(1.))
                .h(px(16.))
                .bg(theme.text_primary)
                .with_animation(
                    // A new ID per position restarts the blink, so the caret stays visible while typing.
                    SharedString::from(format!("caret-{}-{}", self.draft.digits, self.draft.caret)),
                    Animation::new(Duration::from_secs(1))
                        .repeat()
                        .with_steps(2),
                    |caret, progress| caret.opacity(if progress < 0.5 { 1. } else { 0. }),
                )
        });

        div()
            .w(px(27.))
            .flex()
            .items_center()
            .justify_end()
            .label_lg()
            .child(
                div()
                    .flex()
                    .items_center()
                    .when(focused && self.draft.all_selected, |this| {
                        this.bg(theme.selection)
                    })
                    .child(before.to_owned())
                    .children(caret)
                    .child(after.to_owned()),
            )
    }
}

impl Focusable for TimeoutInput {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for TimeoutInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(window);
        let focused = self.focus.is_focused(window);
        let value = self.state.read(cx).settings().timeout_minutes;

        div()
            .id("timeout-input")
            .role(Role::SpinButton)
            .aria_label("Idle Timeout")
            .aria_numeric_value(value as f64)
            .aria_min_numeric_value(*TIMEOUT_MINUTES.start() as f64)
            .aria_max_numeric_value(*TIMEOUT_MINUTES.end() as f64)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key_down))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    if this.focus.is_focused(window) {
                        this.draft.move_to(usize::MAX);
                        cx.notify();
                    }
                }),
            )
            .flex_none()
            .flex()
            .items_center()
            .gap(px(4.))
            .px(px(10.))
            .py(px(5.))
            .border_1()
            .rounded(RADIUS_MD)
            .bg(theme.background_sunken)
            .cursor(CursorStyle::IBeam)
            .map(|this| {
                if focused {
                    this.border_color(theme.border_focus)
                        .shadow(ring(theme.border_focus, px(1.)))
                } else {
                    this.border_color(theme.border_default)
                        .hover(|style| style.border_color(theme.border_strong))
                }
            })
            .child(self.render_digits(focused, theme))
            .child(div().body_base().text_color(theme.text_muted).child("min"))
    }
}
