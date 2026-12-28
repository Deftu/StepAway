use gpui::{Bounds, Pixels, px};
use std::ops::RangeInclusive;

pub const THUMB_SIZE: Pixels = px(18.);

/// The thumb stays inside the track, so its center travels the track width minus one thumb.
pub fn value_at(x: Pixels, bounds: Bounds<Pixels>, range: &RangeInclusive<u64>) -> u64 {
    let travel = bounds.size.width - THUMB_SIZE;
    if travel <= px(0.) {
        return *range.start();
    }

    let fraction = ((x - bounds.left() - THUMB_SIZE / 2.) / travel).clamp(0., 1.);
    let span = (range.end() - range.start()) as f32;
    range.start() + (fraction * span).round() as u64
}

pub fn value_for_key(key: &str, value: u64, range: &RangeInclusive<u64>) -> Option<u64> {
    let value = match key {
        "left" | "down" => value.saturating_sub(1),
        "right" | "up" => value + 1,
        "pagedown" => value.saturating_sub(10),
        "pageup" => value + 10,
        "home" => *range.start(),
        "end" => *range.end(),
        _ => return None,
    };
    Some(value.clamp(*range.start(), *range.end()))
}
