//! Simulasi Sayap Bara. Tidak mengenal browser maupun GPU.
pub mod cerita;
pub mod kamera;
pub mod tempur;
pub mod terbang;
pub mod ulti;

pub use cerita::Cerita;
pub use kamera::Kamera;
pub use tempur::Tempur;
pub use terbang::{Keadaan, Penerbang};
