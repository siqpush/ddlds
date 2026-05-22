/// Integration Test

#[test]
fn generated_from_file() {
    use ddlds::ddlds_from_file;
    ddlds_from_file!("tests/schema.sql");

    let table_row = T1 {
        id: 1,
        name: Some("abc".to_string()),
        value: Some(1.0),
    };
    assert_eq!(table_row.id, 1);
    assert_eq!(table_row.name, Some("abc".to_string()));
    assert_eq!(table_row.value, Some(1.0));
}

#[test]
fn generated_from_inline_text() {
    use ddlds::ddlds;
    ddlds!("CREATE TABLE T1 (id INT NOT NULL, name TEXT, value FLOAT NULL);");

    let table_row = T1 {
        id: 1,
        name: Some("abc".to_string()),
        value: Some(1.0),
    };
    assert_eq!(table_row.id, 1);
    assert_eq!(table_row.name, Some("abc".to_string()));
    assert_eq!(table_row.value, Some(1.0));
}
