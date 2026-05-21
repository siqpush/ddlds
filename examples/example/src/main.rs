use ddlds::*;

#[ddlds]
const S: &str = "Create Table T1 (id int not null, Value varchar(10) null);";

fn main() {
    let _t1 = T1 {
        id: 1,
        Value: None,
    };

}
