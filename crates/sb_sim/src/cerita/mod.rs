//! Misi, kemajuan, ekonomi, dan alasan untuk kembali.
use sb_kontrak::tempur::*;
use sb_kontrak::ui::AksiUi;
use sb_kontrak::{Gambar, Simpanan};

pub struct Cerita {
    pub simpan: Simpanan,
}

impl Cerita {
    pub fn baru(simpan: Simpanan) -> Self {
        Self { simpan }
    }
    /// JSON rusak atau versi asing menghasilkan `Err`, tidak pernah panik.
    pub fn muat(json: &str) -> Result<Simpanan, String> {
        serde_json::from_str(json).map_err(|e| e.to_string())
    }
    pub fn tulis(&self) -> String {
        serde_json::to_string(&self.simpan).unwrap_or_default()
    }
    /// Dipanggil sekali saat permainan dibuka dan tiap pulau selesai dibangun.
    pub fn masuk(&mut self, _k: &KonteksCerita, _keluar: &mut Vec<PerintahCerita>) {}
    pub fn langkah(&mut self, _dt: f32, _k: &KonteksCerita, _keluar: &mut Vec<PerintahCerita>, _gambar: &mut Vec<Gambar>) {}
    pub fn aksi(&mut self, _a: &AksiUi, _k: &KonteksCerita, _keluar: &mut Vec<PerintahCerita>) {}
    pub fn regu(&self) -> [Option<Petarung>; 3] {
        [None, None, None]
    }
    pub fn tujuan(&self) -> InfoTujuan {
        InfoTujuan::default()
    }
    pub fn misi_jalan(&self) -> Option<u8> {
        None
    }
    /// Jurus dipakai: catat di album dan ikatan. Mengembalikan benar bila ini pertama kalinya.
    pub fn catat_ulti(&mut self, _id: u8) -> bool {
        false
    }
    /// Tiga hal yang hampir tercapai, untuk api unggun.
    pub fn hampir(&self) -> Vec<String> {
        vec![]
    }
}
