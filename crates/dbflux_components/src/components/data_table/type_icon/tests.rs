use std::sync::Arc;

use gpui::TextAlign;

use super::column_type_icon;
use crate::components::data_table::model::{ColumnKind, ColumnSpec};
use crate::icons::AppIcon;

fn column(type_name: &str, kind: ColumnKind) -> ColumnSpec {
    ColumnSpec {
        id: Arc::from("c"),
        title: Arc::from("c"),
        kind,
        align: TextAlign::Left,
        type_name: Arc::from(type_name),
    }
}

#[test]
fn each_kind_draws_its_icon() {
    let cases = [
        ("bool", ColumnKind::Bool, AppIcon::ToggleRight),
        ("int8", ColumnKind::Integer, AppIcon::Numbers),
        ("double", ColumnKind::Float, AppIcon::Numbers),
        ("jsonb", ColumnKind::Json, AppIcon::Braces),
        ("bytea", ColumnKind::Bytes, AppIcon::HardDrive),
        ("varchar(255)", ColumnKind::Text, AppIcon::CaseSensitive),
        ("uuid", ColumnKind::Text, AppIcon::FingerprintPattern),
        ("timestamptz", ColumnKind::Text, AppIcon::Clock),
        ("DATE", ColumnKind::Text, AppIcon::Clock),
        ("inet", ColumnKind::Unknown, AppIcon::Columns),
    ];

    for (type_name, kind, expected) in cases {
        assert_eq!(
            column_type_icon(&column(type_name, kind)),
            Some(expected),
            "{type_name}"
        );
    }
}

#[test]
fn a_column_without_a_type_draws_no_icon() {
    assert_eq!(column_type_icon(&column("", ColumnKind::Unknown)), None);
}
