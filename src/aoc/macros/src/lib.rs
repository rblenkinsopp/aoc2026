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

#[proc_macro]
pub fn static_array(arguments: TokenStream) -> TokenStream {
    let mut tokens = arguments.into_iter();
    let value: Vec<_> = tokens
        .by_ref()
        .take_while(|token| token.to_string() != ";")
        .collect();
    let length: TokenStream = tokens.collect();
    assert!(!length.is_empty(), "expected a length after `;`");

    let last = value.last().expect("expected a value").to_string();
    let kind = match last.as_str() {
        "true" | "false" => "bool",
        literal => [
            "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize",
            "f32", "f64",
        ]
        .iter()
        .find(|suffix| literal.ends_with(*suffix))
        .expect("expected a value with a type suffix, such as `0u16`"),
    };

    let value = TokenStream::from_iter(value);
    let array = format!("::aoc::StaticArray<{kind}, {{ {length} }}>");
    format!("{{ static ARRAY: {array} = ::aoc::StaticArray::new({value}); ARRAY.take() }}")
        .parse()
        .unwrap()
}
