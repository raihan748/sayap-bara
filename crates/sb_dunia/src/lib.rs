//! Pembangkit pulau. Semua dibuat dari benih saat dimuat, tanpa berkas aset.
pub mod arunika;
mod bentuk;
mod desa;
mod panggang;
mod sebar;
mod tempat;

use sb_kontrak::isi::Titik;
use sb_kontrak::{ArusNaik, Batas, Halangan, Lantai, Medan};

pub use arunika::Arunika;
pub use panggang::{Kemajuan, Pembangun};

/// Jumlah sel di tiap sisi peta.
pub const N: usize = 1024;
/// Lebar satu sel dalam meter.
pub const SEL: f32 = 4.0;
/// Setengah lebar peta.
pub const PARUH: f32 = N as f32 * SEL * 0.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum JenisPohon {
    Rindang,
    Jati,
    Kelapa,
    Flamboyan,
    Perdu,
    Batu,
}

impl JenisPohon {
    pub const JUMLAH: usize = 6;
    /// Tinggi dan jari tajuk pada skala 1, untuk bayangan.
    pub fn tajuk(self) -> (f32, f32) {
        match self {
            Self::Rindang => (9.0, 4.6),
            Self::Jati => (13.0, 3.2),
            Self::Kelapa => (10.0, 3.2),
            Self::Flamboyan => (7.5, 5.0),
            Self::Perdu => (2.0, 1.8),
            Self::Batu => (2.2, 2.2),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pohon {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub skala: f32,
    pub putar: f32,
    /// 0..1, memvariasikan warna.
    pub rona: f32,
    pub jenis: JenisPohon,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum JenisRumah {
    Joglo,
    Limasan,
    Lumbung,
    Pendopo,
    Gapura,
}

impl JenisRumah {
    pub const JUMLAH: usize = 5;
    pub const SEMUA: [Self; 5] = [Self::Joglo, Self::Limasan, Self::Lumbung, Self::Pendopo, Self::Gapura];
    /// Setengah lebar, setengah dalam, dan tinggi pada skala 1.
    pub fn ukuran(self) -> [f32; 3] {
        match self {
            Self::Joglo => [6.4, 5.6, 8.4],
            Self::Limasan => [4.6, 3.6, 5.8],
            Self::Lumbung => [2.2, 2.6, 6.4],
            Self::Pendopo => [9.0, 9.0, 11.0],
            Self::Gapura => [5.6, 1.6, 9.0],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rumah {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub skala: f32,
    pub hadap: f32,
    pub rona: f32,
    pub jenis: JenisRumah,
}

pub struct Pulau {
    /// Tinggi di (N+1)×(N+1) titik sudut sel.
    pub tinggi: Vec<f32>,
    /// N×N RGBA8: normal x, normal z, lubang cahaya, kedalaman air.
    pub normal: Vec<u8>,
    /// N×N RGBA8: batu, tanah/pasir, lantai hutan, sawah. Sisanya rumput.
    pub bahan: Vec<u8>,
    /// N×N RG8: saat matahari mulai dan berhenti menyinari titik itu.
    pub surya: Vec<u8>,
    pub pohon: Vec<Pohon>,
    pub rumah: Vec<Rumah>,
    pub halangan: Vec<Halangan>,
    /// 0..7
    pub nomor: u8,
    pub titik: Vec<Titik>,
    /// Gerbang tiap balapan.
    pub gerbang: Vec<Vec<glam::Vec3>>,
    pub arus: Vec<ArusNaik>,
}

/// Tinggi tanah di titik mana pun; di luar peta mengikuti tepinya.
pub(crate) fn baca_tinggi(tinggi: &[f32], x: f32, z: f32) -> f32 {
    let maks = N as f32 - 0.001;
    let bersih = |v: f32| if v.is_finite() { ((v + PARUH) / SEL).clamp(0.0, maks) } else { 0.0 };
    let (u, v) = (bersih(x), bersih(z));
    let (i, j) = (u as usize, v as usize);
    let (fx, fz) = (u - i as f32, v - j as f32);
    let k = j * (N + 1) + i;
    let (a, b, c, d) = (tinggi[k], tinggi[k + 1], tinggi[k + N + 1], tinggi[k + N + 2]);
    if fx + fz < 1.0 { a + (b - a) * fx + (c - a) * fz } else { d + (c - d) * (1.0 - fx) + (b - d) * (1.0 - fz) }
}

impl Medan for Pulau {
    fn tanah(&self, x: f32, z: f32) -> f32 {
        baca_tinggi(&self.tinggi, x, z)
    }

    fn lantai(&self, x: f32, z: f32, _y: f32) -> Lantai {
        let t = self.tanah(x, z);
        // di Kawah Geni saluran keempat bahan menandai lahar
        let petak = |v: f32| ((v + PARUH) / SEL).clamp(0.0, (N - 1) as f32) as usize;
        let lahar = self.nomor == 4 && self.bahan.get((petak(z) * N + petak(x)) * 4 + 3).is_some_and(|&v| v > 127);
        Lantai { tinggi: t.max(0.0), laut: t < 0.0, lahar }
    }

    fn halangan(&self) -> &[Halangan] {
        &self.halangan
    }

    fn arus_naik(&self) -> &[ArusNaik] {
        &self.arus
    }

    fn titik(&self) -> &[Titik] {
        &self.titik
    }

    fn gerbang(&self, nomor: u8) -> &[glam::Vec3] {
        self.gerbang.get(nomor as usize).map_or(&[], Vec::as_slice)
    }

    fn batas(&self) -> Batas {
        Batas { x: 0.0, z: 0.0, jari: 2150.0 }
    }
}
