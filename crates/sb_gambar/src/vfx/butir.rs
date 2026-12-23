//! Kolam butir: dilepas oleh `Gambar::Butir`, digerakkan di sini sampai mati.
use crate::pelukis::Mutu;
use glam::Vec3;
use sb_kontrak::Gambar;
use sb_kontrak::tampil::Papan;
use std::collections::VecDeque;

/// Hambatan udara per detik.
const HAMBAT: f32 = 1.6;
const UMUR_PALING: f32 = 20.0;

pub fn batas(mutu: Mutu) -> usize {
    match mutu {
        Mutu::Rendah => 600,
        Mutu::Sedang => 1500,
        Mutu::Tinggi => 3000,
    }
}

/// Angka terhingga dan masuk akal untuk dunia 4 km.
pub fn waras(v: &[f32]) -> bool {
    v.iter().all(|x| x.is_finite() && x.abs() < 1.0e6)
}

#[derive(Clone, Copy, Debug)]
pub struct Butir {
    pub jenis: Papan,
    pub pos: Vec3,
    pub laju: Vec3,
    pub usia: f32,
    pub umur: f32,
    pub besar: f32,
    pub jatuh: f32,
    pub warna: [f32; 4],
    pub nyala: f32,
    pub benih: f32,
}

pub struct Kolam {
    /// Yang tertua di depan.
    pub isi: VecDeque<Butir>,
    benih: u32,
}

impl Default for Kolam {
    fn default() -> Self {
        Self { isi: VecDeque::new(), benih: 0x9E37_79B9 }
    }
}

impl Kolam {
    /// xorshift, 0..1.
    fn acak(&mut self) -> f32 {
        self.benih ^= self.benih << 13;
        self.benih ^= self.benih >> 17;
        self.benih ^= self.benih << 5;
        (self.benih >> 8) as f32 / 16_777_216.0
    }

    /// Titik acak di dalam bola satuan.
    fn bulat(&mut self) -> Vec3 {
        let (z, s, r) = (self.acak() * 2.0 - 1.0, self.acak() * std::f32::consts::TAU, self.acak().cbrt());
        let k = (1.0 - z * z).max(0.0).sqrt();
        Vec3::new(k * s.cos(), z, k * s.sin()) * r
    }

    /// Gerakkan yang hidup, lalu lepaskan yang baru. Waktu berhenti berarti tidak ada yang berubah.
    pub fn maju(&mut self, dt: f32, gambar: &[Gambar], mutu: Mutu) {
        if !(dt > 0.0) {
            return;
        }
        let dt = dt.min(0.1);
        let rem = (-HAMBAT * dt).exp();
        self.isi.retain_mut(|b| {
            b.usia += dt;
            b.laju *= rem;
            b.laju.y -= b.jatuh * dt;
            b.pos += b.laju * dt;
            b.usia < b.umur
        });
        let batas = batas(mutu);
        for g in gambar {
            let Gambar::Butir { jenis, pos, laju, sebar, jumlah, umur, besar, jatuh, warna, nyala } = *g else { continue };
            if !waras(&[pos.x, pos.y, pos.z, laju.x, laju.y, laju.z, sebar, umur, besar, jatuh, nyala]) || !waras(&warna) || umur <= 0.0 || besar <= 0.0 {
                continue;
            }
            let sebar = sebar.abs();
            for _ in 0..(jumlah as usize).min(batas) {
                let laju = laju + self.bulat() * sebar;
                let pos = pos + self.bulat() * (sebar * 0.08).min(2.0);
                let umur = umur.min(UMUR_PALING) * (0.65 + 0.35 * self.acak());
                let besar = besar * (0.7 + 0.6 * self.acak());
                let benih = self.acak();
                self.isi.push_back(Butir { jenis, pos, laju, usia: 0.0, umur, besar, jatuh, warna, nyala, benih });
            }
        }
        while self.isi.len() > batas {
            self.isi.pop_front();
        }
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    fn lepas(jumlah: u16, umur: f32) -> Gambar {
        Gambar::Butir { jenis: Papan::Percik, pos: Vec3::ZERO, laju: Vec3::Y, sebar: 4.0, jumlah, umur, besar: 0.3, jatuh: 9.8, warna: [1.0; 4], nyala: 1.0 }
    }

    #[test]
    fn berbatas_berumur_dan_diam_saat_jeda() {
        let mut k = Kolam::default();
        k.maju(0.0, &[lepas(100, 1.0)], Mutu::Tinggi);
        assert!(k.isi.is_empty());
        for _ in 0..10 {
            k.maju(0.01, &[lepas(500, 1.0)], Mutu::Rendah);
        }
        assert_eq!(k.isi.len(), batas(Mutu::Rendah));
        // yang tertua sudah diganti
        assert!(k.isi.back().is_some_and(|b| b.usia == 0.0));
        let lalu: Vec<_> = k.isi.iter().map(|b| b.pos).collect();
        k.maju(0.0, &[], Mutu::Rendah);
        assert!(k.isi.iter().map(|b| b.pos).eq(lalu));
        for _ in 0..30 {
            k.maju(0.05, &[], Mutu::Rendah);
        }
        assert!(k.isi.is_empty());
    }

    #[test]
    fn masukan_aneh_tidak_menghasilkan_nan() {
        let mut k = Kolam::default();
        let aneh = Gambar::Butir { jenis: Papan::Api, pos: Vec3::NAN, laju: Vec3::INFINITY, sebar: f32::NAN, jumlah: 9, umur: f32::INFINITY, besar: -1.0, jatuh: f32::NAN, warna: [f32::NAN; 4], nyala: 0.0 };
        k.maju(f32::NAN, &[aneh, lepas(5, 1.0)], Mutu::Sedang);
        k.maju(f32::INFINITY, &[aneh, lepas(5, 1.0)], Mutu::Sedang);
        assert_eq!(k.isi.len(), 5);
        assert!(k.isi.iter().all(|b| b.pos.is_finite() && b.laju.is_finite()));
    }
}
