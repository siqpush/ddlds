#![feature(proc_macro_value)]

mod ddl;
mod dtconv;
use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use sqlparser::ast::Visitor;
use sqlparser::dialect::GenericDialect;
use sqlparser::parser::Parser;
use std::error::Error;
use syn::ItemConst;

#[proc_macro_attribute]
pub fn ddlds(attr: TokenStream, item: TokenStream) -> TokenStream {
    match ddlds_impl(attr.into(), item.into()) {
        Ok(ts) => ts.into(),
        Err(e) => panic!("{}", e.to_string()),
    }
}

fn ddlds_impl(_attr: TokenStream2, item: TokenStream2) -> syn::Result<TokenStream2> {
    let parsed: ItemConst = match syn::parse2(item) {
        Ok(parsed) => parsed,
        Err(e) => {
            return Err(syn::Error::new(
                e.span(),
                e.source().map(|v| v.to_string()).unwrap_or(e.to_string()),
            ))
        }
    };
    // the "Create Table ..." expression as a string
    let sql = match &*parsed.expr {
        syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(s),
            ..
        }) => s.value(),
        other => return Err(syn::Error::new_spanned(other, "expected a string literal")),
    };

    // parsed into `Create` type
    if let Ok(statements) = Parser::new(&GenericDialect {})
        .try_with_sql(&sql)
        .and_then(|mut p| p.parse_statements())
    {
        let mut create_stmt = ddl::CreateStatement::new();

        for statement in statements {
            let _flow = create_stmt.pre_visit_statement(&statement);
        }
        // `CreateStatement` type to_string gives the string representation of the struct statement
        let code: TokenStream2 = create_stmt.to_string().parse().map_err(|e| {
            syn::Error::new_spanned(
                &parsed.expr,
                format!("{e}"),
            )
        })?;
        return Ok(quote! { #code });
    }
    Err(syn::Error::new_spanned(
        sql,
        "Failed to parse SQL statements",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use quote::quote;

    #[test]
    fn expands_to_expected_tokens() {
        let item = quote! { const S: &str = "Create Table T1 (id Int, Value String)"; };

        let out = ddlds_impl(quote! {}, item);

        assert!(out.is_ok());

        let out = out.unwrap();

        let expected = quote! {
            struct Foo {}
            impl Foo {
                pub fn new() -> Self { Self {} }
                pub fn get_name(&self) -> String {
                    String::from("Create Table T1 (id: Int, Value: String)")
                }
            }
        };

        // Compare token *strings* — both go through the same tokenizer,
        // so spacing is normalized identically.
        assert_eq!(out.to_string(), expected.to_string());
    }

    #[test]
    fn rejects_non_const() {
        let item = quote! { fn nope() {} };
        assert!(ddlds_impl(quote! {}, item).is_err());
    }
}