mod ddl;
mod dtconv;

use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use sqlparser::ast::Visitor;
use sqlparser::dialect::GenericDialect;
use sqlparser::parser::Parser;
use syn::parse::{Parse, ParseStream};

/// A parsed `ddlds!` invocation: an optional `file` keyword followed by a
/// string literal — inline SQL, or (with `file`) a path to a `.sql` file.
struct DdldsInput {
    from_file: bool,
    literal: syn::LitStr,
}

impl Parse for DdldsInput {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let from_file = if input.peek(syn::Ident) {
            let keyword: syn::Ident = input.parse()?;
            if keyword != "file" {
                return Err(syn::Error::new_spanned(
                    keyword,
                    "expected a string literal, or `file \"path\"`",
                ));
            }
            true
        } else {
            false
        };

        let literal: syn::LitStr = input.parse()?;

        if !input.is_empty() {
            return Err(input.error("unexpected tokens after the SQL string"));
        }

        Ok(DdldsInput { from_file, literal })
    }
}

/// Expands `ddlds!(...)` into the Rust structs described by a SQL `CREATE TABLE`.
///
/// * `ddlds!("Create Table ...")` — the literal **is** the SQL DDL.
/// * `ddlds!(file "schema.sql")` — the literal is a **path to a `.sql` file**,
///   resolved relative to the crate root (the directory containing
///   `Cargo.toml`). The file is read at compile time.
///
/// Note: `include_str!` cannot be used by the caller instead — a macro sees the
/// *unexpanded* `include_str!(..)` tokens, never the file contents, so reading
/// the file is the macro's job.
pub fn ddlds_impl(input: TokenStream2) -> syn::Result<TokenStream2> {
    let DdldsInput { from_file, literal } = syn::parse2(input)?;

    // In `file` mode `tracked` holds the absolute path that was read, so an
    // `include_bytes!` can be emitted to make the compiler rebuild when the
    // schema file changes.
    let (sql, tracked) = if from_file {
        let path = literal.value();
        let absolute = std::fs::canonicalize(&path).map_err(|e| {
            syn::Error::new_spanned(
                &literal,
                format!("`ddlds!(file ...)`: cannot find `{path}`: {e}"),
            )
        })?;
        let sql = std::fs::read_to_string(&absolute).map_err(|e| {
            syn::Error::new_spanned(
                &literal,
                format!("`ddlds!(file ...)`: cannot read `{path}`: {e}"),
            )
        })?;
        (sql, Some(absolute))
    } else {
        (literal.value(), None)
    };

    let Ok(statements) = Parser::new(&GenericDialect {})
        .try_with_sql(&sql)
        .and_then(|mut p| p.parse_statements())
    else {
        return Err(syn::Error::new_spanned(
            &literal,
            "Failed to parse SQL statements",
        ));
    };

    let mut create_stmt = ddl::CreateStatement::new();
    for statement in statements {
        let _flow = create_stmt.pre_visit_statement(&statement);
    }

    // `CreateStatement`'s `Display` yields the struct source; re-tokenize it.
    let code: TokenStream2 = create_stmt
        .to_string()
        .parse()
        .map_err(|e| syn::Error::new_spanned(&literal, format!("{e}")))?;

    // Tie the build to the schema file so edits to it trigger a recompile.
    let tracking = match tracked {
        Some(absolute) => {
            let absolute = absolute.to_str().ok_or_else(|| {
                syn::Error::new_spanned(&literal, "schema file path is not valid UTF-8")
            })?;
            quote! { const _: &[u8] = include_bytes!(#absolute); }
        }
        None => TokenStream2::new(),
    };

    Ok(quote! {
        #code
        #tracking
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
    fn reads_sql_from_file() {
        let mut path = std::env::temp_dir();
        path.push("ddlds_reads_sql_from_file.sql");
        std::fs::write(
            &path,
            "Create Table T1 (id UTinyInt not null, Value Text not null)",
        )
        .expect("write temp schema");

        let path = path.to_str().expect("utf-8 temp path");
        let out = ddlds_impl(quote! { file #path })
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
        assert!(ddlds_impl(quote! { file "definitely/not/here/schema.sql" }).is_err());
    }

    #[test]
    fn rejects_unknown_keyword() {
        assert!(ddlds_impl(quote! { bogus "Create Table T (id Int not null)" }).is_err());
    }
}
