use noryx_ui::catalog::table_model::{Column, Kind, Model, Value};
pub(super) fn model(count: usize) -> Model {
    assert!(count <= 1000);
    Model::new(
        vec![
            Column {
                id: "name".into(),
                label: "Name".into(),
                kind: Kind::Text,
            },
            Column {
                id: "status".into(),
                label: "Status".into(),
                kind: Kind::Choices(vec!["Ready".into(), "Offline".into()]),
            },
            Column {
                id: "capacity".into(),
                label: "Capacity".into(),
                kind: Kind::Number,
            },
        ],
        (0..count)
            .map(|i| {
                vec![
                    Value::Text(format!("Example {:03}", i + 1)),
                    Value::Choice(if i % 3 == 0 { "Offline" } else { "Ready" }.into()),
                    Value::Number(((i * 13) % 400) as f64),
                ]
            })
            .collect(),
    )
    .expect("Bounded synthetic model")
}

pub(super) fn display(column: &Column, value: &Value) -> String {
    match (column.id.as_str(), value) {
        ("capacity", Value::Number(value)) => format!("{value:03.0} units"),
        _ => value.display(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_columns_and_capacity_labels_survive_numeric_filtering() {
        let mut table = model(3);
        assert_eq!(
            table
                .columns
                .iter()
                .map(|column| column.label.as_str())
                .collect::<Vec<_>>(),
            ["Name", "Status", "Capacity"]
        );
        assert_eq!(display(&table.columns[2], table.cell(0, 2)), "000 units");
        table
            .filter(2, noryx_ui::catalog::table_model::Filter::AtLeast(13.))
            .unwrap();
        assert_eq!(table.row_count(), 2);
        assert_eq!(display(&table.columns[2], table.cell(0, 2)), "013 units");
    }
}
