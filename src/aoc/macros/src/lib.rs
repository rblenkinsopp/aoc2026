use proc_macro::TokenStream;

#[proc_macro_attribute]
pub fn main(arguments: TokenStream, item: TokenStream) -> TokenStream {
    let name = item
        .clone()
        .into_iter()
        .skip_while(|token| token.to_string() != "fn")
        .nth(1)
        .expect("expected a function");
    let entry = format!("::aoc::__main_impl!({name} {arguments});");
    TokenStream::from_iter([item, entry.parse().unwrap()])
}
