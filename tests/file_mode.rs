//! End-to-end check of `ddlds!(file ...)`: the schema is loaded from
//! `tests/schema.sql` at compile time and expanded into a struct.

use ddlds::ddlds;

// The path is resolved relative to the crate root (where `Cargo.toml` lives).
ddlds!(file "tests/schema.sql");

#[test]
fn struct_is_generated_from_file() {
    let table_row = T1 {
        id: 7,
        value: "hello".to_string(),
    };
    assert_eq!(table_row.id, 7);
    assert_eq!(table_row.value, "hello");

    let another_table_another_row = T2 {
        id: Some("hello".to_string()),
        value: 43.0,
    };
    assert_eq!(another_table_another_row.id, Some("hello".to_string()));
    assert_eq!(another_table_another_row.value, 43.0);
}
