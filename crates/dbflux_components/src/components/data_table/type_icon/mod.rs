use crate::icons::AppIcon;

use super::model::{ColumnKind, ColumnSpec};

/// The icon a grid header draws for a column's type, in place of the type
/// text, so a column is no wider than its name. `None` when the driver
/// reported no type.
pub(crate) fn column_type_icon(column: &ColumnSpec) -> Option<AppIcon> {
    if column.type_name.is_empty() {
        return None;
    }

    let icon = match column.kind {
        ColumnKind::Bool => AppIcon::ToggleRight,
        ColumnKind::Integer | ColumnKind::Float => AppIcon::Numbers,
        ColumnKind::Json => AppIcon::Braces,
        ColumnKind::Bytes => AppIcon::HardDrive,
        ColumnKind::Text | ColumnKind::Unknown => text_type_icon(&column.type_name),
    };

    Some(icon)
}

/// Text-like types the coarse kind does not split: identifiers and times
/// get their own icon, other text the text icon, anything else the generic
/// column icon.
fn text_type_icon(type_name: &str) -> AppIcon {
    let lower = type_name.to_ascii_lowercase();

    if lower.contains("uuid") || lower.contains("objectid") {
        AppIcon::FingerprintPattern
    } else if lower.contains("date") || lower.contains("time") || lower.contains("interval") {
        AppIcon::Clock
    } else if lower.contains("char")
        || lower.contains("text")
        || lower.contains("string")
        || lower.contains("clob")
    {
        AppIcon::CaseSensitive
    } else if lower.contains("bool") {
        AppIcon::ToggleRight
    } else if lower.contains("json") || lower.contains("bson") {
        AppIcon::Braces
    } else {
        AppIcon::Columns
    }
}

#[cfg(test)]
mod tests;
