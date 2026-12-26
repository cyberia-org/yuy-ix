use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn videos_json(category: &str, query: &str) -> String {
    yuy_ix_core::videos_json(category, query)
}

#[wasm_bindgen]
pub fn watchlist_summary_json(ids_csv: &str) -> String {
    yuy_ix_core::watchlist_summary_json(ids_csv)
}

#[wasm_bindgen]
pub fn angel_contract(seed: u32) -> String {
    yuy_ix_core::angel_contract(seed).to_string()
}

#[wasm_bindgen]
pub fn channel_meta_json() -> String {
    yuy_ix_core::channel_meta_json()
}

#[wasm_bindgen]
pub fn channel_url() -> String {
    yuy_ix_core::CHANNEL_URL.to_string()
}

#[wasm_bindgen]
pub fn categories_json() -> String {
    yuy_ix_core::categories_json()
}

#[wasm_bindgen]
pub fn viewport_tier(width: u32) -> String {
    yuy_ix_core::viewport_tier(width).to_string()
}
