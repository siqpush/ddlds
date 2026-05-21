use ddlds::*;

#[ddlds]
const S: &str = "Create Table T1 (id int not null, Value varchar(10) null);";

#[ddlds]
const S: &str = "Create Table T3 AS (Select * FROM T2);";

fn main() {
    let t1 = T1 {
        id: 1,
        Value: None,
    };

}
