/*
   Parses DDL statements using the datafusion-sqlparser-rs library.
   Parsed sql statements are attempted to be converted a `CreateStatement`,
   which is then turned back into code via its display implementation and then quoted.
*/
use crate::dtconv::conv;
use sqlparser::ast::{ColumnDef, ColumnOption, Expr, Statement, TableFactor, Visitor};
use std::fmt::{Display, Formatter};
use std::ops::ControlFlow;

#[derive(Debug, Default)]
pub struct CreateStatement {
    tables: Vec<Table>,
}

impl CreateStatement {
    pub fn new() -> Self {
        Self::default()
    }
}

#[derive(Debug)]
struct Table {
    name: String,
    fields: Vec<Field>,
}

impl Table {
    pub fn new(t: impl ToString) -> Self {
        Self {
            name: t.to_string(),
            fields: vec![],
        }
    }
    pub fn add_field(&mut self, field: Field) {
        self.fields.push(field);
    }
}
#[derive(Debug, Default)]
struct Field {
    name: String,
    data_type: String,
    nullable: bool,
}

impl Field {
    pub fn new(field: &ColumnDef) -> Self {
        for option in &field.options {
            if option.option == ColumnOption::NotNull {
                return Self {
                    name: field.name.to_string(),
                    data_type: conv(&field.data_type),
                    nullable: false,
                };
            }
        }
        Self {
            name: field.name.to_string(),
            data_type: conv(&field.data_type),
            nullable: true,
        }
    }
}

impl Visitor for CreateStatement {
    type Break = ();

    fn pre_visit_table_factor(&mut self, _table_factor: &TableFactor) -> ControlFlow<Self::Break> {
        println!("Pre-visiting table factor: {:?}", _table_factor);
        ControlFlow::Continue(())
    }

    fn post_visit_table_factor(&mut self, _table_factor: &TableFactor) -> ControlFlow<Self::Break> {
        println!("Post-visiting table factor: {:?}", _table_factor);
        ControlFlow::Continue(())
    }

    fn pre_visit_expr(&mut self, _expr: &Expr) -> ControlFlow<Self::Break> {
        println!("Pre-visiting expression: {:?}", _expr);
        ControlFlow::Continue(())
    }

    fn post_visit_expr(&mut self, _expr: &Expr) -> ControlFlow<Self::Break> {
        println!("Post-visiting expression: {:?}", _expr);
        ControlFlow::Continue(())
    }

    fn pre_visit_statement(&mut self, _statement: &Statement) -> ControlFlow<Self::Break> {
        if let Statement::CreateTable(create_statement) = _statement {
            assert_eq!(create_statement.name.0.len(), 1);
            for name in &create_statement.name.0 {
                let mut table = Table::new(name);
                for column in &create_statement.columns {
                    table.add_field(Field::new(column));
                }
                self.tables.push(table);
            }
        }
        ControlFlow::Continue(())
    }

    fn post_visit_statement(&mut self, _statement: &Statement) -> ControlFlow<Self::Break> {
        println!("Post-visiting statement: {:?}", _statement);
        ControlFlow::Continue(())
    }
}

impl Display for CreateStatement {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        for table in &self.tables {
            writeln!(f, "{table}")?;
        }
        Ok(())
    }
}

impl Display for Table {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "pub struct {} {{", self.name)?;
        let field_count = self.fields.len();
        for (index, field) in self.fields.iter().enumerate() {
            if index == field_count - 1 {
                writeln!(f, "{field}")?;
            } else {
                writeln!(f, "{field},")?;
            }
        }
        writeln!(f, "}}")?;
        Ok(())
    }
}

impl Display for Field {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        if self.nullable {
            write!(f, "{}: Option<{}>", self.name, self.data_type)
        } else {
            write!(f, "{}: {}", self.name, self.data_type)
        }
    }
}

#[cfg(test)]
mod test_display {
    use crate::ddl::{Field, Table};
    use crate::dtconv::conv;
    use sqlparser::ast::DataType;
    fn sample_field() -> Field {
        let mut field = Field::default();
        field.name = "id".to_string();
        field.data_type = conv(&DataType::Int(Some(2)));
        field.nullable = false;
        field
    }

    fn sample_field_is_null() -> Field {
        let mut field = Field::default();
        field.name = "id".to_string();
        field.data_type = conv(&DataType::Int(Some(2)));
        field.nullable = true;
        field
    }

    fn sample_table() -> Table {
        let mut table = Table::new("users");
        table.fields.push(sample_field());
        table
    }

    #[test]
    fn test_field_display() {
        let expected = "id: i32";
        assert_eq!(sample_field().to_string(), expected);
    }

    #[test]
    fn test_field_display_nullable() {
        let expected = "id: Option<i32>";
        assert_eq!(sample_field_is_null().to_string(), expected);
    }

    #[test]
    fn test_table_display() {
        let expected = "pub struct users {\nid: i32\n}\n";
        assert_eq!(sample_table().to_string(), expected);
    }
}
