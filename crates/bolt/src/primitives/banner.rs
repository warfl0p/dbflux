//! `BannerBlock` — an inline status banner: a kind-colored edge stripe and
//! icon on a lightly tinted field, with optional body, pre-block and actions.
//!
//! Colors are sourced entirely from `BannerColors` — no hardcoded hex values.

use gpui::prelude::*;
use gpui::{
    AnyElement, App, ElementId, FontWeight, Hsla, SharedString, StyleRefinement, Window, div,
};
use gpui_component::ActiveTheme;
use gpui_component::text::{TextView, TextViewStyle};

use crate::icon::IconSource;
use crate::primitives::{Chamfer, Icon};
use crate::semantic::BannerColors as SemBannerColors;
use crate::tokens::{ChamferCut, ChromeColors, Feedback, FontSizes, Spacing};

/// Semantic variant controlling banner colors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BannerVariant {
    Info,
    Success,
    Warning,
    Danger,
}

impl BannerVariant {
    /// Icon color.
    fn accent(self, cx: &App) -> Hsla {
        let banners = SemBannerColors::for_current(cx);
        match self {
            Self::Info => banners.info_fg,
            Self::Success => banners.success_fg,
            Self::Warning => banners.warning_fg,
            Self::Danger => banners.error_fg,
        }
    }
}

/// A stateless notification banner with leading icon, title, optional body,
/// optional monospace pre-block, and optional trailing action slot.
///
/// Icons are a product asset (see `bolt::icon`): the generic primitive renders
/// whatever `default_icon` the product supplies, and a caller-provided
/// `with_icon` element replaces it. Without either, no leading icon renders.
///
/// The field is the raised fill, or the danger color at
/// `Feedback::BANNER_FILL_ALPHA` for a danger banner, with no edge stripe.
/// Text stays in the body color; only the icon carries the variant.
#[derive(IntoElement)]
pub struct BannerBlock {
    variant: BannerVariant,
    icon: Option<AnyElement>,
    fallback_icon: Option<IconSource>,
    title: SharedString,
    body: Option<SharedString>,
    pre_block: Option<SharedString>,
    actions: Option<AnyElement>,
    id: Option<ElementId>,
}

impl BannerBlock {
    pub fn new(variant: BannerVariant, title: impl Into<SharedString>) -> Self {
        Self {
            variant,
            icon: None,
            fallback_icon: None,
            title: title.into(),
            body: None,
            pre_block: None,
            actions: None,
            id: None,
        }
    }

    /// Sets the element id (and debug selector), so tests and automation
    /// find the banner by name.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// The leading icon shown when the caller does not supply one with
    /// [`Self::with_icon`]. It renders in the variant color; the icon itself
    /// comes from the product's catalog.
    pub fn default_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.fallback_icon = Some(icon.into());
        self
    }

    /// Replace the default leading icon.
    pub fn with_icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// Add a secondary descriptive line below the title.
    pub fn with_body(mut self, text: impl Into<SharedString>) -> Self {
        self.body = Some(text.into());
        self
    }

    /// Add a monospace pre-formatted block (e.g. error details, stack trace).
    pub fn with_pre(mut self, text: impl Into<SharedString>) -> Self {
        self.pre_block = Some(text.into());
        self
    }

    /// Attach a trailing slot for action buttons.
    pub fn with_actions(mut self, actions: impl IntoElement) -> Self {
        self.actions = Some(actions.into_any_element());
        self
    }
}

/// Renders `text` verbatim as a fenced Markdown code block, so the pre-block
/// can be selected and copied (e.g. a query error message).
fn selectable_pre(text: SharedString) -> TextView {
    let longest_backtick_run = text
        .split(|character| character != '`')
        .map(str::len)
        .max()
        .unwrap_or(0);
    let fence = "`".repeat(longest_backtick_run.max(2) + 1);
    let markdown = format!("{fence}\n{text}\n{fence}");

    // The text is the identity: a new message gets a fresh selection state.
    let id = SharedString::from(format!("banner-pre-{text}"));
    // The banner's pre field already draws the box; drop the code block's own.
    let code_block = StyleRefinement::default()
        .p_0()
        .m_0()
        .border_0()
        .bg(gpui::transparent_black());

    TextView::markdown(id, markdown)
        .style(TextViewStyle::default().code_block(code_block))
        .selectable(true)
}

impl RenderOnce for BannerBlock {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let accent = self.variant.accent(cx);
        let theme = cx.theme();
        let text_color = theme.foreground;
        let title_color = ChromeColors::strong(theme);
        // Only a danger banner keeps a tone wash; the others sit on the raised
        // fill and let the icon carry the tone.
        let field = match self.variant {
            BannerVariant::Danger => accent.opacity(Feedback::BANNER_FILL_ALPHA),
            _ => theme.secondary,
        };
        let pre_field = theme.background;

        let is_multiline = self.body.is_some() || self.pre_block.is_some();

        let leading_icon = match (self.icon, self.fallback_icon) {
            (Some(icon), _) => Some(icon),
            (None, Some(fallback)) => Some(
                Icon::new(fallback)
                    .size(Feedback::BANNER_ICON)
                    .color(accent)
                    .into_any_element(),
            ),
            (None, None) => None,
        };

        // `flex_1 + min_w_0` on every flex item in the chain lets the title
        // and body wrap to the banner's width instead of overflowing on long
        // error messages.
        let content = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(Spacing::XXS)
            .child(
                div()
                    .text_size(FontSizes::BASE)
                    .text_color(if is_multiline {
                        title_color
                    } else {
                        text_color
                    })
                    .when(is_multiline, |el| el.font_weight(FontWeight::SEMIBOLD))
                    .child(self.title),
            )
            .when_some(self.body, |el, body| {
                el.child(
                    div()
                        .text_size(FontSizes::BASE)
                        .text_color(text_color)
                        .child(body),
                )
            })
            .when_some(self.pre_block, |el, pre| {
                el.child(
                    // The Markdown view lays its text out after the first
                    // frame, so the block names its text itself for
                    // assistive technology.
                    div()
                        .id("banner-pre")
                        .role(gpui::Role::Label)
                        .aria_label(pre.clone())
                        .px(Spacing::SM)
                        .py(Spacing::XS)
                        .bg(pre_field)
                        .font_family(crate::fonts::editor_family(cx))
                        .text_size(FontSizes::XS)
                        .text_color(text_color)
                        .child(selectable_pre(pre)),
                )
            });

        let banner = div()
            .relative()
            .flex()
            .w_full()
            .min_w_0()
            .when(is_multiline, |el| el.items_start())
            .when(!is_multiline, |el| el.items_center())
            .gap(Feedback::BANNER_GAP)
            .py(Feedback::BANNER_PADDING_Y)
            .px(Feedback::BANNER_PADDING_X)
            .child(Chamfer::new(ChamferCut::INPUT).fill(field))
            .when_some(leading_icon, |el, icon| {
                el.child(div().flex_shrink_0().flex().items_center().child(icon))
            })
            .child(content)
            .when_some(self.actions, |el, actions| {
                el.child(div().flex_shrink_0().child(actions))
            });

        crate::selector::with_optional_id(banner, self.id)
    }
}
