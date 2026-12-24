//! Menjaga kelancaran: resolusi turun saat bingkai terlambat dan naik lagi saat longgar.

use sb_gambar::Mutu;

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
    /// Resolusi saja tidak cukup.
    TurunkanMutu,
    /// Tidak ada yang menolong, jadi pembatasnya bukan GPU: kembalikan gambar seperti semula.
    Pulihkan(f32),
}

/// Mutu gambar sesudah sebuah saran. Mutu yang dipilih pemain sendiri (bukan 0) tidak pernah diubah.
pub fn mutu_sesudah(kini: Mutu, pilihan: u8, saran: Option<Saran>) -> Mutu {
    match saran {
        _ if pilihan > 0 => Mutu::dari(pilihan as u32),
        Some(Saran::TurunkanMutu) => Mutu::Rendah,
        Some(Saran::Pulihkan(_)) => Mutu::Sedang,
        _ => kini,
    }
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
    /// Rata-rata dan skala sebelum rentetan penurunan, serta banyaknya pengamatan lambat sejak itu.
    turun: Option<(f32, f32, u32)>,
    mutu_dicoba: bool,
    /// Lama berhenti menyesuaikan sesudah terbukti percuma.
    kunci: f32,
}

impl Default for Irama {
    fn default() -> Self {
        Self { skala: 1.0, jumlah: 0.0, banyak: 0, abaikan: 1.5, longgar: 0.0, sabar: 8.0, sejak_naik: 999.0, turun: None, mutu_dicoba: false, kunci: 60.0 }
    }
}

impl Irama {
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
        // sesudah mencoba menaikkan, cepat ketahuan kalau ternyata terlalu berat
        let amati = if self.sejak_naik < 1.0 { AMATI * 0.4 } else { AMATI };
        if self.jumlah < amati * 1000.0 {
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
        if self.sejak_naik < 4.0 {
            self.sabar = (self.sabar * 4.0).min(180.0);
        }
        let (awal, skala, kali) = self.turun.unwrap_or((rata, self.skala, 0));
        self.turun = Some((awal, skala, kali + 1));
        // layar 60 Hz membulatkan 21 ms menjadi 33 ms, jadi satu penurunan tanpa hasil belum berarti percuma
        let percuma = kali >= 2 && rata > awal * 0.94;
        if self.skala > TERENDAH + 0.01 && !percuma {
            return self.ubah(self.skala - LANGKAH * if rata > 28.0 { 2.0 } else { 1.0 });
        }
        if rata <= 22.0 {
            return None;
        }
        if !self.mutu_dicoba {
            self.mutu_dicoba = true;
            self.turun = Some((awal, skala, 0));
            self.abaikan = 1.0;
            return Some(Saran::TurunkanMutu);
        }
        if percuma {
            // misalnya mode hemat daya yang membatasi 30 bingkai per detik
            self.turun = None;
            self.mutu_dicoba = false;
            self.ubah(skala);
            self.abaikan = self.kunci;
            self.kunci = (self.kunci * 10.0).min(36_000.0);
            return Some(Saran::Pulihkan(self.skala));
        }
        None
    }

    fn lancar(&mut self, rata: f32) -> Option<Saran> {
        self.turun = None;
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
        let s = jalankan(&mut i, 600.0, |_| 33.3);
        assert_eq!(i.skala, 1.0);
        assert!(matches!(s.last(), Some(Saran::Pulihkan(_))));
        assert!(s.len() < 14, "gambar diubah {} kali padahal percuma", s.len());
    }

    /// Bagian waktu yang tersendat sesudah 15 detik penyesuaian. GPU-nya dibulatkan layar ke kelipatan 16,7 ms,
    /// dan mutu rendah separuh lebih murah.
    fn tersendat(penuh: f32) -> f32 {
        let (mut i, mut mutu, mut t, mut lambat) = (Irama::default(), 1.0, 0.0, 0.0);
        while t < 75.0 {
            let ms = ((penuh * mutu * (0.2 + 0.8 * i.skala * i.skala) / 16.67).ceil() * 16.67).max(16.67);
            t += ms / 1000.0;
            match i.catat(ms) {
                Some(Saran::TurunkanMutu) => mutu = 0.5,
                Some(Saran::Pulihkan(_)) => mutu = 1.0,
                _ => {}
            }
            if t > 15.0 && ms > 17.0 {
                lambat += ms / 1000.0;
            }
        }
        lambat / 60.0
    }

    #[test]
    fn laptop_di_baterai_tetap_enam_puluh_bingkai() {
        for penuh in [18.0, 21.0, 25.0, 30.0, 38.0, 45.0, 52.0] {
            let s = tersendat(penuh);
            assert!(s < 0.04, "biaya {penuh} ms tersendat {:.0}% waktu", s * 100.0);
        }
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

    #[test]
    fn pilihan_pemain_menang_atas_saran() {
        for saran in [None, Some(Saran::TurunkanMutu), Some(Saran::Pulihkan(1.0)), Some(Saran::Skala(0.7))] {
            assert_eq!(mutu_sesudah(Mutu::Rendah, 1, saran), Mutu::Rendah);
            assert_eq!(mutu_sesudah(Mutu::Tinggi, 3, saran), Mutu::Tinggi);
        }
        assert_eq!(mutu_sesudah(Mutu::Sedang, 0, Some(Saran::TurunkanMutu)), Mutu::Rendah);
        assert_eq!(mutu_sesudah(Mutu::Rendah, 0, Some(Saran::Pulihkan(1.0))), Mutu::Sedang);
        assert_eq!(mutu_sesudah(Mutu::Rendah, 0, None), Mutu::Rendah);
    }
}
