# DDLDS
### Rust macro to convert sql create statements to data structures.

### Goals
  - Unify SQL table definitions with rust structs and reduce the possibility of errors.
  - Simplify the process of writing out many rust structs from auto-generated SQL DDL.

### Notes
  - Opinionated data type conversions (i.e., INT → i32 but could also be i64.).
  - All structs and associated fields currently made pub.
  - Not all types are supported (e.g., XML, JSON, etc. *plans to enable features for common crates supporting common types).
  - SQL parsing logic handled using sqlparser-rs (`https://github.com/apache/datafusion-sqlparser-rs`). 

### Examples
   * <b>From inline text</b>
```rust

use ddlds::ddlds;

ddlds::ddlds!("Create Table T1 (id UTinyInt null, value Text not null);");

fn main() {
    let data_structure = T1 {
        id: 1,
        value: "abc".to_string(),
    };
    assert_eq!(data_structure.id, 1);
    assert_eq!(data_structure.value, "abc");
}
```
   * <b>From file</b>
```rust

ddlds::ddlds_from_file!("tests/schema.sql");

fn main() {
    let data_structure = T1 {
        id: 1,
        value: "abc".to_string(),
    };
    assert_eq!(data_structure.id, 1);
    assert_eq!(data_structure.value, "abc");
}
```

