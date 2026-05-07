use wasm_bindgen::prelude::*;

mod parser;

#[wasm_bindgen]
pub fn convert_md(input: &str) -> Result<JsValue, JsValue> {
    // 1. Call your existing parser logic
    let processed = parser::process_markdown(input);

    // 2. Convert the Rust struct to a format Next.js understands
    // You'll need the 'serde-wasm-bindgen' crate for this
    serde_wasm_bindgen::to_value(&processed)
        .map_err(|e| JsValue::from_str(&e.to_string()))
}