//! Percakapan antara tempur, cerita, dan permainan.
use crate::bunyi::PesanBunyi;
use crate::isi::{JenisMusuh, Keahlian, Ucap};
use crate::tampil::{Gambar, NagaTampil};
use crate::ui::HasilUi;
use crate::{Medan, Unsur};
use glam::Vec3;

/// Naga di formasi, angkanya sudah dihitung dari level, tahap, dan pusaka.
#[derive(Clone, Debug, PartialEq)]
pub struct Petarung {
    pub id: u8,
    pub unsur: Unsur,
    pub nyawa_maks: f32,
    /// Kerusakan semburan per detik.
    pub serang: f32,
    pub keahlian: Keahlian,
    pub pusaka: Vec<crate::isi::EfekPusaka>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MasukanTempur {
    pub sembur: bool,
    pub keahlian: bool,
    pub ganti: Option<u8>,
}

pub struct KonteksTempur<'a> {
    pub waktu: f32,
    pub pemain: Vec3,
    pub kecepatan: Vec3,
    pub depan: Vec3,
    /// Arah pandang kamera, untuk bantuan bidik.
    pub bidik: Vec3,
    pub masukan: MasukanTempur,
    pub medan: &'a dyn Medan,
    /// Sedang berguling: peluru lewat begitu saja.
    pub kebal: bool,
    pub di_tanah: bool,
    pub pulau: u8,
    pub kesulitan: u8,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum KejadianTempur {
    MusuhMati { jenis: JenisMusuh, pos: Vec3, xp: u32 },
    Luka { jumlah: f32 },
    /// Semua naga formasi kehabisan nyawa.
    Tumbang,
    GantiNaga(u8),
    Reaksi { nama: &'static str, pos: Vec3 },
    /// Angka melayang; `kuat` -1 lemah, 0 biasa, 1 kuat.
    Angka { pos: Vec3, nilai: f32, kuat: i8 },
    HindarTepat,
    BosBabak { bos: u8, babak: u8 },
    BosKalah(u8),
}

/// Yang dihasilkan satu langkah simulasi. Dikosongkan pemanggil tiap bingkai.
#[derive(Default)]
pub struct Keluaran {
    pub gambar: Vec<Gambar>,
    pub naga: Vec<NagaTampil>,
    pub bunyi: Vec<PesanBunyi>,
    pub kejadian: Vec<KejadianTempur>,
    /// Guncangan kamera 0..1.
    pub guncang: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InfoMusuh {
    pub nomor: u32,
    /// Kosong untuk bos.
    pub jenis: Option<JenisMusuh>,
    pub pos: Vec3,
    pub jari: f32,
    /// 0..1
    pub nyawa: f32,
    pub unsur: Unsur,
    pub zirah: bool,
}

pub struct KonteksCerita<'a> {
    pub waktu: f32,
    pub pos: Vec3,
    pub kecepatan: Vec3,
    pub di_tanah: bool,
    pub medan: &'a dyn Medan,
    pub musuh_hidup: usize,
    pub kejadian: &'a [KejadianTempur],
    /// Detik sejak 1970 dan hari sejak 1970 menurut jam perangkat.
    pub detik_dinding: f64,
    pub hari: u32,
}

/// Permintaan mesin cerita kepada permainan.
#[derive(Clone, Debug, PartialEq)]
pub enum PerintahCerita {
    Munculkan { jenis: JenisMusuh, pos: Vec3, level: u8 },
    MunculkanBos { bos: u8, pos: Vec3, level: u8 },
    BersihkanMusuh,
    Ucap(&'static [Ucap]),
    /// Bangun ulang pulau lalu letakkan pemain di desa.
    PindahPulau(u8),
    /// Letakkan pemain di sini, nyawa penuh.
    Letakkan { pos: Vec3, hadap: f32 },
    /// Tenaga dan nyawa naga formasi berubah (level, pusaka, formasi).
    SegarkanFormasi,
    Warta(String),
    Hasil(HasilUi),
    Bunyi(crate::bunyi::Bunyi),
    AturJam(f32),
    Simpan,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct InfoTujuan {
    pub teks: String,
    pub kemajuan: Option<(u16, u16)>,
    /// Detik tersisa.
    pub sisa: Option<f32>,
    pub pos: Option<Vec3>,
    /// Yang ditunggu tinggal musuhnya: penunjuk mengarah ke yang terdekat.
    pub lawan: bool,
}
