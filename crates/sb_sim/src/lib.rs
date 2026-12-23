//! Simulasi Sayap Bara. Tidak mengenal browser maupun GPU.
pub mod kamera;
pub mod terbang;

pub use kamera::Kamera;
pub use terbang::{Keadaan, Penerbang};
