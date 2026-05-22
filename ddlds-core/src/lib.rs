mod ddl;
mod dtconv;

use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use sqlparser::ast::Visitor;
use sqlparser::dialect::GenericDialect;
use sqlparser::parser::Parser;

/// Parses SQL DDL and emits the corresponding Rust structs.
///
/// `span` is only used to attach error messages to a useful source location.
fn generate(sql: &str, span: &syn::LitStr) -> syn::Result<TokenStream2> {
    let Ok(statements) = Parser::new(&GenericDialect {})
        .try_with_sql(sql)
        .and_then(|mut p| p.parse_statements())
    else {
        return Err(syn::Error::new_spanned(
            span,
            "Failed to parse SQL statements",
        ));
    };

    let mut create_stmt = ddl::CreateStatement::new();
    for statement in statements {
        let _flow = create_stmt.pre_visit_statement(&statement);
    }

    // `CreateStatement`'s `Display` yields the struct source; re-tokenize it.
    create_stmt
        .to_string()
        .parse()
        .map_err(|e| syn::Error::new_spanned(span, format!("{e}")))
}

/// Expands `ddlds!("Create Table ...")`  — the string literal **is** the SQL DDL.
///
/// Note: "Create Table ..." can also be a const expression.
pub fn ddlds_impl(input: TokenStream2) -> syn::Result<TokenStream2> {
    match syn::parse2::<syn::LitStr>(input.clone()) {
        Ok(literal) => generate(&literal.value(), &literal),
        Err(e) => Err(syn::Error::new_spanned(
            e.span().source_text(),
            input.to_string() + " is an invalid expression type - must use string literal.",
        )),
    }
}

/// Expands `ddlds_from_file!("schema.sql")` — the string literal is a path to a
/// `.sql` file, resolved relative to the crate root (the directory containing
/// `Cargo.toml`) and read at compile time.
pub fn ddlds_from_file_impl(input: TokenStream2) -> syn::Result<TokenStream2> {
    let literal: syn::LitStr = syn::parse2(input)?;
    let path = literal.value();

    let absolute = std::fs::canonicalize(&path).map_err(|e| {
        syn::Error::new_spanned(
            &literal,
            format!("`ddlds_from_file!`: cannot find `{path}`: {e}"),
        )
    })?;
    let sql = std::fs::read_to_string(&absolute).map_err(|e| {
        syn::Error::new_spanned(
            &literal,
            format!("`ddlds_from_file!`: cannot read `{path}`: {e}"),
        )
    })?;

    let code = generate(&sql, &literal)?;

    // Emit `include_bytes!` so the compiler rebuilds when the schema changes.
    let absolute = absolute
        .to_str()
        .ok_or_else(|| syn::Error::new_spanned(&literal, "schema file path is not valid UTF-8"))?;

    Ok(quote! {
        #code
        const _: &[u8] = include_bytes!(#absolute);
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use quote::quote;

    #[test]
    fn expands_to_expected_tokens() {
        let input = quote! { "Create Table T1 (id UTinyInt not null, Value Text not null)" };

        let out = ddlds_impl(input).expect("inline SQL should expand");

        let expected = quote! {
            pub struct T1 {
                id: u8,
                Value: String
            }
        };

        // Compare token *strings* — both go through the same tokenizer,
        // so spacing is normalized identically.
        assert_eq!(out.to_string(), expected.to_string());
    }

    #[test]
    fn rejects_non_string() {
        assert!(ddlds_impl(quote! { fn nope() {} }).is_err());
    }

    #[test]
    fn rejects_trailing_tokens() {
        assert!(ddlds_impl(quote! { "Create Table T (id Int not null)" oops }).is_err());
    }

    #[test]
    fn reads_sql_from_file() {
        let mut path = std::env::temp_dir();
        path.push("ddlds_reads_sql_from_file.sql");
        std::fs::write(
            &path,
            "Create Table T1 (id UTinyInt not null, Value Text not null)",
        )
        .expect("write temp schema");

        let path = path.to_str().expect("utf-8 temp path");
        let out = ddlds_from_file_impl(quote! { #path })
            .expect("file mode should succeed")
            .to_string();

        assert!(out.contains("struct T1"), "generated struct missing: {out}");
        assert!(
            out.contains("include_bytes"),
            "missing rebuild tracking: {out}"
        );
    }

    #[test]
    fn missing_file_errors() {
        assert!(ddlds_from_file_impl(quote! { "definitely/not/here/schema.sql" }).is_err());
    }
}
