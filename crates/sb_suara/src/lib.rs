//! Semua bunyi dan musik disintesis dari kode.
pub mod gamelan;
pub mod sintesis;

#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(target_arch = "wasm32")]
pub use web::Suara;

#[cfg(not(target_arch = "wasm32"))]
mod bisu {
    use glam::Vec3;
    use sb_kontrak::{KeadaanMusik, PesanBunyi};

    /// Pemutar WebAudio. Di luar browser tidak berbunyi, supaya bisa diuji di mana saja.
    #[derive(Default)]
    pub struct Suara {}

    impl Suara {
        /// Panggil dari dalam sentuhan atau ketukan pertama pemain.
        pub fn hidupkan(&mut self) -> Result<(), String> {
            Ok(())
        }
        /// 0..1
        pub fn keras(&mut self, _musik: f32, _bunyi: f32) {}
        pub fn putar(&mut self, _p: &PesanBunyi, _telinga: Vec3, _kanan: Vec3) {}
        /// Tiap bingkai: deru angin dan pengurut nada.
        pub fn langkah(&mut self, _dt: f32, _k: &KeadaanMusik) {}
    }
}
#[cfg(not(target_arch = "wasm32"))]
pub use bisu::Suara;
