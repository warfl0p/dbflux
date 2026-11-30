//! `ListRow` — the selected, hovered and focused states of a list row in one
//! place.

use gpui::prelude::*;
use gpui::{App, Div, ElementId, Stateful, div};
use gpui_component::ActiveTheme;

use crate::primitives::{FOCUS_MARKER_SELECTOR, WhenFocusVisible};
use crate::selector::id_selector;

/// A clickable row of a list, table-like panel or picker.
///
/// - Selected: the neutral selected wash, as the sidebar. No accent bar.
/// - Hovered: the palette hover wash, only while not selected.
/// - Focused: the keyboard cursor of the list: the selected wash (when not
///   already selected), shown only while focus is visible; a list never
///   rings its rows.
///
/// [`ListRow::build`] returns the row as a `Stateful<Div>`; the caller lays
/// out its content and wires its handlers on it. Rows have no cut: they hold
/// data.
pub struct ListRow {
    id: ElementId,
    selected: bool,
    focused: bool,
    interactive: bool,
}

impl ListRow {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            selected: false,
            focused: false,
            interactive: true,
        }
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// A display-only row: no hover wash and no pointer cursor.
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }

    pub fn build(self, cx: &App) -> Stateful<Div> {
        let theme = cx.theme();
        let hover_wash = theme.list_hover;
        let selected_wash = theme.list_active;

        div()
            .debug_selector(id_selector(&self.id))
            .id(self.id)
            .relative()
            .when(self.selected, |row| row.bg(selected_wash))
            .when(self.interactive, |row| row.cursor_pointer())
            .when(self.interactive && !self.selected, |row| {
                row.hover(move |row| row.bg(hover_wash))
            })
            .when(self.focused && !self.selected, |row| {
                row.child(WhenFocusVisible::new(
                    div()
                        .absolute()
                        .inset_0()
                        .bg(selected_wash)
                        .debug_selector(|| FOCUS_MARKER_SELECTOR.to_string()),
                ))
            })
    }
}
