//! Lintasan matahari. Dipakai pembangkit pulau (memanggang bayangan) dan penggambar,
//! jadi rumusnya hanya boleh ada di sini.
use glam::Vec3;
use std::f32::consts::TAU;

/// `jam` 0..1: 0 tengah malam, 0,25 terbit, 0,5 siang, 0,75 terbenam.
pub fn arah_matahari(jam: f32) -> Vec3 {
    let a = (jam - 0.25) * TAU;
    let naik = a.sin();
    Vec3::new(a.cos() * 0.86, naik, 0.36 - 0.2 * naik).normalize()
}

pub fn arah_bulan(jam: f32) -> Vec3 {
    let s = arah_matahari(jam);
    Vec3::new(-s.x, -s.y * 0.92 + 0.08, -s.z * 0.6 + 0.25).normalize()
}
