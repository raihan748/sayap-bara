//! Tempat penting untuk misi, gerbang balapan, dan arus naik; disusun di atas tanah yang sudah jadi.
use crate::bentuk::{Bentuk, KAWAH};
use crate::{JenisPohon, Pohon, Rumah, baca_tinggi};
use glam::Vec3;
use sb_kontrak::isi::{JenisTitik, Titik};
use sb_kontrak::{Acak, ArusNaik};
use std::f32::consts::{FRAC_PI_2, TAU};

/// Jarak mendatar terkecil antartitik.
const SELA: f32 = 70.0;

struct Calon {
    x: f32,
    z: f32,
    h: f32,
    /// Beda tinggi dalam jari 10 m.
    landai: f32,
    /// Beda tinggi dalam jari 40 m.
    lapang: f32,
    /// Tinggi dikurangi rata-rata cincin 80 m: positif puncak, negatif ceruk.
    tonjol: f32,
    pohon: bool,
}

fn cincin(t: &[f32], x: f32, z: f32, r: f32) -> (f32, f32, f32) {
    let (mut lo, mut hi, mut s) = (f32::MAX, f32::MIN, 0.0);
    for i in 0..12 {
        let (dz, dx) = (i as f32 / 12.0 * TAU).sin_cos();
        let h = baca_tinggi(t, x + dx * r, z + dz * r);
        (lo, hi, s) = (lo.min(h), hi.max(h), s + h);
    }
    (lo, hi, s / 12.0)
}

fn calon(t: &[f32], rumah: &[Rumah], pohon: &[Pohon]) -> Vec<Calon> {
    let mut ada = vec![false; 256 * 256];
    let petak = |v: f32| (((v + 2048.0) / 16.0) as usize).min(255);
    for p in pohon.iter().filter(|p| p.jenis != JenisPohon::Perdu) {
        ada[petak(p.z) * 256 + petak(p.x)] = true;
    }
    let mut hasil = vec![];
    for j in -46..=46 {
        for i in -46..=46 {
            let (x, z) = (i as f32 * 40.0, j as f32 * 40.0);
            if x.hypot(z) > 1850.0 || rumah.iter().any(|q| (q.x - x).hypot(q.z - z) < 16.0) {
                continue;
            }
            let h = baca_tinggi(t, x, z);
            let (a, b, _) = cincin(t, x, z, 10.0);
            let (c, d, _) = cincin(t, x, z, 40.0);
            let (e, f, _) = cincin(t, x, z, 24.0);
            let tonjol = h - cincin(t, x, z, 80.0).2;
            hasil.push(Calon { x, z, h, landai: b.max(h) - a.min(h), lapang: d.max(f).max(h) - c.min(e).min(h), tonjol, pohon: ada[petak(z) * 256 + petak(x)] });
        }
    }
    hasil
}

fn titik(t: &[f32], jenis: JenisTitik, nomor: usize, x: f32, z: f32, jari: f32) -> Titik {
    Titik { jenis, nomor: nomor as u8, pos: Vec3::new(x, baca_tinggi(t, x, z).max(0.0), z), jari }
}

fn bebas(hasil: &[Titik], x: f32, z: f32) -> bool {
    hasil.iter().all(|q| (q.pos.x - x).hypot(q.pos.z - z) >= SELA)
}

/// Pilih `n` calon yang tersebar. `syarat(c, longgar)` makin lunak bila `longgar` naik.
fn pilih(t: &[f32], semua: &[Calon], hasil: &mut Vec<Titik>, jenis: JenisTitik, n: usize, jari: f32, syarat: impl Fn(&Calon, u8, usize) -> bool, bobot: impl Fn(&Calon, usize) -> f32) {
    for nomor in 0..n {
        let terbaik = (0..4u8).find_map(|longgar| {
            semua
                .iter()
                .filter(|c| syarat(c, longgar, nomor) && bebas(hasil, c.x, c.z))
                .map(|c| {
                    let sebar = hasil.iter().filter(|q| q.jenis == jenis).map(|q| (q.pos.x - c.x).hypot(q.pos.z - c.z)).fold(900.0f32, f32::min);
                    (c, sebar + bobot(c, nomor))
                })
                .max_by(|a, b| a.1.total_cmp(&b.1))
                .map(|p| p.0)
        });
        if let Some(c) = terbaik {
            hasil.push(titik(t, jenis, nomor, c.x, c.z, jari));
        }
    }
}

/// Arunika: cari dataran atau laut lapang berjari 130 m, sejauh mungkin dari desa.
fn cari_arena_bos(t: &[f32], desa: (f32, f32)) -> (f32, f32) {
    let mut terbaik = ((0.0, 1750.0), f32::MIN);
    for j in -17..=17 {
        for i in -17..=17 {
            let (x, z) = (i as f32 * 100.0, j as f32 * 100.0);
            let h = baca_tinggi(t, x, z);
            let (mut lo, mut hi) = (h, h);
            for r in [25.0, 50.0, 75.0, 100.0, 125.0] {
                let (a, b, _) = cincin(t, x, z, r);
                (lo, hi) = (lo.min(a), hi.max(b));
            }
            let layak = if hi < -1.0 { 0.0 } else if lo > 1.0 { hi - lo } else { 99.0 };
            let nilai = -layak * 100.0 + (x - desa.0).hypot(z - desa.1).min(900.0) - x.hypot(z) * 0.2;
            if nilai > terbaik.1 {
                terbaik = ((x, z), nilai);
            }
        }
    }
    terbaik.0
}

struct Jalur<'a> {
    t: &'a [f32],
    jumlah: usize,
    jatah: u32,
    r: Acak,
    isi: Vec<Vec3>,
}

impl Jalur<'_> {
    fn lantai(&self, x: f32, z: f32) -> f32 {
        baca_tinggi(self.t, x, z).max(0.0)
    }

    /// Cari gerbang berikutnya dengan arah `arah`; mundur bila buntu.
    fn maju(&mut self, arah: f32) -> bool {
        if self.isi.len() >= self.jumlah {
            return true;
        }
        let Some(&lalu) = self.isi.last() else { return false };
        let mut pilihan: Vec<(f32, f32, Vec3)> = Vec::with_capacity(9);
        for belok in [-0.95f32, -0.65, -0.4, -0.18, 0.0, 0.18, 0.4, 0.65, 0.95] {
            if self.jatah == 0 {
                return false;
            }
            self.jatah -= 1;
            let a = arah + belok;
            let jarak = self.r.antara(104.0, 156.0);
            let (x, z) = (lalu.x + a.cos() * jarak, lalu.z + a.sin() * jarak);
            if x.hypot(z) > 1800.0 || self.isi.iter().any(|q| (q.x - x).hypot(q.z - z) < 80.0) {
                continue;
            }
            let dasar = self.lantai(x, z);
            let mut y = (dasar + 32.0).max(lalu.y - 50.0).min(dasar + 68.0);
            // angkat sampai seluruh ruas lewat di atas tanah
            let langkah = (jarak / 4.0) as usize;
            for k in 1..=langkah {
                let u = k as f32 / langkah as f32;
                let perlu = self.lantai(lalu.x + (x - lalu.x) * u, lalu.z + (z - lalu.z) * u) + 9.0;
                y = y.max(lalu.y + (perlu - lalu.y) / u);
            }
            if y > dasar + 68.0 || (y - lalu.y).abs() > 62.0 {
                continue;
            }
            // suka lembah dan ngarai, berputar pelan, tidak terlalu jauh dari tengah
            let nilai = dasar + belok.abs() * 14.0 + (x.hypot(z) - 800.0).abs() * 0.07 - belok * 6.0;
            pilihan.push((nilai, a, Vec3::new(x, y, z)));
        }
        pilihan.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, a, p) in pilihan {
            self.isi.push(p);
            if self.maju(a) {
                return true;
            }
            self.isi.pop();
        }
        false
    }
}

/// Empat balapan, masing-masing mulai di seperempat pulau yang berbeda.
pub fn gerbang(t: &[f32], nomor: u8, desa: (f32, f32, f32)) -> Vec<Vec<Vec3>> {
    let mut hasil: Vec<Vec<Vec3>> = vec![];
    for k in 0..4usize {
        let jumlah = 12 + (usize::from(nomor) + k * 2) % 5;
        let mut r = Acak::baru(5150 + u32::from(nomor) * 31 + k as u32);
        let mut jadi = vec![];
        for coba in 0..200 {
            let sudut = k as f32 * FRAC_PI_2 + 0.8 + r.antara(-0.6, 0.6);
            let jauh = r.antara(450.0, if coba < 60 { 950.0 } else { 1400.0 });
            let (x, z) = (sudut.cos() * jauh, sudut.sin() * jauh);
            let y = baca_tinggi(t, x, z).max(0.0) + 32.0;
            if (x - desa.0).hypot(z - desa.1) < 90.0 || hasil.iter().filter_map(|g| g.first()).any(|g| (g.x - x).hypot(g.z - z) < 160.0) {
                continue;
            }
            let mut j = Jalur { t, jumlah, jatah: 2500, r: Acak::baru(r.f().to_bits()), isi: vec![Vec3::new(x, y, z)] };
            if j.maju(sudut + FRAC_PI_2 + r.antara(-0.7, 0.7)) {
                jadi = j.isi;
                break;
            }
        }
        hasil.push(jadi);
    }
    hasil
}

pub fn susun(bentuk: &Bentuk, t: &[f32], rumah: &[Rumah], pohon: &[Pohon], gerbang: &[Vec<Vec3>], lahar: impl Fn(f32, f32) -> bool) -> Vec<Titik> {
    let desa = bentuk.desa();
    let mut semua = calon(t, rumah, pohon);
    semua.retain(|c| [(0.0, 0.0), (14.0, 0.0), (-14.0, 0.0), (0.0, 14.0), (0.0, -14.0)].iter().all(|(x, z)| !lahar(c.x + x, c.z + z)));
    let mut hasil = vec![titik(t, JenisTitik::Desa, 0, desa.0, desa.1, 120.0)];
    for (i, g) in gerbang.iter().enumerate() {
        if let Some(g) = g.first() {
            hasil.push(titik(t, JenisTitik::Balapan, i, g.x, g.z, 20.0));
        }
    }
    let bos = bentuk.arena_bos().unwrap_or_else(|| cari_arena_bos(t, (desa.0, desa.1)));
    hasil.push(titik(t, JenisTitik::Sarang, 0, bos.0, bos.1, 125.0));
    let darat = |c: &Calon| c.h > 2.0;
    pilih(t, &semua, &mut hasil, JenisTitik::Arena, 6, 45.0, |c, l, _| (darat(c) && c.lapang <= [6.0, 10.0, 16.0, 30.0][l as usize]) || (l >= 2 && c.h < -2.0 && c.lapang < 8.0), |c, _| {
        -c.lapang * 18.0 - if c.pohon { 120.0 } else { 0.0 }
    });
    pilih(t, &semua, &mut hasil, JenisTitik::Warga, 6, 10.0, |c, l, _| darat(c) && c.landai <= [2.0, 3.0, 4.0, 5.0][l as usize], |c, _| -c.landai * 25.0 - if c.pohon { 200.0 } else { 0.0 });
    pilih(t, &semua, &mut hasil, JenisTitik::Menara, 8, 12.0, |c, l, _| darat(c) && c.landai <= [6.0, 10.0, 18.0, 40.0][l as usize], |c, _| c.tonjol * 6.0 + c.h * 0.6);
    pilih(t, &semua, &mut hasil, JenisTitik::Teka, 5, 30.0, |c, l, _| darat(c) && c.lapang <= [7.0, 14.0, 26.0, 60.0][l as usize], |c, _| -c.lapang * 8.0);
    pilih(t, &semua, &mut hasil, JenisTitik::SarangNaga, 4, 40.0, |c, l, _| darat(c) && c.landai <= [6.0, 12.0, 24.0, 60.0][l as usize], |c, _| c.h * 0.8 + (c.x - desa.0).hypot(c.z - desa.1) * 0.2);
    // peti bergiliran: puncak, ceruk, pelosok jauh
    pilih(t, &semua, &mut hasil, JenisTitik::Peti, 15, 6.0, |c, l, _| darat(c) && c.landai <= [12.0, 20.0, 35.0, 90.0][l as usize], |c, n| match n % 3 {
        0 => c.tonjol * 14.0 + c.h,
        1 => -c.tonjol * 14.0,
        _ => c.x.hypot(c.z) * 0.6,
    });
    urutkan(&mut hasil, desa);
    hasil
}

/// Nomor kecil dekat desa, supaya misi awal tidak menyuruh pemain terbang ke ujung pulau.
/// Warga nomor 0 menunggu di tempat terendah, dekat air.
fn urutkan(hasil: &mut [Titik], desa: (f32, f32, f32)) {
    use JenisTitik::*;
    for jenis in [Menara, Arena, Teka, SarangNaga, Peti, Warga] {
        let mut sama: Vec<Titik> = hasil.iter().filter(|t| t.jenis == jenis).copied().collect();
        sama.sort_by(|a, b| (a.pos.x - desa.0).hypot(a.pos.z - desa.1).total_cmp(&(b.pos.x - desa.0).hypot(b.pos.z - desa.1)));
        if jenis == Warga && let Some(i) = (0..sama.len()).min_by(|&a, &b| sama[a].pos.y.total_cmp(&sama[b].pos.y)) {
            sama[..=i].rotate_right(1);
        }
        for (i, (lama, baru)) in hasil.iter_mut().filter(|t| t.jenis == jenis).zip(sama).enumerate() {
            *lama = Titik { nomor: i as u8, ..baru };
        }
    }
}

/// Tiang udara hangat khas tiap pulau.
pub fn arus(t: &[f32], nomor: u8) -> Vec<ArusNaik> {
    // (x, z, jari, tinggi tiang, kuat)
    let buat = |x: f32, z: f32, jari: f32, tinggi: f32, kuat: f32| {
        let bawah = baca_tinggi(t, x, z).max(0.0);
        ArusNaik { x, z, jari, bawah, atas: bawah + tinggi, kuat }
    };
    let banyak = |n: usize, jauh: f32, jari: f32, tinggi: f32, kuat: f32| {
        (0..n).map(move |i| {
            let (s, c) = (i as f32 / n as f32 * TAU + f32::from(nomor)).sin_cos();
            let r = jauh * if i % 2 == 0 { 1.0 } else { 0.55 };
            buat(c * r, s * r, jari, tinggi, kuat)
        })
    };
    match nomor {
        0 => vec![buat(-640.0, 330.0, 90.0, 180.0, 10.0), buat(790.0, -120.0, 60.0, 220.0, 13.0), buat(-90.0, -620.0, 80.0, 300.0, 12.0)],
        1 => banyak(9, 950.0, 70.0, 280.0, 16.0).collect(),
        4 => KAWAH.iter().map(|k| buat(k.0, k.1, k.4 * 0.7, 340.0, 22.0)).collect(),
        5 => banyak(10, 900.0, 75.0, 420.0, 18.0).collect(),
        _ => banyak(5, 800.0, 65.0, 220.0, 11.0).collect(),
    }
}
