//! Browser entry point for server-rendered pages.
#![cfg(target_arch = "wasm32")]

use app::root;
use leptos::mount::hydrate_body;
use wasm_bindgen::prelude::wasm_bindgen;

/// Attach the client to the existing server-rendered document.
#[wasm_bindgen]
pub fn hydrate() {
    hydrate_body(root);
}
