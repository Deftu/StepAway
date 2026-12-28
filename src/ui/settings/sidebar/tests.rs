use super::ITEM_HEIGHT;
use super::tab::TabMotion;

#[test]
fn the_tab_stretches_towards_its_target() {
    let mut motion = TabMotion::at(0.);
    motion.move_to(72.);

    let start = motion.edges(0.);
    assert!(start.top.abs() < 0.01);
    assert!((start.bottom - ITEM_HEIGHT).abs() < 0.01);

    let middle = motion.edges(0.3);
    assert!(middle.bottom - middle.top > ITEM_HEIGHT);

    let end = motion.edges(1.);
    assert!((end.top - 72.).abs() < 0.01);
    assert!((end.bottom - end.top - ITEM_HEIGHT).abs() < 0.01);
}
