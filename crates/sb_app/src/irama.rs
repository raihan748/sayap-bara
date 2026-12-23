//! Menjaga kelancaran: resolusi turun saat bingkai terlambat dan naik lagi saat longgar.

pub const TERENDAH: f32 = 0.6;
const LANGKAH: f32 = 0.1;
/// Lama satu pengamatan, dalam detik.
const AMATI: f32 = 0.75;
/// Rata-rata di atas ini berarti 60 bingkai per detik tidak tercapai.
const LAMBAT: f32 = 19.5;
const LANCAR: f32 = 17.6;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Saran {
    Skala(f32),
    /// Resolusi terendah pun masih terlalu berat.
    TurunkanMutu,
}

pub struct Irama {
    pub skala: f32,
    jumlah: f32,
    banyak: u32,
    abaikan: f32,
    longgar: f32,
    sabar: f32,
    /// Sejak kenaikan terakhir.
    sejak_naik: f32,
    /// Rata-rata dan skala sebelum rentetan penurunan, serta banyaknya penurunan.
    turun: Option<(f32, f32, u32)>,
    berat: u32,
}

impl Default for Irama {
    fn default() -> Self {
        Self { skala: 1.0, jumlah: 0.0, banyak: 0, abaikan: 1.5, longgar: 0.0, sabar: 8.0, sejak_naik: 999.0, turun: None, berat: 0 }
    }
}

impl Irama {
    pub fn mulai(skala: f32) -> Self {
        Self { skala, ..Default::default() }
    }

    /// Catat selang antarbingkai dalam milidetik.
    pub fn catat(&mut self, ms: f32) -> Option<Saran> {
        // jeda panjang berarti tab disembunyikan, bukan GPU yang lambat
        if !ms.is_finite() || !(0.0..250.0).contains(&ms) {
            (self.jumlah, self.banyak) = (0.0, 0);
            self.abaikan = self.abaikan.max(0.5);
            return None;
        }
        let dt = ms / 1000.0;
        self.sejak_naik += dt;
        if self.abaikan > 0.0 {
            self.abaikan -= dt;
            return None;
        }
        self.jumlah += ms;
        self.banyak += 1;
        if self.jumlah < AMATI * 1000.0 {
            return None;
        }
        let rata = self.jumlah / self.banyak as f32;
        (self.jumlah, self.banyak) = (0.0, 0);
        if rata > LAMBAT { self.lambat(rata) } else { self.lancar(rata) }
    }

    fn ubah(&mut self, skala: f32) -> Option<Saran> {
        self.skala = (skala.clamp(TERENDAH, 1.0) * 10.0).round() / 10.0;
        self.abaikan = 0.25;
        self.longgar = 0.0;
        Some(Saran::Skala(self.skala))
    }

    fn lambat(&mut self, rata: f32) -> Option<Saran> {
        self.longgar = 0.0;
        if let Some((awal, skala, kali)) = self.turun
            && kali >= 2
            && rata > awal * 0.94
        {
            // tidak menolong: pembatasnya bukan GPU, misalnya mode hemat daya 30 bingkai per detik
            self.turun = None;
            let s = self.ubah(skala);
            self.abaikan = 60.0;
            return s;
        }
        if self.sejak_naik < 4.0 {
            self.sabar = (self.sabar * 2.0).min(120.0);
        }
        if self.skala <= TERENDAH + 0.01 {
            self.berat += 1;
            if self.berat >= 4 && rata > 22.0 {
                self.berat = 0;
                self.turun = None;
                self.abaikan = 1.0;
                return Some(Saran::TurunkanMutu);
            }
            return None;
        }
        let (awal, skala, kali) = self.turun.unwrap_or((rata, self.skala, 0));
        self.turun = Some((awal, skala, kali + 1));
        self.ubah(self.skala - LANGKAH * if rata > 28.0 { 2.0 } else { 1.0 })
    }

    fn lancar(&mut self, rata: f32) -> Option<Saran> {
        self.turun = None;
        self.berat = 0;
        if rata > LANCAR || self.skala >= 0.99 {
            return None;
        }
        self.longgar += AMATI;
        if self.longgar < self.sabar {
            return None;
        }
        self.sejak_naik = 0.0;
        self.ubah(self.skala + LANGKAH)
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    /// Jalankan `detik` dengan biaya yang bergantung pada luas gambar.
    fn jalankan(i: &mut Irama, detik: f32, biaya: impl Fn(f32) -> f32) -> Vec<Saran> {
        let (mut t, mut s) = (0.0, vec![]);
        while t < detik {
            let ms = biaya(i.skala);
            t += ms / 1000.0;
            s.extend(i.catat(ms));
        }
        s
    }

    #[test]
    fn perangkat_kencang_tidak_diganggu() {
        let mut i = Irama::default();
        assert!(jalankan(&mut i, 120.0, |_| 16.7).is_empty() && i.skala == 1.0);
        assert!(jalankan(&mut i, 60.0, |_| 8.3).is_empty());
    }

    #[test]
    fn gpu_lambat_mendapat_resolusi_yang_cukup_lalu_tenang() {
        let mut i = Irama::default();
        let biaya = |s: f32| (4.0 + 22.0 * s * s).max(16.7);
        jalankan(&mut i, 15.0, biaya);
        assert!(biaya(i.skala) <= LAMBAT, "skala {}", i.skala);
        let s = jalankan(&mut i, 300.0, biaya);
        assert!(s.len() < 14, "resolusi bolak-balik {} kali dalam lima menit", s.len());
        assert!(i.skala >= 0.7);
    }

    #[test]
    fn pembatas_tiga_puluh_bingkai_tidak_merusak_gambar() {
        let mut i = Irama::default();
        jalankan(&mut i, 40.0, |_| 33.3);
        assert_eq!(i.skala, 1.0);
    }

    #[test]
    fn terlalu_berat_meminta_mutu_lebih_rendah() {
        let mut i = Irama::default();
        let s = jalankan(&mut i, 30.0, |s| 10.0 + 60.0 * s * s);
        assert!(s.contains(&Saran::TurunkanMutu));
    }

    #[test]
    fn tab_tersembunyi_dan_nilai_rusak_diabaikan() {
        let mut i = Irama::default();
        for _ in 0..400 {
            assert_eq!(i.catat(900.0), None);
            assert_eq!(i.catat(f32::NAN), None);
        }
        assert_eq!(i.skala, 1.0);
    }
}
