//! One element that paints every plain cell of a row.
//!
//! A cell built from elements costs a layout node for its box and a measured
//! text node for its value, and a wide result draws about a thousand of them
//! per frame. Most cells are plain: a background, the column divider and one
//! line of text. [`RowCells`] paints those directly, so a scrolling frame lays
//! out one node per row instead of two per cell. Cells that carry anything
//! else (the active ring, the inline editor, icons, a label pair, a staged
//! transition) stay elements and are positioned over this one.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    App, BorderStyle, Bounds, ContentMask, Edges, Element, ElementId, Font, FontStyle,
    GlobalElementId, Hsla, InspectorElementId, IntoElement, LayoutId, Pixels, SharedString,
    StrikethroughStyle, Style, TextAlign, TextRun, TruncateFrom, Window, WindowTextSystem, point,
    px, quad, relative, size,
};

/// The width of the quad that draws an unfilled cell's 1 px divider.
const DIVIDER_QUAD_WIDTH: Pixels = px(2.);

/// The paint of one plain cell, resolved while the row renders.
pub(super) struct PaintedCell {
    /// Left edge, from the row's left edge.
    pub left: Pixels,
    pub width: Pixels,
    pub background: Option<Hsla>,
    /// The relational dirty mark: a 2 px left accent and a divider in this
    /// color instead of the ordinary divider color.
    pub dirty_accent: Option<Hsla>,
    pub text: SharedString,
    pub text_color: Hsla,
    pub italic: bool,
    pub line_through: bool,
    pub align_right: bool,
}

/// The column bounds a row's pointer events are resolved against.
#[derive(Clone)]
pub(super) struct ColumnSpans {
    /// `(left, right)` of every column, from the row's left edge.
    spans: Rc<[(f32, f32)]>,
}

impl ColumnSpans {
    pub(super) fn new(starts_at: f32, widths: impl Iterator<Item = f32>) -> Self {
        let mut left = starts_at;
        let spans = widths
            .map(|width| {
                let span = (left, left + width);
                left += width;
                span
            })
            .collect();
        Self { spans }
    }

    pub(super) fn left_of(&self, column: usize) -> Option<f32> {
        self.spans.get(column).map(|(left, _)| *left)
    }

    /// The column under `x`, measured from the row's left edge.
    pub(super) fn column_at(&self, x: f32) -> Option<usize> {
        let index = self.spans.partition_point(|(left, _)| *left <= x);
        let column = index.checked_sub(1)?;
        let (_, right) = self.spans.get(column)?;
        (x < *right).then_some(column)
    }
}

/// Where a row was laid out in the last frame, for its pointer handlers.
pub(super) type RowOrigin = Rc<Cell<Option<Bounds<Pixels>>>>;

pub(super) struct RowCells {
    pub cells: Vec<PaintedCell>,
    pub divider: Hsla,
    pub font_size: Pixels,
    pub padding_x: Pixels,
    pub origin: RowOrigin,
}

impl IntoElement for RowCells {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for RowCells {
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
            position: gpui::Position::Absolute,
            inset: gpui::Edges {
                top: px(0.).into(),
                left: px(0.).into(),
                ..Default::default()
            },
            size: size(relative(1.).into(), relative(1.).into()),
            ..Default::default()
        };
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _window: &mut Window,
        _cx: &mut App,
    ) -> Self::PrepaintState {
        self.origin.set(Some(bounds));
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
        let mut text_style = window.text_style();
        text_style.font_size = self.font_size.into();
        let text = CellText {
            line_height: text_style.line_height_in_pixels(window.rem_size()),
            base_font: text_style.font(),
            text_system: window.text_system().clone(),
        };

        // The row's cells share one layer, so their quads and glyphs take the
        // layer's draw order instead of each being placed in the scene's
        // bounds tree. Within a layer quads draw before glyphs, which is the
        // order a cell needs; a strikethrough would also draw before its
        // glyphs, so struck-through cells are painted after the layer.
        window.paint_layer(bounds, |window| {
            for cell in self.cells.iter().filter(|cell| !cell.line_through) {
                self.paint_cell(cell, bounds, &text, window, cx);
            }
        });
        for cell in self.cells.iter().filter(|cell| cell.line_through) {
            self.paint_cell(cell, bounds, &text, window, cx);
        }
    }
}

/// The text facts every cell of a row shares.
struct CellText {
    line_height: Pixels,
    base_font: Font,
    text_system: Arc<WindowTextSystem>,
}

impl RowCells {
    fn paint_cell(
        &self,
        cell: &PaintedCell,
        bounds: Bounds<Pixels>,
        text: &CellText,
        window: &mut Window,
        cx: &mut App,
    ) {
        let line_height = text.line_height;
        let text_system = &text.text_system;
        let cell_bounds = Bounds::new(
            point(bounds.origin.x + cell.left, bounds.origin.y),
            size(cell.width, bounds.size.height),
        );
        let border_left = if cell.dirty_accent.is_some() {
            px(2.)
        } else {
            px(0.)
        };
        // A cell without a fill draws only its divider. A border-only quad
        // is split into four strips around its interior, so the divider
        // is drawn from a quad just wide enough to have no interior; its
        // right edge and border snap as the full cell's would.
        let quad_bounds = if cell.background.is_none() && cell.dirty_accent.is_none() {
            let divider_span = DIVIDER_QUAD_WIDTH.min(cell.width);
            Bounds::new(
                point(cell_bounds.right() - divider_span, cell_bounds.origin.y),
                size(divider_span, cell_bounds.size.height),
            )
        } else {
            cell_bounds
        };
        window.paint_quad(quad(
            quad_bounds,
            px(0.),
            cell.background.unwrap_or(gpui::transparent_black()),
            Edges {
                top: px(0.),
                right: px(1.),
                bottom: px(0.),
                left: border_left,
            },
            cell.dirty_accent.unwrap_or(self.divider),
            BorderStyle::Solid,
        ));

        if cell.text.is_empty() {
            return;
        }

        let text_left = cell_bounds.origin.x + border_left + self.padding_x;
        let available = cell.width - border_left - px(1.) - self.padding_x * 2.;
        if available <= px(0.) {
            return;
        }

        let mut font = text.base_font.clone();
        if cell.italic {
            font.style = FontStyle::Italic;
        }
        let runs = [TextRun {
            len: cell.text.len(),
            font: font.clone(),
            color: cell.text_color,
            background_color: None,
            underline: None,
            strikethrough: cell.line_through.then_some(StrikethroughStyle {
                thickness: px(1.),
                color: None,
            }),
        }];

        let mut line = text_system.shape_line(cell.text.clone(), self.font_size, &runs, None);
        if line.width > available {
            let mut wrapper = text_system.line_wrapper(font, self.font_size);
            let (truncated, truncated_runs) =
                wrapper.truncate_line(cell.text.clone(), available, "…", &runs, TruncateFrom::End);
            line = text_system.shape_line(truncated, self.font_size, &truncated_runs, None);
        }

        let text_x = if cell.align_right {
            (text_left + available - line.width).max(text_left)
        } else {
            text_left
        };
        let text_y = cell_bounds.origin.y + (cell_bounds.size.height - line_height) / 2.;
        let mask = ContentMask {
            bounds: cell_bounds,
        };
        window.with_content_mask(Some(mask), |window| {
            if let Err(error) = line.paint(
                point(text_x, text_y),
                line_height,
                TextAlign::Left,
                None,
                window,
                cx,
            ) {
                log::warn!("grid cell text failed to paint: {error}");
            }
        });
    }
}
