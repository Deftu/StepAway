mod tab;
mod update;

#[cfg(test)]
mod tests;

use gpui::{
    AnimationExt, Context, Entity, FontWeight, InteractiveElement, IntoElement, ParentElement,
    Pixels, Render, Role, StatefulInteractiveElement, Styled, Subscription, Window, div,
    prelude::FluentBuilder, px,
};

use super::page::Page;
use crate::sys::{self, WindowControls};
use crate::ui::components::{Focus, focus_ring, icon};
use crate::ui::shell::brand;
use crate::ui::theme::{RADIUS_CONTROL, TextStyles, Theme};
use crate::updater::Updater;
use tab::TabMotion;

const WIDTH: Pixels = px(176.);

const ITEM_HEIGHT: f32 = 34.;
const ITEM_GAP: f32 = 2.;
const MARGIN_LEFT: f32 = 10.;

/// The pages on offer. The selected one is a tab cut from the sheet next to it.
pub struct Sidebar {
    pages: Vec<Page>,
    selected: Page,
    motion: TabMotion,
    updater: Entity<Updater>,
    _subscription: Subscription,
}

impl Sidebar {
    pub fn new(updater: Entity<Updater>, cx: &mut Context<Self>) -> Self {
        Self {
            pages: Page::all(),
            selected: Page::Timer,
            motion: TabMotion::at(item_top(0)),
            _subscription: cx.observe(&updater, |_, _, cx| cx.notify()),
            updater,
        }
    }

    pub fn selected(&self) -> Page {
        self.selected
    }

    fn select(&mut self, page: Page, cx: &mut Context<Self>) {
        if page == self.selected {
            return;
        }

        self.selected = page;
        if let Some(index) = self.pages.iter().position(|other| *other == page) {
            self.motion.move_to(item_top(index));
        }
        cx.notify();
    }

    fn render_item(
        &self,
        index: usize,
        page: Page,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let selected = page == self.selected;
        let focus = Focus::of(page.title(), window, cx);
        let color = if selected {
            theme.text_primary
        } else {
            theme.text_muted
        };

        div()
            .id(page.title())
            .role(Role::Tab)
            .aria_label(page.title())
            .aria_selected(selected)
            .track_focus(&focus.handle)
            .absolute()
            .top(px(item_top(index)))
            .left(px(MARGIN_LEFT))
            .right(px(6.))
            .h(px(ITEM_HEIGHT))
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(12.))
            .rounded(RADIUS_CONTROL)
            .body_base()
            .font_weight(FontWeight::MEDIUM)
            .text_color(color)
            .cursor_pointer()
            // GPUI only tracks the pointer while there is a hover style. Leaving it out for the
            // selected item would bring back an outdated hover once another one is selected.
            .hover(|style| {
                if selected {
                    style
                } else {
                    style.bg(theme.state_hover).text_color(theme.text_primary)
                }
            })
            .when(!selected, |this| {
                this.active(|style| style.bg(theme.state_pressed))
            })
            .when(focus.visible, |this| {
                this.child(focus_ring(RADIUS_CONTROL, theme))
            })
            .child(icon(page.icon(selected), px(16.), color))
            .child(page.title())
            .on_click(cx.listener(move |this, _, _, cx| this.select(page, cx)))
    }
}

/// The distance from the top of the sheet, which has to leave room for its rounded corner.
fn item_top(index: usize) -> f32 {
    let first = match sys::WINDOW_CONTROLS {
        WindowControls::System => 58.,
        WindowControls::Caption | WindowControls::Round => 22.,
    };
    first + index as f32 * (ITEM_HEIGHT + ITEM_GAP)
}

impl Render for Sidebar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(window);
        let motion = self.motion.clone();
        let brand = match sys::WINDOW_CONTROLS {
            WindowControls::System => Some(brand(&theme).h(px(40.))),
            WindowControls::Caption | WindowControls::Round => None,
        };
        let items: Vec<_> = self
            .pages
            .iter()
            .enumerate()
            .map(|(index, &page)| self.render_item(index, page, &theme, window, cx))
            .collect();

        div()
            .relative()
            .flex_none()
            .w(WIDTH)
            .h_full()
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .with_animation(motion.id(), motion.animation(), move |this, time| {
                        this.child(tab::shape(&motion, time, theme))
                    }),
            )
            .children(brand)
            .child(div().id("pages").role(Role::TabList).children(items))
            .children(update::render(&self.updater, &theme, cx))
    }
}
