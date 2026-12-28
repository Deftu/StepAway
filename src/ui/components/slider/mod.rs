mod value;

#[cfg(test)]
mod tests;

use gpui::{
    App, Bounds, FocusHandle, InteractiveElement, IntoElement, KeyDownEvent, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, RenderOnce, Role,
    SharedString, StatefulInteractiveElement, Styled, Window, canvas, div, prelude::FluentBuilder,
    px, relative,
};
use std::ops::RangeInclusive;
use std::rc::Rc;

use crate::ui::theme::{Theme, ring};
use value::{THUMB_SIZE, value_at, value_for_key};

type ChangeHandler = Rc<dyn Fn(u64, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Slider {
    label: SharedString,
    value: u64,
    range: RangeInclusive<u64>,
    on_change: ChangeHandler,
}

struct SliderState {
    focus: FocusHandle,
    bounds: Bounds<Pixels>,
    dragging: bool,
}

impl Slider {
    pub fn new(
        label: impl Into<SharedString>,
        value: u64,
        range: RangeInclusive<u64>,
        on_change: impl Fn(u64, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            value,
            range,
            on_change: Rc::new(on_change),
        }
    }
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(window);
        let Self {
            label,
            value,
            range,
            on_change,
        } = self;

        let state = window.use_keyed_state("slider-state", cx, |_, cx| SliderState {
            focus: cx.focus_handle().tab_stop(true),
            bounds: Bounds::default(),
            dragging: false,
        });
        let SliderState {
            focus, dragging, ..
        } = state.read(cx);
        let (focus, dragging) = (focus.clone(), *dragging);
        let shows_focus = focus.is_focused(window) && window.last_input_was_keyboard();
        let span = (range.end() - range.start()) as f32;
        let fraction = relative((value.saturating_sub(*range.start())) as f32 / span);

        let pointer_tracker = {
            let state = state.clone();
            let range = range.clone();
            let on_change = on_change.clone();
            canvas(
                {
                    let state = state.clone();
                    move |bounds, _, cx| state.update(cx, |state, _| state.bounds = bounds)
                },
                move |bounds, _, window, _| {
                    if !dragging {
                        return;
                    }

                    // Listening on the window keeps the drag going once the pointer leaves the track.
                    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                        if phase.capture() {
                            on_change(value_at(event.position.x, bounds, &range), window, cx);
                        }
                    });
                    window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                        if phase.capture() && event.button == MouseButton::Left {
                            state.update(cx, |state, cx| {
                                state.dragging = false;
                                cx.notify();
                            });
                        }
                    });
                },
            )
            .absolute()
            .size_full()
        };

        div()
            .id("slider")
            .role(Role::Slider)
            .aria_label(label)
            .aria_numeric_value(value as f64)
            .aria_min_numeric_value(*range.start() as f64)
            .aria_max_numeric_value(*range.end() as f64)
            .track_focus(&focus)
            .relative()
            .flex_1()
            .flex()
            .items_center()
            .h(px(20.))
            .cursor_pointer()
            .on_key_down({
                let range = range.clone();
                let on_change = on_change.clone();
                move |event: &KeyDownEvent, window, cx| {
                    if let Some(value) = value_for_key(&event.keystroke.key, value, &range) {
                        cx.stop_propagation();
                        on_change(value, window, cx);
                    }
                }
            })
            .on_mouse_down(
                MouseButton::Left,
                move |event: &MouseDownEvent, window, cx| {
                    let bounds = state.update(cx, |state, cx| {
                        state.dragging = true;
                        cx.notify();
                        state.bounds
                    });
                    on_change(value_at(event.position.x, bounds, &range), window, cx);
                },
            )
            .child(pointer_tracker)
            .child(
                div()
                    .w_full()
                    .h(px(4.))
                    .rounded_full()
                    .bg(theme.control_track),
            )
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right(THUMB_SIZE)
                    .h_full()
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .h(px(4.))
                            .w(fraction)
                            .rounded_full()
                            .bg(theme.brand_solid),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(fraction)
                            .size(THUMB_SIZE)
                            .rounded_full()
                            .bg(theme.brand_solid)
                            .map(|this| {
                                let glow = ring(theme.brand_solid.opacity(0.3), px(4.));
                                if shows_focus {
                                    this.shadow(theme.focus_ring())
                                } else if dragging {
                                    this.shadow(glow)
                                } else {
                                    this.shadow(theme.shadow_sm())
                                        .hover(|style| style.shadow(glow))
                                }
                            }),
                    ),
            )
    }
}
