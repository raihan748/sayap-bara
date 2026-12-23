//! Menggambar semua `Gambar` selain benda padat dan makhluk.
use crate::gl::*;
use crate::pelukis::{Adegan, Mutu};

pub struct Vfx {}

impl Vfx {
    pub fn baru(_gl: &Gl) -> Result<Self, String> {
        Ok(Self {})
    }
    /// Sesudah semua benda padat dan awan. Pencampuran sudah ONE, ONE_MINUS_SRC_ALPHA; kedalaman hanya dibaca.
    pub fn gambar(&mut self, _gl: &Gl, _a: &Adegan, _mutu: Mutu, _hitung: &Hitung) {}
}
