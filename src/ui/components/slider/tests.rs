use gpui::{Bounds, point, px, size};

use super::value::{value_at, value_for_key};

#[test]
fn pointer_position_maps_onto_the_whole_range() {
    let bounds = Bounds::new(point(px(100.), px(0.)), size(px(216.), px(20.)));
    let range = 1..=120;

    assert_eq!(value_at(px(0.), bounds, &range), 1);
    assert_eq!(value_at(px(108.), bounds, &range), 1);
    assert_eq!(value_at(px(208.), bounds, &range), 61);
    assert_eq!(value_at(px(308.), bounds, &range), 120);
    assert_eq!(value_at(px(900.), bounds, &range), 120);
}

#[test]
fn keys_stay_inside_the_range() {
    let range = 1..=120;

    assert_eq!(value_for_key("left", 1, &range), Some(1));
    assert_eq!(value_for_key("pageup", 115, &range), Some(120));
    assert_eq!(value_for_key("home", 60, &range), Some(1));
    assert_eq!(value_for_key("a", 60, &range), None);
}
