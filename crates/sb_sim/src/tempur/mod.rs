//! Tempur: semburan, keahlian, musuh, bos, dan reaksi unsur.
//!
//! Angka diseimbangkan untuk `Petarung::serang` ±20 dan `nyawa_maks` ±100 pada level 1.
mod bos;
mod musuh;
mod peluru;
mod reaksi;

use bos::Bos;
use glam::Vec3;
use musuh::Musuh;
use peluru::{Peluru, Tembak};
use reaksi::Efek;
use sb_kontrak::bunyi::{Bunyi, PesanBunyi};
use sb_kontrak::isi::{EfekPusaka, JenisMusuh};
use sb_kontrak::tampil::{Gambar, Papan};
use sb_kontrak::tempur::*;
use sb_kontrak::{Acak, Unsur};

const MAKS_MUSUH: usize = 24;
const MAKS_PELURU: usize = 80;
const MAKS_GAMBAR: usize = 700;

/// Warna pokok tiap unsur.
pub(crate) fn warna(u: Unsur, a: f32) -> [f32; 4] {
    let [r, g, b] = match u {
        Unsur::Api => [1.0, 0.45, 0.12],
        Unsur::Es => [0.62, 0.88, 1.0],
        Unsur::Angin => [0.6, 1.0, 0.78],
        Unsur::Tanah => [0.86, 0.62, 0.3],
        Unsur::Petir => [0.95, 0.88, 0.35],
        Unsur::Air => [0.22, 0.56, 1.0],
        Unsur::Cahaya => [1.0, 0.9, 0.62],
        Unsur::Bayangan => [0.62, 0.3, 0.95],
    };
    [r, g, b, a]
}

/// Arah acak satuan.
pub(crate) fn arah_acak(a: &mut Acak) -> Vec3 {
    Vec3::new(a.antara(-1.0, 1.0), a.antara(-1.0, 1.0), a.antara(-1.0, 1.0)).normalize_or(Vec3::Y)
}

pub(crate) fn bunyi(keluar: &mut Keluaran, bunyi: Bunyi, pos: Option<Vec3>, kuat: f32) {
    keluar.bunyi.push(PesanBunyi { bunyi, pos, kuat });
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn butir(keluar: &mut Keluaran, jenis: Papan, pos: Vec3, laju: Vec3, sebar: f32, jumlah: u16, umur: f32, besar: f32, jatuh: f32, warna: [f32; 4]) {
    keluar.gambar.push(Gambar::Butir { jenis, pos, laju, sebar, jumlah, umur, besar, jatuh, warna, nyala: 0.85 });
}

/// Catatan satu langkah yang dibaca regu sesudah dunia bergerak.
#[derive(Default)]
pub(crate) struct Catatan {
    pub kerusakan: f32,
    pub luka: f32,
    pub hindar: bool,
    pub mati: u32,
    pub reaksi: u32,
    pub meter: f32,
}

/// Semua yang ada di luar regu pemain.
pub(crate) struct Dunia {
    pub musuh: Vec<Musuh>,
    pub peluru: Vec<Peluru>,
    pub tembak: Vec<Tembak>,
    pub efek: Vec<Efek>,
    pub bos: Option<Bos>,
    pub acak: Acak,
    pub nomor: u32,
    /// Serang naga aktif, dasar kerusakan reaksi.
    pub kuat: f32,
    pub lebar_reaksi: f32,
    pub catat: Catatan,
}

impl Default for Dunia {
    fn default() -> Self {
        Self {
            musuh: vec![],
            peluru: vec![],
            tembak: vec![],
            efek: vec![],
            bos: None,
            acak: Acak::baru(0x5AFA_BA2A),
            nomor: 0,
            kuat: 20.0,
            lebar_reaksi: 1.0,
            catat: Catatan::default(),
        }
    }
}

impl Dunia {
    pub fn cari(&self, nomor: u32) -> Option<&Musuh> {
        self.musuh.iter().find(|m| m.nomor == nomor && m.hidup)
    }

    /// Serangan yang sampai ke pemain; berguling membuatnya lewat dan berhadiah.
    pub fn sakiti(&mut self, serang: f32, kebal: bool) {
        if kebal {
            self.catat.hindar = true;
        } else {
            self.catat.luka = self.catat.luka.max(serang);
        }
    }
}

struct Anggota {
    p: Petarung,
    /// 0..1
    nyawa: f32,
    /// 0..100
    meter: f32,
    jeda: f32,
}

#[derive(Default)]
pub struct Tempur {
    regu: [Option<Anggota>; 3],
    aktif: u8,
    dunia: Dunia,
    sasaran: Option<u32>,
    jeda_ganti: f32,
    perisai: f32,
    jeda_genting: f32,
    kebal_luka: f32,
    jeda_hindar: f32,
    beruntun: u32,
    waktu_beruntun: f32,
    tegang: f32,
    detak_sembur: f32,
    detak_pencari: f32,
    tahan_keahlian: bool,
    tumbang: bool,
    waktu: f32,
    /// Tambahan laju isi meter, dan meter terendah saat tempur dimulai.
    bonus_meter: f32,
    meter_awal: f32,
}

impl Tempur {
    /// Balai Gamelan: meter terisi `laju` kali lebih cepat dan tidak pernah di bawah `awal` saat tempur dimulai.
    pub fn atur_gamelan(&mut self, laju: f32, awal: f32) {
        (self.bonus_meter, self.meter_awal) = ((laju - 1.0).max(0.0), awal.clamp(0.0, 100.0));
    }

    /// Kebal luka sebentar tanpa dianggap menghindar, misalnya selama jurus sinema.
    pub fn lindungi(&mut self, detik: f32) {
        self.kebal_luka = self.kebal_luka.max(detik);
    }

    /// Ganti isi formasi; nyawa relatif dan meter yang sudah ada dipertahankan untuk naga yang sama.
    pub fn atur_regu(&mut self, regu: [Option<Petarung>; 3]) {
        let lama = std::mem::take(&mut self.regu);
        self.regu = regu.map(|p| {
            p.map(|p| {
                let l = lama.iter().flatten().find(|a| a.p.id == p.id);
                let (nyawa, meter, jeda) = l.map_or((1.0, 0.0, 0.0), |a| (a.nyawa, a.meter, a.jeda));
                Anggota { p, nyawa, meter, jeda }
            })
        });
        if self.anggota().is_none_or(|a| a.nyawa <= 0.0) {
            if let Some(i) = self.slot_hidup() {
                self.aktif = i;
            }
        }
        self.tumbang &= self.slot_hidup().is_none();
    }

    fn anggota(&self) -> Option<&Anggota> {
        self.regu.get(self.aktif as usize)?.as_ref()
    }

    fn anggota_mut(&mut self) -> Option<&mut Anggota> {
        self.regu.get_mut(self.aktif as usize)?.as_mut()
    }

    fn slot_hidup(&self) -> Option<u8> {
        self.regu.iter().position(|a| a.as_ref().is_some_and(|a| a.nyawa > 0.0)).map(|i| i as u8)
    }

    fn punya(&self, e: EfekPusaka) -> bool {
        self.anggota().is_some_and(|a| a.p.pusaka.contains(&e))
    }

    pub fn langkah(&mut self, dt: f32, k: &KonteksTempur, keluar: &mut Keluaran) {
        let rusak = [k.pemain, k.kecepatan, k.depan, k.bidik].iter().any(|v| !v.is_finite());
        if !dt.is_finite() || dt <= 0.0 || rusak {
            return;
        }
        let dt = dt.min(0.1);
        let awal = keluar.gambar.len();
        self.waktu += dt;
        for t in [&mut self.jeda_ganti, &mut self.perisai, &mut self.jeda_genting, &mut self.kebal_luka, &mut self.jeda_hindar, &mut self.waktu_beruntun] {
            *t = (*t - dt).max(0.0);
        }
        if self.waktu_beruntun == 0.0 {
            self.beruntun = 0;
        }
        for a in self.regu.iter_mut().flatten() {
            a.jeda = (a.jeda - dt).max(0.0);
        }
        self.dunia.kuat = self.anggota().map_or(20.0, |a| a.p.serang.max(1.0));
        self.dunia.lebar_reaksi = if self.punya(EfekPusaka::ReaksiLebar) { 1.6 } else { 1.0 };

        self.pilih_sasaran(k);
        if !self.tumbang {
            if let Some(slot) = k.masukan.ganti {
                self.ganti(slot, k, keluar);
            }
            self.senjata(dt, k, keluar);
        }
        self.tahan_keahlian = k.masukan.keahlian;

        self.dunia.gerak_musuh(dt, k, keluar);
        self.dunia.gerak_bos(dt, k, keluar);
        self.dunia.gerak_peluru(dt, k, keluar);
        self.dunia.gerak_efek(dt, keluar);
        self.akibat(dt, k, keluar);
        self.dunia.musuh.retain(|m| m.hidup);
        self.dunia.gambar_musuh(k, keluar);
        if self.perisai > 0.0 {
            let warna = [1.0, 0.82, 0.4, 0.35];
            keluar.gambar.push(Gambar::Bola { jenis: sb_kontrak::tampil::Bola::Perisai, pos: k.pemain, jari: 11.0, warna, nyala: 0.5 });
        }
        keluar.gambar.truncate(awal + MAKS_GAMBAR);
    }

    /// Terdekat dari sumbu bidik; hanya pindah bila calon baru jauh lebih baik.
    fn pilih_sasaran(&mut self, k: &KonteksTempur) {
        let bidik = k.bidik.normalize_or(k.depan);
        let nilai = |m: &Musuh| {
            let d = m.pos - k.pemain;
            let (jarak, sudut) = (d.length() - m.jari, bidik.angle_between(d.normalize_or(bidik)));
            let jangkau = if m.jenis.is_none() { 250.0 } else { 130.0 };
            (m.hidup && m.pingsan <= 0.0 && jarak < jangkau && sudut < 1.6).then_some(sudut + jarak.max(0.0) / 300.0)
        };
        let lama = self.sasaran.and_then(|n| self.dunia.cari(n)).and_then(&nilai);
        let baru = self.dunia.musuh.iter().filter_map(|m| nilai(m).map(|v| (v, m.nomor))).min_by(|a, b| a.0.total_cmp(&b.0));
        self.sasaran = match (lama, baru) {
            (Some(l), Some((v, n))) if v < l * 0.6 - 0.05 => Some(n),
            (Some(_), _) => self.sasaran,
            (None, b) => b.map(|b| b.1),
        };
    }

    fn ganti(&mut self, slot: u8, k: &KonteksTempur, keluar: &mut Keluaran) {
        let hidup = self.regu.get(slot as usize).and_then(Option::as_ref).is_some_and(|a| a.nyawa > 0.0);
        if slot == self.aktif || !hidup || self.jeda_ganti > 0.0 {
            return;
        }
        self.masuk(slot, k, keluar);
    }

    /// Naga baru datang menyambar.
    fn masuk(&mut self, slot: u8, k: &KonteksTempur, keluar: &mut Keluaran) {
        self.aktif = slot;
        self.jeda_ganti = 1.0;
        let Some((unsur, serang)) = self.anggota().map(|a| (a.p.unsur, a.p.serang)) else { return };
        self.dunia.kuat = serang.max(1.0);
        keluar.kejadian.push(KejadianTempur::GantiNaga(slot));
        bunyi(keluar, Bunyi::GantiNaga(unsur), None, 1.0);
        self.dunia.efek.push(Efek::mandala(unsur, k.pemain, 26.0, 0.8));
        butir(keluar, Papan::Bintang, k.pemain, k.kecepatan, 30.0, 24, 0.7, 1.4, 0.0, warna(unsur, 1.0));
        let sambar = self.punya(EfekPusaka::GantiMenyambar);
        let mut kena: Vec<u32> = self.dunia.musuh.iter().filter(|m| m.hidup && m.pos.distance(k.pemain) - m.jari < 40.0).map(|m| m.nomor).collect();
        if let Some(n) = self.sasaran.filter(|n| !kena.contains(n)) {
            if self.dunia.cari(n).is_some_and(|m| m.pos.distance(k.pemain) < 100.0) {
                kena.push(n);
            }
        }
        for n in kena {
            if let Some(p) = self.dunia.cari(n).map(|m| m.pos) {
                self.dunia.efek.push(Efek::sinar(unsur, k.pemain, p, 1.2, 0.35));
                self.dunia.lukai(n, serang * if sambar { 2.6 } else { 1.5 }, unsur, true, keluar);
            }
        }
        keluar.guncang = keluar.guncang.max(0.3);
    }

    fn akibat(&mut self, dt: f32, k: &KonteksTempur, keluar: &mut Keluaran) {
        let c = std::mem::take(&mut self.dunia.catat);
        let unsur = self.anggota().map_or(Unsur::Api, |a| a.p.unsur);
        let serang = self.dunia.kuat;
        if c.hindar && self.jeda_hindar <= 0.0 {
            self.jeda_hindar = 0.6;
            keluar.kejadian.push(KejadianTempur::HindarTepat);
            bunyi(keluar, Bunyi::Hindar, None, 1.0);
            butir(keluar, Papan::Bintang, k.pemain, k.kecepatan, 14.0, 14, 0.6, 1.0, 0.0, [1.0, 0.86, 0.45, 1.0]);
            let lebih = if self.punya(EfekPusaka::MeterDariHindar) { 12.0 } else { 0.0 };
            if let Some(a) = self.anggota_mut() {
                a.meter = (a.meter + 4.0 + lebih).min(100.0);
            }
            if self.punya(EfekPusaka::HindarMeledak) {
                self.dunia.ledakan(k.pemain, 24.0, serang * 1.5, unsur, keluar);
            }
        }
        if c.mati > 0 {
            self.beruntun += c.mati;
            self.waktu_beruntun = 5.0;
            if self.punya(EfekPusaka::TenagaSaatMenang) {
                if let Some(a) = self.anggota_mut() {
                    a.nyawa = (a.nyawa + 0.03 * c.mati as f32).min(1.0);
                    a.meter = (a.meter + 3.0 * c.mati as f32).min(100.0);
                }
            }
        }
        if c.reaksi > 0 && self.punya(EfekPusaka::PulihDariReaksi) {
            if let Some(a) = self.anggota_mut() {
                a.nyawa = (a.nyawa + 0.04).min(1.0);
            }
        }

        let tempur = self.dunia.musuh.iter().any(|m| m.hidup && m.pos.distance_squared(k.pemain) < 220.0 * 220.0);
        if tempur && self.tegang < 0.05 {
            for a in self.regu.iter_mut().flatten() {
                a.meter = a.meter.max(self.meter_awal);
            }
        }
        let tegang = if self.dunia.bos.is_some() { 1.0 } else if tempur { 0.45 + 0.1 * self.dunia.musuh.len().min(5) as f32 } else { 0.0 };
        self.tegang = sb_kontrak::hitung::redam(self.tegang, tegang, if tegang > self.tegang { 2.0 } else { 0.5 }, dt);

        let aktif = self.aktif as usize;
        let pulih = if tempur { 0.0 } else if k.di_tanah { 0.04 } else { 0.01 };
        for (i, a) in self.regu.iter_mut().enumerate() {
            let Some(a) = a else { continue };
            if a.nyawa > 0.0 {
                a.nyawa = (a.nyawa + pulih * dt).min(1.0);
            }
            if tempur {
                let dari_luka = if i == aktif { c.kerusakan / serang * 0.4 + c.meter } else { 0.0 };
                let isi = 1.4 * if i == aktif { 1.0 } else { 0.7 } * dt + dari_luka;
                a.meter = (a.meter + isi * (1.0 + self.bonus_meter)).min(100.0);
            }
        }

        if c.luka > 0.0 && self.perisai <= 0.0 && self.kebal_luka <= 0.0 && !self.tumbang {
            let sulit = match k.kesulitan { 0 => 0.6, 1 => 1.0, _ => 1.4 };
            let jumlah = c.luka * sulit;
            let mut porsi = 0.0;
            if let Some(a) = self.anggota_mut() {
                porsi = jumlah / a.p.nyawa_maks.max(1.0);
                a.nyawa = (a.nyawa - porsi).max(0.0);
                a.meter = (a.meter + porsi * 25.0).min(100.0);
            }
            if porsi > 0.0 {
                self.kebal_luka = 0.45;
                self.beruntun = 0;
                keluar.kejadian.push(KejadianTempur::Luka { jumlah });
                bunyi(keluar, Bunyi::Luka, None, 1.0);
                keluar.guncang = keluar.guncang.max((0.2 + porsi * 2.0).min(0.7));
                butir(keluar, Papan::Percik, k.pemain, k.kecepatan, 12.0, 10, 0.5, 0.8, 6.0, [1.0, 0.5, 0.25, 1.0]);
            }
        }

        let genting = self.anggota().is_some_and(|a| a.nyawa > 0.0 && a.nyawa < 0.25);
        if genting && self.jeda_genting <= 0.0 && self.punya(EfekPusaka::PerisaiSaatGenting) {
            self.jeda_genting = 30.0;
            self.perisai = 3.0;
        }
        if !self.tumbang && self.anggota().is_some_and(|a| a.nyawa <= 0.0) {
            if let Some(i) = self.slot_hidup() {
                self.masuk(i, k, keluar);
                self.perisai = self.perisai.max(1.5);
            } else {
                self.tumbang = true;
                keluar.kejadian.push(KejadianTempur::Tumbang);
                bunyi(keluar, Bunyi::Tumbang, None, 1.0);
            }
        }
    }

    pub fn munculkan(&mut self, jenis: JenisMusuh, pos: Vec3, level: u8, unsur: Unsur) {
        self.dunia.tambah(jenis, pos, level, unsur);
    }

    pub fn munculkan_bos(&mut self, bos: u8, pos: Vec3, level: u8) {
        self.dunia.tambah_bos(bos, pos, level);
    }

    /// Bos melanjutkan dengan sisa nyawa 0..1, misalnya saat pemain mencoba lagi.
    pub fn atur_nyawa_bos(&mut self, porsi: f32) {
        let Some(n) = self.dunia.bos.as_ref().map(|b| b.nomor) else { return };
        if let Some(m) = self.dunia.musuh.iter_mut().find(|m| m.nomor == n) {
            m.nyawa = m.maks * porsi.clamp(0.05, 1.0);
        }
    }

    pub fn bersihkan(&mut self) {
        self.dunia.musuh.clear();
        self.dunia.peluru.clear();
        self.dunia.tembak.clear();
        self.dunia.efek.clear();
        self.dunia.bos = None;
        self.sasaran = None;
    }

    /// Musuh dan bos yang masih hidup.
    pub fn musuh(&self) -> Vec<InfoMusuh> {
        self.dunia.musuh.iter().filter(|m| m.hidup).map(Musuh::info).collect()
    }

    /// Kerusakan dari jurus, sudah termasuk pengali unsur di dalam.
    pub fn hantam(&mut self, nomor: u32, jumlah: f32, unsur: Unsur, keluar: &mut Keluaran) {
        if jumlah.is_finite() && jumlah > 0.0 {
            self.dunia.lukai(nomor, jumlah, unsur, true, keluar);
        }
    }

    pub fn sembuhkan(&mut self, porsi: f32) {
        for a in self.regu.iter_mut().flatten().filter(|a| a.nyawa > 0.0) {
            a.nyawa = (a.nyawa + porsi.max(0.0)).min(1.0);
        }
    }

    pub fn hidupkan_lagi(&mut self) {
        for a in self.regu.iter_mut().flatten() {
            a.nyawa = 1.0;
        }
        self.tumbang = false;
    }

    pub fn aktif(&self) -> u8 {
        self.aktif
    }

    /// 0..1 untuk slot formasi.
    pub fn nyawa(&self, slot: u8) -> f32 {
        self.regu.get(slot as usize).and_then(Option::as_ref).map_or(1.0, |a| a.nyawa)
    }

    /// 0..100.
    pub fn meter(&self, slot: u8) -> f32 {
        self.regu.get(slot as usize).and_then(Option::as_ref).map_or(0.0, |a| a.meter)
    }

    /// Menambah meter; nilai negatif memakainya.
    pub fn isi_meter(&mut self, slot: u8, isi: f32) {
        if let Some(a) = self.regu.get_mut(slot as usize).and_then(Option::as_mut) {
            if isi.is_finite() {
                a.meter = (a.meter + isi).clamp(0.0, 100.0);
            }
        }
    }

    /// 0 siap, 1 baru dipakai.
    pub fn jeda_keahlian(&self) -> f32 {
        self.anggota().map_or(0.0, |a| (a.jeda / a.p.keahlian.jeda.max(0.1)).clamp(0.0, 1.0))
    }

    pub fn sasaran(&self) -> Option<InfoMusuh> {
        self.sasaran.and_then(|n| self.dunia.cari(n)).map(Musuh::info)
    }

    /// nomor bos, nyawa 0..1, babak
    pub fn bos(&self) -> Option<(u8, f32, u8)> {
        let b = self.dunia.bos.as_ref()?;
        let m = self.dunia.cari(b.nomor)?;
        Some((b.id, (m.nyawa / m.maks).clamp(0.0, 1.0), b.babak))
    }

    pub fn letak_bos(&self) -> Option<Vec3> {
        self.dunia.cari(self.dunia.bos.as_ref()?.nomor).map(|m| m.pos)
    }

    pub fn beruntun(&self) -> u32 {
        self.beruntun
    }

    /// 0 tenang, 1 tempur penuh; untuk musik.
    pub fn tegang(&self) -> f32 {
        self.tegang
    }
}
