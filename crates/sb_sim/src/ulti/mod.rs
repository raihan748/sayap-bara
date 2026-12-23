//! Memainkan jurus pamungkas dari `sb_isi::ULTI`.
//! Semua gerak dihitung dari waktu jurus, jadi jurus yang sama selalu terlihat sama.
mod kendali;
mod langit;
mod pola;
mod wilayah;
mod wujud;

use glam::{Vec2, Vec3};
use pola::{Cat, jendela};
use sb_kontrak::bunyi::{Bunyi, PesanBunyi};
use sb_kontrak::hitung::{halus, jepit};
use sb_kontrak::isi::{DataUlti, Pola};
use sb_kontrak::tampil::Gambar;
use sb_kontrak::tempur::Keluaran;
use sb_kontrak::ulti::{KonteksUlti, Pamungkas, StatusUlti, TipeUlti};
use sb_kontrak::Unsur;

const JANGKAUAN: f32 = 300.0;
const MAKS_GAMBAR: usize = 260;
const MAKS_BUTIR: u32 = 60;

/// Keadaan yang dibawa antar bingkai oleh jurus yang dikemudikan.
#[derive(Default)]
pub(crate) struct Ingatan {
    /// Titik yang dikemudikan pemain.
    pub kursor: Vec3,
    /// Sudut hadap kemudi (ombak, kawanan).
    pub hadap: f32,
    /// Sasaran yang sudah ditandai.
    pub tanda: Vec<Vec3>,
    /// Waktu ketukan tepat atau tarikan terakhir.
    pub ketuk: Option<f32>,
}

struct Jurus {
    data: &'static DataUlti,
    nomor: u8,
    tingkat: u8,
    panjang: f32,
    t: f32,
    durasi: f32,
    puncak: f32,
    mulai: bool,
    pusat: Vec3,
    arah: Vec3,
    ingat: Ingatan,
    dibayar: f32,
    maju: f32,
    tertunda: f32,
    ditekan: bool,
    berpuncak: bool,
    selesai: bool,
    kamera: Option<(Vec3, Vec3, f32)>,
    laju: f32,
}

/// `tingkat` kebangkitan 1..3. `pertama` memutar versi panjang.
pub fn mulai(id: u8, tingkat: u8, pertama: bool) -> Box<dyn Pamungkas> {
    let data = sb_isi::ulti(id);
    let tingkat = tingkat.clamp(1, 3);
    let panjang = if pertama { 1.0 } else { 0.0 };
    let mut j = Jurus {
        data,
        nomor: id,
        tingkat,
        panjang,
        t: 0.0,
        durasi: 0.0,
        puncak: 0.0,
        mulai: false,
        pusat: Vec3::ZERO,
        arah: Vec3::Z,
        ingat: Ingatan::default(),
        dibayar: 0.0,
        maju: 0.0,
        tertunda: 0.0,
        ditekan: false,
        berpuncak: false,
        selesai: false,
        kamera: None,
        laju: 1.0,
    };
    let mut terbesar = 0.0;
    for b in data.babak.iter().filter(|b| b.tingkat <= tingkat) {
        let (m, l) = j.waktu_babak(b.mulai, b.lama);
        j.durasi = j.durasi.max(m + l);
        if b.porsi > terbesar {
            terbesar = b.porsi;
            j.puncak = m + l * jendela(b.pola).0;
        }
    }
    Box::new(j)
}

/// Nomor jurus ganda untuk pasangan unsur ini.
pub fn ganda(a: Unsur, b: Unsur) -> Option<u8> {
    let cocok = |d: &DataUlti| d.unsur2.is_some_and(|u2| (d.unsur == a && u2 == b) || (d.unsur == b && u2 == a));
    sb_isi::ULTI.iter().enumerate().skip(24).take(12).find(|(_, d)| cocok(d)).map(|(i, _)| i as u8)
}

fn aman(v: Vec3, cadangan: Vec3) -> Vec3 {
    if v.is_finite() { v } else { cadangan }
}

impl Jurus {
    /// Versi panjang: babak pembuka diulur, sisanya digeser.
    fn waktu_babak(&self, mulai: f32, lama: f32) -> (f32, f32) {
        if mulai <= 0.0 { (0.0, lama + self.panjang) } else { (mulai + self.panjang, lama) }
    }

    fn sinema(&self) -> bool {
        self.data.tipe == TipeUlti::Sinema
    }

    /// Porsi yang seharusnya sudah dibagikan pada waktu `t`.
    fn jadwal(&self) -> f32 {
        if self.t >= self.durasi {
            return 1.0;
        }
        let mut s = 0.0;
        for b in self.data.babak.iter().filter(|b| b.tingkat <= self.tingkat && b.porsi > 0.0) {
            let (m, l) = self.waktu_babak(b.mulai, b.lama);
            let (a, z) = jendela(b.pola);
            s += b.porsi * jepit((self.t - m - l * a) / (l * (z - a)).max(0.01), 0.0, 1.0);
        }
        s
    }

    fn awali(&mut self, k: &mut KonteksUlti, pemilik: Vec3) {
        self.mulai = true;
        self.arah = aman(Vec3::new(k.arah.x, 0.0, k.arah.z), Vec3::Z).normalize_or(Vec3::Z);
        let (mut jumlah, mut n) = (Vec3::ZERO, 0.0);
        for s in k.sasaran.iter().filter(|s| s.is_finite() && s.distance(pemilik) < 220.0) {
            jumlah += *s;
            n += 1.0;
        }
        let p = if n > 0.0 { jumlah / n } else { pemilik + self.arah * 90.0 };
        self.pusat = Vec3::new(p.x, self.lantai(k, p.x, p.z), p.z);
        self.ingat.kursor = pemilik + self.arah * 40.0;
        self.ingat.hadap = self.arah.x.atan2(self.arah.z);
        k.keluar.bunyi.push(PesanBunyi { bunyi: Bunyi::UltiMulai(self.data.unsur), pos: None, kuat: 1.0 });
    }

    fn lantai(&self, k: &KonteksUlti, x: f32, z: f32) -> f32 {
        let h = k.medan.tanah(x, z);
        if h.is_finite() { h.max(0.0) } else { 0.0 }
    }

    fn kemudikan(&mut self, dt: f32, k: &KonteksUlti) {
        if self.data.tipe != TipeUlti::Kendali {
            return;
        }
        let u = if k.kemudi.is_finite() { k.kemudi.clamp(Vec2::splat(-1.0), Vec2::ONE) } else { Vec2::ZERO };
        let utama = self.data.babak.iter().find(|b| b.porsi > 0.0).map(|b| b.pola);
        let i = &mut self.ingat;
        match utama {
            // Kawanan dan ombak terus melaju; pemain membelokkannya.
            Some(Pola::Kawanan | Pola::Ombak) => {
                i.hadap -= u.x * 1.8 * dt;
                let laju = if utama == Some(Pola::Ombak) { 24.0 } else { 48.0 };
                i.kursor += Vec3::new(i.hadap.sin(), 0.0, i.hadap.cos()) * laju * dt;
                i.kursor.y += u.y * 40.0 * dt;
            }
            _ => {
                let kanan = self.arah.cross(Vec3::Y);
                i.kursor += (kanan * u.x + Vec3::Y * u.y) * 70.0 * dt;
            }
        }
        let geser = i.kursor - self.pusat;
        let datar = Vec2::new(geser.x, geser.z).clamp_length_max(230.0);
        let (x, z) = (self.pusat.x + datar.x, self.pusat.z + datar.y);
        let dasar = self.lantai(k, x, z);
        self.ingat.kursor = Vec3::new(x, jepit(self.ingat.kursor.y, dasar + 6.0, dasar + 160.0), z);
    }

    fn tekanan(&mut self, k: &mut KonteksUlti) -> bool {
        // Tekanan yang memanggil jurus tidak boleh ikut terhitung.
        if !k.tekan || self.t < 0.25 {
            return false;
        }
        if self.sinema() {
            let tepat = !self.ditekan && (self.t - self.puncak).abs() <= 0.3;
            if tepat {
                self.tertunda += 0.2;
                self.ingat.ketuk = Some(self.t);
                k.keluar.bunyi.push(PesanBunyi { bunyi: Bunyi::Gong, pos: None, kuat: 1.0 });
            }
            let lewati = self.ditekan || self.t > self.puncak + 0.3;
            self.ditekan = true;
            return lewati;
        }
        if self.data.tipe == TipeUlti::Kendali {
            let gong = self.data.babak.iter().any(|b| b.porsi > 0.5 && b.pola == Pola::CincinGong);
            // Ketukan gong hanya sah di dekat hitungan.
            if !gong || kendali::selisih_hitungan(self.t) < 0.18 {
                if self.ingat.ketuk.is_none_or(|w| self.t - w > 0.35) {
                    self.ingat.ketuk = Some(self.t);
                    self.maju += 0.06;
                    k.keluar.guncang = k.keluar.guncang.max(0.5);
                    k.keluar.bunyi.push(PesanBunyi { bunyi: Bunyi::Gong, pos: Some(self.ingat.kursor), kuat: 1.0 });
                }
            }
        }
        false
    }

    fn bagikan(&mut self, k: &mut KonteksUlti, pemilik: Vec3, akhir: bool) {
        let jatah = (self.jadwal() + self.maju).min(1.0).max(self.dibayar);
        let jatah = if akhir { 1.0 } else { jatah };
        self.tertunda += jatah - self.dibayar;
        self.dibayar = jatah;
        if self.tertunda <= 0.0 {
            return;
        }
        let (titik, jari) = match self.data.tipe {
            TipeUlti::Kendali => (self.ingat.kursor, 75.0),
            TipeUlti::Wujud => (pemilik, 100.0),
            _ => (self.pusat, JANGKAUAN),
        };
        let kena = |s: &Vec3| {
            s.is_finite() && (s.distance(titik) <= jari || (akhir && (s.distance(self.pusat) <= JANGKAUAN || s.distance(pemilik) <= JANGKAUAN)))
        };
        let n = k.sasaran.iter().take(u16::MAX as usize).filter(|s| kena(s)).count();
        if n == 0 {
            return;
        }
        let bagi = self.tertunda / n as f32;
        for (i, _) in k.sasaran.iter().take(u16::MAX as usize).enumerate().filter(|(_, s)| kena(s)) {
            k.hantam.push((i as u16, bagi));
        }
        self.tertunda = 0.0;
    }

    fn gambar(&mut self, dt: f32, k: &mut KonteksUlti, pemilik: Vec3) {
        let data = self.data;
        for (urut, b) in data.babak.iter().enumerate().filter(|(_, b)| b.tingkat <= self.tingkat) {
            let (m, l) = self.waktu_babak(b.mulai, b.lama);
            let u = self.t - m;
            if u < 0.0 || u > l {
                continue;
            }
            let (inti, dasar) = match data.tipe {
                TipeUlti::Wujud => (pemilik, pemilik),
                TipeUlti::Kendali => (self.ingat.kursor, self.ingat.kursor),
                _ => (self.pusat + Vec3::Y * 30.0, self.pusat),
            };
            let dasar = Vec3::new(dasar.x, self.lantai(k, dasar.x, dasar.z), dasar.z);
            let mut c = Cat {
                k: &mut *k.keluar,
                medan: k.medan,
                sasaran: k.sasaran,
                ingat: &mut self.ingat,
                t: self.t,
                u,
                f: jepit(u / l.max(0.01), 0.0, 1.0),
                lama: l,
                dt,
                pusat: dasar,
                inti,
                pemilik,
                arah: if data.tipe == TipeUlti::Wujud { aman(k.arah, self.arah).normalize_or(self.arah) } else { self.arah },
                jumlah: u32::from(b.jumlah),
                r: b.jari,
                unsur: if urut % 2 == 1 { data.unsur } else { data.unsur2.unwrap_or(data.unsur) },
                nomor: self.nomor,
                benih: u32::from(self.nomor) * 977 + urut as u32 * 131 + 7,
            };
            pola::lukis(b.pola, &mut c);
        }
    }

    fn sutradara(&mut self, k: &mut KonteksUlti) {
        let dekat = halus(0.0, 0.3, (self.t - self.puncak).abs() - 0.15);
        self.laju = match self.data.tipe {
            TipeUlti::Sinema => 0.3 + 0.7 * dekat,
            TipeUlti::Kendali if self.data.babak.iter().any(|b| b.porsi > 0.5 && b.pola == Pola::TebasKilat) => {
                1.0 - 0.75 * halus(0.3, 0.9, self.t) * halus(self.durasi - 0.8, self.durasi - 1.6, self.t)
            }
            _ => 1.0,
        };
        if !self.sinema() {
            return;
        }
        let r = self.data.babak.iter().map(|b| b.jari).fold(40.0, f32::max).min(120.0);
        let belakang = (-self.arah.x).atan2(-self.arah.z) + 0.9 * (self.t / self.durasi.max(0.1) - 0.5);
        let mut mata = self.pusat + Vec3::new(belakang.sin(), 0.0, belakang.cos()) * r * 2.1 + Vec3::Y * r * 0.8;
        mata.y = mata.y.max(self.lantai(k, mata.x, mata.z) + 15.0);
        let pengaruh = halus(0.0, 0.7, self.t) * halus(self.durasi, self.durasi - 0.7, self.t);
        self.kamera = Some((mata, self.pusat + Vec3::Y * r * 0.55, pengaruh));

        let sisa = self.puncak - self.t;
        if sisa > 0.0 && sisa < 0.8 {
            // Cincin yang menyempit memberi tahu kapan harus menekan.
            k.keluar.gambar.push(Gambar::Cincin { pos: self.pusat + Vec3::Y * r * 0.55, normal: (mata - self.pusat).normalize_or(Vec3::Y), jari: r * (0.18 + sisa), tebal: 1.2, warna: [1.0, 0.85, 0.4, 0.8] });
        }
        if self.t >= self.puncak && self.t < self.puncak + 0.12 {
            k.keluar.gambar.push(Gambar::Tirai { warna: [1.0, 0.95, 0.85, 0.5 * (1.0 - (self.t - self.puncak) / 0.12)] });
        }
    }

    fn bunyi_puncak(&mut self, keluar: &mut Keluaran) {
        if !self.berpuncak {
            self.berpuncak = true;
            keluar.bunyi.push(PesanBunyi { bunyi: Bunyi::UltiPuncak(self.data.unsur), pos: Some(self.pusat), kuat: 1.0 });
            keluar.guncang = 1.0;
        }
    }
}

/// Menjaga anggaran gambar, butir, dan naga hantu untuk bingkai ini.
fn batasi(k: &mut Keluaran, gambar_awal: usize, naga_awal: usize) {
    let mut sisa = MAKS_BUTIR;
    let mut i = 0;
    let mut n = 0;
    k.gambar.retain_mut(|g| {
        i += 1;
        if i <= gambar_awal {
            return true;
        }
        if let Gambar::Butir { jumlah, .. } = g {
            *jumlah = u32::from(*jumlah).min(sisa) as u16;
            sisa -= u32::from(*jumlah);
            if *jumlah == 0 {
                return false;
            }
        }
        n += 1;
        n <= MAKS_GAMBAR
    });
    k.naga.truncate(naga_awal + 3);
}

impl Pamungkas for Jurus {
    fn tipe(&self) -> TipeUlti {
        self.data.tipe
    }

    fn langkah(&mut self, dt: f32, k: &mut KonteksUlti) -> StatusUlti {
        if self.selesai {
            return StatusUlti::Selesai;
        }
        let dt = if dt.is_finite() { jepit(dt, 0.0, 0.1) } else { 0.0 };
        let pemilik = aman(k.pemilik, self.pusat);
        let (gambar_awal, naga_awal) = (k.keluar.gambar.len(), k.keluar.naga.len());
        if !self.mulai {
            self.awali(k, pemilik);
        }
        self.t += dt;
        self.kemudikan(dt, k);
        let lewati = self.tekanan(k);
        let akhir = lewati || self.t >= self.durasi;
        self.bagikan(k, pemilik, akhir);
        if akhir {
            // Bonus tekan-tepat dan sisa jadwal sudah dibayar di atas.
            self.bunyi_puncak(k.keluar);
            self.selesai = true;
            self.kamera = None;
            self.laju = 1.0;
            return StatusUlti::Selesai;
        }
        if self.t >= self.puncak {
            self.bunyi_puncak(k.keluar);
        }
        let gema = 0.8 * halus(0.8, 0.0, self.t - self.puncak) * halus(-0.01, 0.0, self.t - self.puncak);
        k.keluar.guncang = jepit(k.keluar.guncang.max(gema), 0.0, 1.0);
        self.gambar(dt, k, pemilik);
        self.sutradara(k);
        batasi(k.keluar, gambar_awal, naga_awal);
        StatusUlti::Jalan
    }

    fn kamera(&self) -> Option<(Vec3, Vec3, f32)> {
        self.kamera
    }

    fn laju_waktu(&self) -> f32 {
        self.laju
    }
}
