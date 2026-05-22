use ddlds::ddlds;

// `label` has no `null`/`not null`, so it becomes `Option<String>`.
ddlds!("Create Table T1 (id Int not null, label Text)");

fn main() {
    let t1 = T1 { id: 1, label: None };
    println!("id={}, label={:?}", t1.id, t1.label);
}
