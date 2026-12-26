use std::io::Cursor;

use wasm_bindgen::prelude::*;

use crate::{HeadMode, head_stream};

/// Outputs the leading N lines or N bytes of input.
#[wasm_bindgen]
pub fn run_head(input: &str, count: usize, by_bytes: bool) -> String {
    let mode = if by_bytes {
        HeadMode::Bytes(count as u64)
    } else {
        HeadMode::Lines(count as u64)
    };
    let mut out = Vec::new();
    let _ = head_stream(Cursor::new(input.as_bytes()), &mut out, mode);
    String::from_utf8_lossy(&out).into_owned()
}
