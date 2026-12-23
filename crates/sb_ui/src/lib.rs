//! Papan tempur dan menu, sebagai HTML.
mod aksi;
#[cfg(target_arch = "wasm32")]
mod web;

pub use aksi::baca_aksi;
#[cfg(target_arch = "wasm32")]
pub use web::Ui;
