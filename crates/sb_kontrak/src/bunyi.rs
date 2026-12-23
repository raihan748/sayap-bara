//! Bunyi yang diminta permainan. Pembuatannya di `sb_suara`.
use crate::Unsur;
use glam::Vec3;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Bunyi {
    Kepak,
    Hindar,
    Darat,
    /// Diminta tiap ±0,12 detik selama menyembur.
    Sembur(Unsur),
    Kena(Unsur),
    Reaksi(Unsur),
    Keahlian(Unsur),
    GantiNaga(Unsur),
    UltiMulai(Unsur),
    UltiPuncak(Unsur),
    PeluruMusuh,
    MusuhMati,
    Luka,
    Tumbang,
    Peringatan,
    BosMuncul,
    BosKalah,
    Lentera,
    Gerbang,
    Peti,
    Hadiah,
    LevelNaik,
    Telur,
    MisiMulai,
    MisiSelesai,
    Tombol,
    Batal,
    Gong,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct PesanBunyi {
    pub bunyi: Bunyi,
    /// Kosong berarti di telinga pemain.
    pub pos: Option<Vec3>,
    pub kuat: f32,
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct KeadaanMusik {
    pub pulau: u8,
    pub judul: bool,
    /// 0 tenang, 1 tempur penuh.
    pub tegang: f32,
    pub bos: bool,
    pub ulti: bool,
    pub malam: f32,
    /// Laju naga m/detik, untuk deru angin.
    pub laju: f32,
    pub jeda: bool,
}
