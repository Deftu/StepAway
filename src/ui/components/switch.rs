use gpui::{
    AnimationExt, App, InteractiveElement, Interpolate, IntoElement, ParentElement, RenderOnce,
    Role, SharedString, SpringAnimation, SpringConfig, StatefulInteractiveElement, Styled, Toggled,
    Window, div, px,
};

use crate::ui::theme::Theme;

type ToggleHandler = Box<dyn Fn(bool, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Switch {
    id: SharedString,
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
        let label = label.into();
        Self {
            id: label.clone(),
            label,
            checked,
            on_toggle: Box::new(on_toggle),
        }
    }
}

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let theme = Theme::of(window);
        let checked = self.checked;
        let on_toggle = self.on_toggle;

        div()
            .id(self.id)
            .role(Role::Switch)
            .aria_label(self.label)
            .aria_toggled(if checked {
                Toggled::True
            } else {
                Toggled::False
            })
            .focusable()
            .tab_stop(true)
            .flex_none()
            .rounded_full()
            .cursor_pointer()
            .focus_visible(|style| style.shadow(theme.focus_ring()))
            .on_click(move |_, window, cx| on_toggle(!checked, window, cx))
            .child(
                div()
                    .w(px(44.))
                    .h(px(24.))
                    .p(px(2.))
                    .rounded_full()
                    .with_spring(
                        "state",
                        // Critically damped, settling in roughly 200 ms.
                        SpringAnimation::new(SpringConfig::new(900., 60., 1.))
                            .to(if checked { 1.0_f32 } else { 0.0 })
                            .with_epsilon(0.005),
                        move |track, progress| {
                            let mix = |from, to| Interpolate::interpolate(from, to, progress);
                            track.bg(mix(theme.control_track, theme.brand_solid)).child(
                                div()
                                    .ml(px(20. * progress))
                                    .size(px(20.))
                                    .rounded_full()
                                    .bg(mix(theme.control_thumb, theme.brand_on_solid))
                                    .shadow(theme.shadow_sm()),
                            )
                        },
                    ),
            )
    }
}
