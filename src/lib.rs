use proc_macro::TokenStream;

#[proc_macro]
pub fn ddlds(input: TokenStream) -> TokenStream {
    match ddlds_core::ddlds_impl(input.into()) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.into_compile_error().into(),
    }
}

#[proc_macro]
pub fn ddlds_from_file(input: TokenStream) -> TokenStream {
    match ddlds_core::ddlds_from_file_impl(input.into()) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.into_compile_error().into(),
    }
}
