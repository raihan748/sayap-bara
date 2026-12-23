//! Titik masuk browser. Logika kendali dan kelancaran tidak menyentuh browser supaya bisa diuji di mana saja.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
#[cfg(any(target_arch = "wasm32", test))]
mod film;
mod irama;
mod kendali;
mod laga;
mod pemandu;
mod pembuka;

#[cfg(target_arch = "wasm32")]
mod dengar;
#[cfg(target_arch = "wasm32")]
mod jembatan;
#[cfg(target_arch = "wasm32")]
mod papan;
#[cfg(target_arch = "wasm32")]
mod permainan;
