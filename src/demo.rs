use crate::models::{Column, Index, Table};

pub fn tables() -> Vec<Table> {
    vec![
        table(
            "products",
            &[
                ("name", "text"),
                ("price", "numeric(10,2)"),
                ("category_id", "int4"),
            ],
        ),
        table("categories", &[("name", "text")]),
        table(
            "orders",
            &[
                ("user_id", "int4"),
                ("product_id", "int4"),
                ("quantity", "int4"),
            ],
        ),
        table("users", &[("email", "text")]),
    ]
}

fn table(name: &str, fields: &[(&str, &str)]) -> Table {
    let mut columns = vec![Column {
        name: "id".into(),
        data_type: "int4".into(),
        primary_key: true,
        nullable: false,
    }];

    for &(field, data_type) in fields {
        columns.push(Column {
            name: field.into(),
            data_type: data_type.into(),
            primary_key: false,
            nullable: false,
        });
    }

    Table {
        name: name.into(),
        columns,
        indexes: vec![Index {
            name: format!("{name}_pkey"),
            columns: vec!["id".into()],
            unique: true,
        }],
    }
}

#[test]
fn check_tables() {
    let tables = tables();

    assert_eq!(tables.len(), 4);

    for table in &tables {
        assert!(table.columns[0].primary_key);
        assert_eq!(table.indexes[0].columns, ["id"]);
    }
}
