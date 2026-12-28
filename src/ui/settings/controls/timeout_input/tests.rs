use super::draft::Draft;

#[test]
fn typing_replaces_the_selection() {
    let mut draft = Draft::new(15);
    draft.select_all();
    draft.insert("4");
    draft.insert("x2");

    assert_eq!(draft.digits, "42");
    assert_eq!(draft.caret, 2);
}

#[test]
fn edits_apply_at_the_caret() {
    let mut draft = Draft::new(120);
    draft.move_to(1);
    draft.delete();
    assert_eq!(draft.digits, "10");

    draft.insert("5");
    assert_eq!(draft.digits, "150");

    draft.backspace();
    draft.backspace();
    draft.backspace();
    assert_eq!(draft.digits, "0");
    assert_eq!(draft.caret, 0);
}

#[test]
fn length_is_limited() {
    let mut draft = Draft::default();
    draft.insert("1234567");
    assert_eq!(draft.digits, "1234");
}
