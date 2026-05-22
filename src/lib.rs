use proc_macro::TokenStream;

/// Generates Rust structs from a SQL `CREATE TABLE` statement.
///
/// ```ignore
/// ddlds!("Create Table users (id Int not null, name Text not null)");
/// ddlds!(file "../tests/schema.sql");
/// ```
#[proc_macro]
pub fn ddlds(input: TokenStream) -> TokenStream {
    match ddlds_core::ddlds_impl(input.into()) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.into_compile_error().into(),
    }
}
