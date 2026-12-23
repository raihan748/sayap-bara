//! Menggambar `Gambar::Benda` dan `Gambar::Sosok` dari `benda.sbm` dan `musuh.sbm`.
use crate::gl::*;
use crate::model::Model;
use crate::pelukis::{Adegan, Mutu};

pub struct SosokGpu {}

impl SosokGpu {
    pub fn baru(_gl: &Gl) -> Result<Self, String> {
        Ok(Self {})
    }
    /// `nama` adalah `benda` atau `musuh`.
    pub fn pasang(&mut self, _gl: &Gl, _nama: &str, _m: &Model) -> Result<(), String> {
        Ok(())
    }
    /// Bersama benda padat lain: menulis kedalaman, alfa keluaran adalah kekuatan bloom.
    pub fn gambar(&mut self, _gl: &Gl, _a: &Adegan, _mutu: Mutu, _hitung: &Hitung) {}
}
