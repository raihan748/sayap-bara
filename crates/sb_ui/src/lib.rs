//! Papan tempur dan menu, sebagai HTML.
mod aksi;
mod halaman;
mod hud;
mod rupa;
mod syarat;
#[cfg(target_arch = "wasm32")]
mod web;

pub use aksi::{baca_aksi, tulis_aksi};
pub use halaman::html;
pub use hud::{Hud, Ubah, rangka};
pub use syarat::*;
#[cfg(target_arch = "wasm32")]
pub use web::Ui;
