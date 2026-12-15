//! The number a body row's gutter paints.
//!
//! As a flex box holding a text element, every visible row's number cost two
//! layout nodes and a measured text node per frame. [`RowNumber`] fills the
//! gutter and paints the same pixels: the row's wash over the gutter, and the
//! number centred vertically and right-aligned against the cell padding, at the
//! position the flex layout gave the text element.

use gpui::{
    App, Bounds, Element, ElementId, GlobalElementId, Hsla, InspectorElementId, IntoElement,
    LayoutId, Pixels, SharedString, Style, TextAlign, TextRun, Window, fill, point, relative, size,
};

pub(super) struct RowNumber {
    pub text: SharedString,
    pub color: Hsla,
    /// The row's wash, painted over the gutter's own background.
    pub background: Option<Hsla>,
    pub font_size: Pixels,
    pub padding_right: Pixels,
}

impl IntoElement for RowNumber {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for RowNumber {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let style = Style {
            size: size(relative(1.).into(), relative(1.).into()),
            ..Default::default()
        };
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _window: &mut Window,
        _cx: &mut App,
    ) -> Self::PrepaintState {
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(background) = self.background {
            window.paint_quad(fill(bounds, background));
        }
        if self.text.is_empty() {
            return;
        }

        let mut text_style = window.text_style();
        text_style.font_size = self.font_size.into();
        // The text element's own line height, which is what the flex layout
        // centred.
        let line_height = window.pixel_snap(
            text_style
                .line_height
                .to_pixels(text_style.font_size, window.rem_size()),
        );
        let runs = [TextRun {
            len: self.text.len(),
            font: text_style.font(),
            color: self.color,
            background_color: None,
            underline: None,
            strikethrough: None,
        }];
        let line = window
            .text_system()
            .shape_line(self.text.clone(), self.font_size, &runs, None);

        // The text element is as wide as its line, rounded up, and sits
        // against the right padding.
        let text_x = bounds.right() - self.padding_right - line.width.ceil();
        let text_y = bounds.origin.y + (bounds.size.height - line_height) / 2.;
        if let Err(error) = line.paint(
            point(text_x, text_y),
            line_height,
            TextAlign::Left,
            None,
            window,
            cx,
        ) {
            log::warn!("row number failed to paint: {error}");
        }
    }
}
