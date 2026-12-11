use super::super::{CellValue, MAX_DISPLAY_LEN, RECORD_DISPLAY_LEN};

#[test]
fn a_long_text_is_cut_at_the_grid_limit() {
    let text = "a".repeat(500);
    let cell = CellValue::text(&text);

    let shown = cell.display_text();
    assert_eq!(shown.chars().count(), MAX_DISPLAY_LEN + 1);
    assert!(shown.ends_with('…'));
}

#[test]
fn the_record_limit_shows_more_of_a_long_text() {
    let text = "word ".repeat(100);
    let cell = CellValue::text(&text);

    let shown = cell.display_text_up_to(RECORD_DISPLAY_LEN);
    assert_eq!(&*shown, text.as_str());
}

#[test]
fn the_record_limit_still_cuts_a_very_long_text() {
    let text = "b".repeat(RECORD_DISPLAY_LEN * 3);
    let cell = CellValue::json(&text);

    let shown = cell.display_text_up_to(RECORD_DISPLAY_LEN);
    assert_eq!(shown.chars().count(), RECORD_DISPLAY_LEN + 1);
    assert!(shown.ends_with('…'));
}

#[test]
fn a_short_multibyte_text_has_no_ellipsis() {
    let text = "é".repeat(150);
    let cell = CellValue::text(&text);

    assert_eq!(&*cell.display_text(), text.as_str());
}

#[test]
fn the_record_view_keeps_line_breaks_on_one_line() {
    let text = format!("{}\nsecond line", "c".repeat(300));
    let cell = CellValue::text(&text);

    let shown = cell.display_text_up_to(RECORD_DISPLAY_LEN);
    assert!(!shown.contains('\n'));
    assert!(shown.ends_with("c second line"));
}
