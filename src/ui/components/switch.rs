use gpui::{
    AnimationExt, App, InteractiveElement, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, StatefulInteractiveElement, Styled, Toggled, Window, div, prelude::FluentBuilder,
    px,
};

use super::{Focus, focus_ring};
use crate::ui::theme::{Glow, Materials, Theme, sheen, snappy, vertical};

const WIDTH: f32 = 46.;
const HEIGHT: f32 = 24.;
const THUMB: f32 = 18.;
const INSET: f32 = (HEIGHT - THUMB) / 2.;
/// How much wider the thumb gets while it is pressed.
const SQUASH: f32 = 8.;

type ToggleHandler = Box<dyn Fn(bool, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Switch {
    label: SharedString,
    checked: bool,
    on_toggle: ToggleHandler,
}

impl Switch {
    pub fn new(
        label: impl Into<SharedString>,
        checked: bool,
        on_toggle: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            checked,
            on_toggle: Box::new(on_toggle),
        }
    }
}

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(window);
        let focus = Focus::of(self.label.clone(), window, cx);
        let checked = self.checked;
        let on_toggle = self.on_toggle;
        let group = self.label.clone();

        let thumb = move |position: f32| {
            let travel = WIDTH - THUMB - 2. * INSET;
            let offset = px(INSET + travel * position);
            div()
                .id("thumb")
                .absolute()
                .top(px(INSET))
                .map(|this| {
                    // Anchored to the side it rests on, so that pressing it widens it inwards.
                    if checked {
                        this.right(px(WIDTH - THUMB) - offset)
                    } else {
                        this.left(offset)
                    }
                })
                .w(px(THUMB))
                .h(px(THUMB))
                .rounded_full()
                .bg(vertical(theme.thumb, theme.thumb_shade, 1.))
                .shadow(theme.shadow_thumb())
                .group_active(group.clone(), |style| style.w(px(THUMB + SQUASH)))
        };

        div()
            .id(self.label.clone())
            .group(self.label.clone())
            .role(Role::Switch)
            .aria_label(self.label)
            .aria_toggled(if checked {
                Toggled::True
            } else {
                Toggled::False
            })
            .track_focus(&focus.handle)
            .relative()
            .flex_none()
            .w(px(WIDTH))
            .h(px(HEIGHT))
            .rounded_full()
            .cursor_pointer()
            .well(&theme)
            .on_click(move |_, window, cx| on_toggle(!checked, window, cx))
            .when(focus.visible, |this| {
                this.child(focus_ring(px(HEIGHT / 2.), &theme))
            })
            .child(div().absolute().size_full().with_spring(
                "state",
                snappy(if checked { 1. } else { 0. }),
                move |this, position| {
                    let fill = div()
                        .absolute()
                        .size_full()
                        .rounded_full()
                        .lit(&theme.accent, Glow::SWITCH, &theme)
                        .child(sheen(px(HEIGHT / 2.)))
                        .opacity(position.clamp(0., 1.));
                    this.child(fill).child(thumb(position))
                },
            ))
    }
}
