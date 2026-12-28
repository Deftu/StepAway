use anyhow::Result;
use gpui::{
    Animation, Bounds, ElementId, Interpolate, IntoElement, Path, PathBuilder, Pixels, Point, Rgba,
    SharedString, Styled, Window, canvas, fill, point, px, rgba, size,
};
use std::cell::Cell;
use std::rc::Rc;

use super::{ITEM_HEIGHT, MARGIN_LEFT};
use crate::ui::theme::{RADIUS_CONTROL, STRETCH, STRETCH_TRAIL, Theme, ease, vertical};

/// How far the tab reaches into the sheet, which hides the edge between them.
const OVERLAP: Pixels = px(3.);

#[derive(Clone, Copy)]
pub struct Edges {
    pub top: f32,
    pub bottom: f32,
}

/// Moves the tab by stretching it: the edge in front leaves first and the other one follows.
#[derive(Clone)]
pub struct TabMotion {
    from: Edges,
    to: Edges,
    /// Where the tab was last painted, so that a new target can take over mid-way.
    current: Rc<Cell<Edges>>,
    moves: usize,
}

impl TabMotion {
    pub fn at(top: f32) -> Self {
        let edges = Edges {
            top,
            bottom: top + ITEM_HEIGHT,
        };
        Self {
            from: edges,
            to: edges,
            current: Rc::new(Cell::new(edges)),
            moves: 0,
        }
    }

    pub fn move_to(&mut self, top: f32) {
        self.from = self.current.get();
        self.to = Edges {
            top,
            bottom: top + ITEM_HEIGHT,
        };
        self.moves += 1;
    }

    /// Changes with every move, which starts the animation again.
    pub fn id(&self) -> ElementId {
        SharedString::from(format!("tab-{}", self.moves)).into()
    }

    pub fn animation(&self) -> Animation {
        Animation::new(STRETCH + STRETCH_TRAIL)
    }

    /// `time` runs from 0 to 1 over the whole animation.
    pub fn edges(&self, time: f32) -> Edges {
        let elapsed = time * (STRETCH + STRETCH_TRAIL).as_secs_f32();
        let leading = ease(elapsed / STRETCH.as_secs_f32());
        let trailing = ease((elapsed - STRETCH_TRAIL.as_secs_f32()) / STRETCH.as_secs_f32());

        let moves_down = self.to.top > self.from.top;
        let (top, bottom) = if moves_down {
            (trailing, leading)
        } else {
            (leading, trailing)
        };
        Edges {
            top: f32::interpolate(self.from.top, self.to.top, top),
            bottom: f32::interpolate(self.from.bottom, self.to.bottom, bottom),
        }
    }
}

pub fn shape(motion: &TabMotion, time: f32, theme: Theme) -> impl IntoElement + use<> {
    let edges = motion.edges(time);
    motion.current.set(edges);

    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| paint(bounds, edges, theme, window),
    )
    .size_full()
}

fn paint(sidebar: Bounds<Pixels>, edges: Edges, theme: Theme, window: &mut Window) {
    let radius = RADIUS_CONTROL;
    let top_left = sidebar.origin + point(px(MARGIN_LEFT), px(edges.top));
    let bottom_right = point(sidebar.right(), sidebar.top() + px(edges.bottom));

    match outline(top_left, bottom_right, radius) {
        Ok(path) => {
            let radius = f32::from(radius);
            let color = vertical(
                sheet_color(&theme, edges.top - radius),
                sheet_color(&theme, edges.bottom + radius),
                1.,
            );
            window.paint_path(path, color);
        }
        Err(err) => log::warn!("Failed to build the sidebar tab: {err}"),
    }

    // The sheet has the same highlight along its top.
    let highlight = Bounds::new(
        top_left + point(radius, px(0.)),
        size(bottom_right.x - top_left.x - radius * 2., px(1.)),
    );
    window.paint_quad(fill(highlight, rgba(0xFFFFFF0D)));
}

/// Rounded on the left and flared on the right, where it runs into the sheet.
fn outline(top_left: Point<Pixels>, bottom_right: Point<Pixels>, radius: Pixels) -> Result<Path> {
    let (left, top) = (top_left.x, top_left.y);
    let (right, bottom) = (bottom_right.x, bottom_right.y);
    let radii = point(radius, radius);
    let corner = |path: &mut PathBuilder, clockwise, to| {
        path.arc_to(radii, px(0.), false, clockwise, to);
    };

    let mut path = PathBuilder::fill();
    path.move_to(point(right, top - radius));
    corner(&mut path, true, point(right - radius, top));
    path.line_to(point(left + radius, top));
    corner(&mut path, false, point(left, top + radius));
    path.line_to(point(left, bottom - radius));
    corner(&mut path, false, point(left + radius, bottom));
    path.line_to(point(right - radius, bottom));
    corner(&mut path, true, point(right, bottom + radius));
    path.line_to(point(right + OVERLAP, bottom + radius));
    path.line_to(point(right + OVERLAP, top - radius));
    path.close();
    path.build()
}

/// The color of the sheet at a distance from its top.
fn sheet_color(theme: &Theme, y: f32) -> Rgba {
    Rgba::interpolate(theme.page_top, theme.page, (y / 48.).clamp(0., 1.))
}
