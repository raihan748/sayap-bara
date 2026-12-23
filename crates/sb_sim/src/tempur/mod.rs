//! Tempur: semburan, keahlian, musuh, bos, dan reaksi unsur.
use glam::Vec3;
use sb_kontrak::isi::JenisMusuh;
use sb_kontrak::tempur::*;
use sb_kontrak::Unsur;

#[derive(Default)]
pub struct Tempur {
    regu: [Option<Petarung>; 3],
    aktif: u8,
}

impl Tempur {
    /// Ganti isi formasi; nyawa relatif dan meter yang sudah ada dipertahankan untuk naga yang sama.
    pub fn atur_regu(&mut self, regu: [Option<Petarung>; 3]) {
        self.regu = regu;
    }
    pub fn langkah(&mut self, _dt: f32, _k: &KonteksTempur, _keluar: &mut Keluaran) {}
    pub fn munculkan(&mut self, _jenis: JenisMusuh, _pos: Vec3, _level: u8, _unsur: Unsur) {}
    pub fn munculkan_bos(&mut self, _bos: u8, _pos: Vec3, _level: u8) {}
    pub fn bersihkan(&mut self) {}
    /// Musuh dan bos yang masih hidup.
    pub fn musuh(&self) -> Vec<InfoMusuh> {
        vec![]
    }
    /// Kerusakan dari jurus, sudah termasuk pengali unsur di dalam.
    pub fn hantam(&mut self, _nomor: u32, _jumlah: f32, _unsur: Unsur, _keluar: &mut Keluaran) {}
    pub fn sembuhkan(&mut self, _porsi: f32) {}
    pub fn hidupkan_lagi(&mut self) {}
    pub fn aktif(&self) -> u8 {
        self.aktif
    }
    /// 0..1 untuk slot formasi.
    pub fn nyawa(&self, _slot: u8) -> f32 {
        1.0
    }
    pub fn meter(&self, _slot: u8) -> f32 {
        0.0
    }
    pub fn isi_meter(&mut self, _slot: u8, _isi: f32) {}
    /// 0 siap, 1 baru dipakai.
    pub fn jeda_keahlian(&self) -> f32 {
        0.0
    }
    pub fn sasaran(&self) -> Option<InfoMusuh> {
        None
    }
    /// nomor bos, nyawa 0..1, babak
    pub fn bos(&self) -> Option<(u8, f32, u8)> {
        None
    }
    pub fn beruntun(&self) -> u32 {
        0
    }
    /// 0 tenang, 1 tempur penuh; untuk musik.
    pub fn tegang(&self) -> f32 {
        0.0
    }
}
