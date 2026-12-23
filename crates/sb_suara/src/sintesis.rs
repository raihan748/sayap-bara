//! Perakit gelombang murni: tanpa browser, hasilnya sama di mana saja.
use crate::gamelan::Alat;
use sb_kontrak::{Bunyi, Unsur};
use std::f32::consts::TAU;

/// Laju cuplik baku semua sampel.
pub const LAJU: f32 = 32_000.0;

/// Semua bunyi, yang paling sering dipakai lebih dulu.
pub fn semua() -> Vec<Bunyi> {
    use Bunyi::*;
    let mut v = vec![Tombol, Kepak, PeluruMusuh, MusuhMati, Luka, Hindar];
    for f in [Sembur as fn(Unsur) -> Bunyi, Kena, Reaksi, Keahlian, GantiNaga] {
        v.extend(Unsur::SEMUA.map(f));
    }
    v.extend([Gong, Darat, Lentera, Peringatan, Peti, Hadiah, Gerbang, Batal, MisiMulai, MisiSelesai, LevelNaik]);
    v.extend(Unsur::SEMUA.map(UltiMulai));
    v.extend(Unsur::SEMUA.map(UltiPuncak));
    v.extend([BosMuncul, BosKalah, Telur, Tumbang]);
    v
}

pub fn jumlah_varian(b: Bunyi) -> u8 {
    match b {
        Bunyi::Kepak | Bunyi::PeluruMusuh | Bunyi::MusuhMati => 3,
        _ => 2,
    }
}

/// Lama dalam detik. Dijaga ketat: seluruh varian harus muat dalam 35 detik.
fn lama(b: Bunyi) -> f32 {
    use Bunyi::*;
    match b {
        Sembur(_) => 0.15,
        Kena(_) => 0.09,
        Reaksi(_) => 0.16,
        Keahlian(_) => 0.18,
        GantiNaga(_) => 0.14,
        UltiMulai(_) => 0.23,
        UltiPuncak(_) => 0.27,
        Tombol => 0.05,
        Batal => 0.1,
        PeluruMusuh => 0.11,
        Kepak => 0.22,
        Hindar | Luka => 0.2,
        MusuhMati => 0.22,
        Darat | MisiMulai | Peti => 0.27,
        Peringatan | Lentera | Telur => 0.32,
        Hadiah | Gerbang => 0.34,
        MisiSelesai | LevelNaik => 0.42,
        Tumbang => 0.55,
        BosMuncul | BosKalah => 0.7,
        Gong => 1.0,
    }
}

struct Acak(u32);
impl Acak {
    fn baru(benih: u32) -> Self {
        Acak(benih.wrapping_mul(0x9E37_79B9) | 1)
    }
    /// -1..1
    fn n(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}

#[derive(Clone, Copy)]
enum Saring {
    Rendah,
    Pita,
    Tinggi,
}

/// Satu lapisan: kapan mulai, berapa lama, sekeras apa, dan bentuk selubungnya.
#[derive(Clone, Copy)]
struct L {
    mulai: f32,
    lama: f32,
    amp: f32,
    naik: f32,
    /// Laju luruh per detik; 0 berarti ditahan sampai pelepasan di ujung.
    luruh: f32,
}
const fn l(mulai: f32, lama: f32, amp: f32, naik: f32, luruh: f32) -> L {
    L { mulai, lama, amp, naik, luruh }
}

struct Kanvas {
    d: Vec<f32>,
    sr: f32,
    acak: Acak,
}

impl Kanvas {
    fn baru(detik: f32, sr: f32, benih: u32) -> Self {
        Kanvas { d: vec![0.0; (detik * sr) as usize], sr, acak: Acak::baru(benih) }
    }

    /// `f(t, p)` dengan t detik sejak mulai dan p bagian 0..1.
    fn lapis(&mut self, s: L, mut f: impl FnMut(f32, f32, &mut Acak) -> f32) {
        let awal = (s.mulai.max(0.0) * self.sr) as usize;
        let n = (s.lama * self.sr) as usize;
        let lepas = (s.lama * 0.25).min(0.08);
        for (i, x) in self.d.iter_mut().skip(awal).take(n).enumerate() {
            let t = i as f32 / self.sr;
            let e = (t / s.naik.max(0.001)).min(1.0) * ((s.lama - t) / lepas.max(0.001)).clamp(0.0, 1.0) * (-s.luruh * t).exp();
            *x += f(t, t / s.lama.max(0.001), &mut self.acak) * e * s.amp;
        }
    }

    /// Sinus yang meluncur dari f0 ke f1.
    fn sinus(&mut self, s: L, f0: f32, f1: f32) {
        let (sr, mut fasa) = (self.sr, 0.0f32);
        self.lapis(s, |_, p, _| {
            fasa = (fasa + (f0 + (f1 - f0) * p).min(sr * 0.45) / sr).fract();
            (TAU * fasa).sin()
        });
    }

    /// FM dua operator; rasio tak bulat memberi warna logam.
    fn fm(&mut self, s: L, f: f32, rasio: f32, indeks: f32) {
        let f = f.min(self.sr * 0.4);
        self.lapis(s, |t, p, _| (TAU * f * t + indeks * (1.0 - p) * (TAU * f * rasio * t).sin()).sin());
    }

    /// Derau lewat saringan biquad yang frekuensinya meluncur.
    fn derau(&mut self, s: L, jenis: Saring, f0: f32, f1: f32, q: f32) {
        let sr = self.sr;
        let (mut x1, mut x2, mut y1, mut y2) = (0.0f32, 0.0, 0.0, 0.0);
        self.lapis(s, |_, p, a| {
            let w = TAU * (f0 + (f1 - f0) * p).clamp(20.0, sr * 0.45) / sr;
            let (sn, cs) = w.sin_cos();
            let alfa = sn / (2.0 * q);
            let (b0, b1, b2) = match jenis {
                Saring::Rendah => ((1.0 - cs) / 2.0, 1.0 - cs, (1.0 - cs) / 2.0),
                Saring::Pita => (alfa, 0.0, -alfa),
                Saring::Tinggi => ((1.0 + cs) / 2.0, -1.0 - cs, (1.0 + cs) / 2.0),
            };
            let x = a.n();
            let y = (b0 * x + b1 * x1 + b2 * x2 + 2.0 * cs * y1 - (1.0 - alfa) * y2) / (1.0 + alfa);
            (x2, x1, y2, y1) = (x1, x, y1, y);
            y
        });
    }

    /// Petikan Karplus-Strong.
    fn petik(&mut self, s: L, f: f32, redam: f32) {
        let panjang = self.sr / f.max(30.0) - 0.5;
        let n = (panjang as usize).max(2);
        // Pecahan cuplik disaring lolos-semua supaya nada tidak fals.
        let c = (1.0 - panjang.fract()) / (1.0 + panjang.fract());
        let mut tali: Vec<f32> = (0..n).map(|_| self.acak.n()).collect();
        let (mut i, mut lalu, mut ap_x, mut ap_y) = (0, 0.0f32, 0.0f32, 0.0f32);
        self.lapis(s, |_, _, _| {
            let Some(x) = tali.get_mut(i) else { return 0.0 };
            let keluar = *x;
            let rata = (keluar + lalu) * 0.5 * redam;
            lalu = keluar;
            ap_y = c * rata + ap_x - c * ap_y;
            ap_x = rata;
            *x = ap_y;
            i = (i + 1) % n;
            keluar
        });
    }

    /// Lempeng atau pencon: parsial tak selaras yang luruh sendiri-sendiri.
    fn logam(&mut self, s: L, f: f32, parsial: &[(f32, f32, f32)]) {
        for &(rasio, amp, luruh) in parsial {
            self.fm(L { amp: s.amp * amp, luruh: s.luruh * luruh, ..s }, f * rasio, 1.41, 0.35);
        }
    }

    fn gong(&mut self, s: L, f: f32) {
        // Pasangan yang nyaris sama menghasilkan "ombak" gong.
        for (rasio, amp, luruh) in [(1.0, 1.0, 1.0), (1.018, 0.8, 1.0), (2.0, 0.5, 1.4), (2.76, 0.3, 2.0), (4.07, 0.18, 2.8), (5.4, 0.1, 4.0)] {
            self.sinus(L { amp: s.amp * amp, luruh: s.luruh * luruh, ..s }, f * rasio, f * rasio);
        }
        self.derau(l(s.mulai, 0.08, s.amp * 0.8, 0.002, 40.0), Saring::Rendah, 900.0, 200.0, 0.7);
    }

    /// Dentum rendah dengan hentakan derau di depan.
    fn dentum(&mut self, mulai: f32, lama: f32, amp: f32) {
        self.sinus(l(mulai, lama, amp, 0.004, 3.5 / lama), 150.0, 38.0);
        self.derau(l(mulai, lama.min(0.1), amp * 0.9, 0.002, 35.0), Saring::Rendah, 1400.0, 150.0, 0.7);
    }

    /// Watak tiap unsur, dipakai semua peristiwa berunsur.
    fn unsur(&mut self, u: Unsur, s: L, nada: f32) {
        use Saring::*;
        let a = s.amp;
        let bagi = |k: f32| L { amp: a * k, ..s };
        match u {
            Unsur::Api => {
                self.derau(bagi(1.6), Rendah, 1100.0 * nada, 700.0 * nada, 1.1);
                self.derau(bagi(0.5), Pita, 2600.0 * nada, 1800.0 * nada, 1.5);
                self.sinus(bagi(0.3), 90.0 * nada, 65.0 * nada);
            }
            Unsur::Es => {
                self.derau(bagi(0.5), Tinggi, 4500.0 * nada, 6000.0 * nada, 0.8);
                self.fm(bagi(0.45), 1760.0 * nada, 2.76, 2.0);
                self.fm(bagi(0.3), 2637.0 * nada, 3.51, 1.2);
            }
            Unsur::Angin => {
                self.derau(bagi(1.8), Pita, 500.0 * nada, 1900.0 * nada, 2.5);
                self.derau(bagi(0.8), Pita, 1500.0 * nada, 700.0 * nada, 4.0);
            }
            Unsur::Tanah => {
                self.derau(bagi(2.2), Rendah, 380.0 * nada, 140.0 * nada, 1.3);
                self.sinus(bagi(0.8), 82.0 * nada, 48.0 * nada);
                self.derau(bagi(0.4), Pita, 900.0 * nada, 500.0 * nada, 6.0);
            }
            Unsur::Petir => {
                let mut sisa = 0.0f32;
                self.lapis(bagi(0.9), |_, _, r| {
                    if r.n() > 0.985 {
                        sisa = r.n().signum();
                    }
                    sisa *= 0.93;
                    sisa + r.n() * sisa.abs()
                });
                self.fm(bagi(0.4), 220.0 * nada, 7.13, 9.0);
            }
            Unsur::Air => {
                self.derau(bagi(0.8), Rendah, 1600.0 * nada, 500.0 * nada, 2.0);
                for i in 0..5 {
                    let t = s.mulai + s.lama * i as f32 * 0.17;
                    let f = (320.0 + 130.0 * ((i * 3) % 5) as f32) * nada;
                    self.sinus(l(t, s.lama * 0.3, a * 0.45, 0.006, 8.0), f, f * 2.1);
                }
            }
            Unsur::Cahaya => {
                for (i, r) in [1.0, 1.5, 2.0, 3.0].into_iter().enumerate() {
                    self.fm(bagi(0.35 - i as f32 * 0.05), 660.0 * r * nada, 2.0, 1.0);
                }
                self.derau(bagi(0.2), Tinggi, 5000.0, 7000.0, 0.7);
            }
            Unsur::Bayangan => {
                self.fm(bagi(0.55), 110.0 * nada, 1.51, 4.0);
                self.sinus(bagi(0.4), 117.0 * nada, 104.0 * nada);
                self.derau(bagi(0.9), Pita, 240.0 * nada, 800.0 * nada, 5.0);
            }
        }
    }

    /// Hilangkan geser DC, atur puncak, lalu landaikan kedua ujung.
    fn selesai(mut self, puncak: f32) -> Vec<f32> {
        let (mut x1, mut y1) = (0.0f32, 0.0f32);
        let k = 1.0 - TAU * 20.0 / self.sr;
        for x in &mut self.d {
            if !x.is_finite() {
                *x = 0.0;
            }
            y1 = *x - x1 + k * y1;
            x1 = *x;
            *x = y1;
        }
        let maks = self.d.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        let skala = if maks > 1e-6 { puncak.min(0.945) / maks } else { 0.0 };
        let n = self.d.len();
        let (masuk, keluar) = ((self.sr * 0.002).max(2.0), (self.sr * 0.012).max(2.0));
        for (i, x) in self.d.iter_mut().enumerate() {
            *x *= skala * (i as f32 / masuk).min(1.0) * ((n - 1 - i) as f32 / keluar).min(1.0);
        }
        self.d
    }
}

/// Motif empat nada tiap unsur (laras pelog), muncul saat pamungkas.
fn motif(u: Unsur) -> [f32; 4] {
    let c: [f32; 4] = match u {
        Unsur::Api => [0.0, 258.0, 675.0, 1200.0],
        Unsur::Es => [1200.0, 785.0, 675.0, 1320.0],
        Unsur::Angin => [258.0, 675.0, 785.0, 1458.0],
        Unsur::Tanah => [0.0, 120.0, 0.0, 675.0],
        Unsur::Petir => [675.0, 1200.0, 785.0, 1875.0],
        Unsur::Air => [785.0, 675.0, 258.0, 675.0],
        Unsur::Cahaya => [0.0, 675.0, 1200.0, 1875.0],
        Unsur::Bayangan => [675.0, 120.0, 258.0, 0.0],
    };
    c.map(|c| 392.0 * (c / 1200.0).exp2())
}

/// Sintesis satu varian bunyi pada laju cuplik `laju`.
pub fn rangkai(b: Bunyi, varian: u8, laju: f32) -> Vec<f32> {
    use Bunyi::*;
    use Saring::*;
    let sr = if laju.is_finite() { laju.clamp(8_000.0, 96_000.0) } else { LAJU };
    let v = varian % jumlah_varian(b);
    let d = lama(b);
    let n = 1.0 + 0.07 * v as f32;
    let benih = semua().iter().position(|x| *x == b).unwrap_or(0) as u32 * 8 + v as u32 + 1;
    let mut k = Kanvas::baru(d, sr, benih);
    let lonceng = |k: &mut Kanvas, t: f32, lama: f32, f: f32, amp: f32| {
        k.logam(l(t, lama, amp, 0.003, 4.0 / lama), f, &[(1.0, 1.0, 1.0), (2.76, 0.35, 1.8), (5.4, 0.12, 3.0)]);
    };
    let puncak = match b {
        Kepak => {
            k.derau(l(0.0, d, 1.0, 0.07, 9.0), Rendah, 700.0 * n, 180.0, 0.9);
            k.sinus(l(0.02, d - 0.02, 0.25, 0.04, 12.0), 85.0 * n, 50.0);
            0.55
        }
        Hindar => {
            k.derau(l(0.0, d, 1.0, 0.05, 6.0), Pita, 500.0 * n, 2800.0 * n, 2.0);
            0.6
        }
        Darat => {
            k.dentum(0.0, d, 1.0);
            k.derau(l(0.02, d - 0.02, 0.5, 0.02, 10.0), Pita, 900.0 * n, 250.0, 1.0);
            0.85
        }
        Sembur(u) => {
            k.unsur(u, l(0.0, d, 1.0, 0.03, 0.0), n);
            0.5
        }
        Kena(u) => {
            k.sinus(l(0.0, d, 0.9, 0.002, 40.0), 230.0 * n, 70.0);
            k.unsur(u, l(0.0, d, 0.8, 0.002, 30.0), n * 1.15);
            0.7
        }
        Reaksi(u) => {
            k.dentum(0.0, d, 0.9);
            k.unsur(u, l(0.0, d, 0.8, 0.004, 9.0), n);
            lonceng(&mut k, 0.02, d - 0.02, 880.0 * n, 0.4);
            0.88
        }
        Keahlian(u) => {
            k.unsur(u, l(0.0, d, 1.0, 0.05, 5.0), n * 0.85);
            k.sinus(l(0.0, d, 0.35, 0.03, 6.0), 220.0 * n, 660.0 * n);
            0.78
        }
        GantiNaga(u) => {
            let m = motif(u);
            for (i, f) in m.into_iter().take(3).enumerate() {
                k.petik(l(i as f32 * 0.035, d - i as f32 * 0.035, 0.6, 0.002, 8.0), f * n, 0.996);
            }
            k.unsur(u, l(0.0, d, 0.35, 0.05, 8.0), n);
            0.65
        }
        UltiMulai(u) => {
            for (i, f) in motif(u).into_iter().enumerate() {
                let t = i as f32 * 0.05;
                lonceng(&mut k, t, d - t, f * n, 0.6);
            }
            k.unsur(u, l(0.0, d, 0.5, 0.18, 0.0), n * 0.8);
            k.sinus(l(0.0, d, 0.4, 0.15, 0.0), 55.0, 130.0);
            0.85
        }
        UltiPuncak(u) => {
            k.dentum(0.0, d, 1.3);
            k.unsur(u, l(0.0, d, 1.0, 0.004, 5.0), n * 0.75);
            lonceng(&mut k, 0.0, d, motif(u)[0] * 0.5 * n, 0.45);
            0.95
        }
        PeluruMusuh => {
            k.fm(l(0.0, d, 0.8, 0.004, 18.0), 620.0 * n, 0.5, 3.0);
            k.sinus(l(0.0, d, 0.5, 0.003, 25.0), 900.0 * n, 300.0);
            0.4
        }
        MusuhMati => {
            k.sinus(l(0.0, d, 0.8, 0.003, 12.0), 420.0 * n, 60.0);
            k.derau(l(0.0, d, 0.7, 0.003, 16.0), Pita, 1800.0 * n, 400.0, 1.0);
            lonceng(&mut k, 0.05, d - 0.05, 1175.0 * n, 0.3);
            0.68
        }
        Luka => {
            k.fm(l(0.0, d, 0.8, 0.003, 14.0), 150.0 * n, 1.47, 5.0);
            k.dentum(0.0, d, 0.7);
            0.8
        }
        Tumbang => {
            k.sinus(l(0.0, d, 0.7, 0.01, 3.0), 330.0 * n, 55.0);
            k.fm(l(0.0, d, 0.3, 0.02, 4.0), 165.0 * n, 1.5, 3.0);
            k.dentum(0.3, d - 0.3, 0.9);
            0.85
        }
        Peringatan => {
            for i in 0..2 {
                lonceng(&mut k, i as f32 * 0.17, 0.17, 740.0 * n, 0.8);
            }
            0.7
        }
        BosMuncul => {
            k.gong(l(0.0, d, 0.8, 0.005, 2.5), 62.0 * n);
            k.dentum(0.0, 0.4, 0.9);
            k.fm(l(0.1, d - 0.1, 0.3, 0.3, 0.0), 73.0 * n, 1.01, 5.0);
            0.95
        }
        BosKalah => {
            k.dentum(0.0, 0.5, 1.0);
            for (i, f) in [262.0, 392.0, 524.0, 786.0].into_iter().enumerate() {
                let t = i as f32 * 0.1;
                lonceng(&mut k, t, d - t, f * n, 0.55);
            }
            0.92
        }
        Lentera => {
            lonceng(&mut k, 0.0, d, 1047.0 * n, 0.6);
            lonceng(&mut k, 0.07, d - 0.07, 1568.0 * n, 0.45);
            0.55
        }
        Gerbang => {
            k.derau(l(0.0, d, 0.6, 0.15, 3.0), Pita, 300.0, 2400.0 * n, 3.0);
            k.gong(l(0.08, d - 0.08, 0.5, 0.01, 5.0), 196.0 * n);
            0.75
        }
        Peti => {
            k.derau(l(0.0, 0.07, 1.0, 0.002, 40.0), Pita, 700.0 * n, 500.0, 4.0);
            k.petik(l(0.07, d - 0.07, 0.6, 0.002, 6.0), 523.0 * n, 0.997);
            lonceng(&mut k, 0.12, d - 0.12, 1319.0 * n, 0.4);
            0.65
        }
        Hadiah | LevelNaik | MisiSelesai => {
            let deret: [f32; 4] = match b {
                Hadiah => [523.0, 675.0, 785.0, 1047.0],
                LevelNaik => [392.0, 523.0, 785.0, 1177.0],
                _ => [588.0, 785.0, 675.0, 1047.0],
            };
            for (i, f) in deret.into_iter().enumerate() {
                let t = i as f32 * 0.07;
                lonceng(&mut k, t, d - t, f * n, 0.55);
                k.petik(l(t, d - t, 0.2, 0.002, 5.0), f * 0.5 * n, 0.997);
            }
            0.75
        }
        Telur => {
            for i in 0..3 {
                k.derau(l(i as f32 * 0.06, 0.04, 0.8, 0.001, 60.0), Tinggi, 2500.0 * n, 2500.0, 2.0);
            }
            lonceng(&mut k, 0.18, d - 0.18, 1397.0 * n, 0.6);
            0.65
        }
        MisiMulai => {
            k.dentum(0.0, 0.2, 0.7);
            lonceng(&mut k, 0.05, d - 0.05, 392.0 * n, 0.7);
            0.75
        }
        Tombol => {
            k.fm(l(0.0, d, 0.8, 0.002, 80.0), 880.0 * n, 1.4, 1.0);
            0.4
        }
        Batal => {
            k.sinus(l(0.0, d, 0.8, 0.003, 30.0), 420.0 * n, 250.0 * n);
            0.4
        }
        Gong => {
            k.gong(l(0.0, d, 1.0, 0.006, 2.4), 98.0 * n);
            0.9
        }
    };
    k.selesai(puncak)
}

/// Nada dasar tiap sampel alat; pengurut mengubah laju putarnya.
pub fn dasar_alat(a: Alat) -> f32 {
    match a {
        Alat::Saron => 440.0,
        Alat::Bonang => 660.0,
        Alat::Suling => 660.0,
        Alat::Gong => 98.0,
        Alat::Dawai | Alat::Pad => 220.0,
        Alat::Dung => 95.0,
        Alat::Tak => 800.0,
    }
}

/// Satu sampel alat musik.
pub fn alat(a: Alat, laju: f32) -> Vec<f32> {
    let sr = if laju.is_finite() { laju.clamp(8_000.0, 96_000.0) } else { LAJU };
    let f = dasar_alat(a);
    let (d, puncak) = match a {
        Alat::Saron => (1.4, 0.6),
        Alat::Bonang => (0.9, 0.5),
        Alat::Suling => (3.0, 0.55),
        Alat::Gong => (4.0, 0.9),
        Alat::Dawai => (2.0, 0.6),
        Alat::Pad => (4.0, 0.5),
        Alat::Dung => (0.35, 0.8),
        Alat::Tak => (0.14, 0.55),
    };
    let mut k = Kanvas::baru(d, sr, 1000 + a as u32);
    match a {
        Alat::Saron => k.logam(l(0.0, d, 1.0, 0.003, 3.0), f, &[(1.0, 1.0, 1.0), (1.004, 0.4, 1.0), (2.76, 0.25, 2.5), (5.4, 0.1, 5.0)]),
        Alat::Bonang => k.logam(l(0.0, d, 1.0, 0.004, 4.5), f, &[(1.0, 1.0, 1.0), (1.52, 0.2, 2.0), (3.46, 0.2, 2.5)]),
        Alat::Suling => {
            let mut fasa = 0.0f32;
            k.lapis(l(0.0, d, 1.0, 0.09, 0.0), |t, _, _| {
                // Vibrato baru tumbuh setelah nada mapan, seperti tiupan sungguhan.
                let vib = 1.0 + 0.008 * (t * 1.6).min(1.0) * (TAU * 5.2 * t).sin();
                fasa = (fasa + f * vib / sr).fract();
                let p = TAU * fasa;
                p.sin() + 0.18 * (2.0 * p).sin() + 0.07 * (3.0 * p).sin()
            });
            k.derau(l(0.0, d, 0.35, 0.05, 0.0), Saring::Pita, f * 2.0, f * 2.0, 3.0);
            k.derau(l(0.0, 0.12, 0.5, 0.02, 20.0), Saring::Pita, f * 3.0, f * 2.0, 1.5);
        }
        Alat::Gong => k.gong(l(0.0, d, 1.0, 0.008, 1.0), f),
        Alat::Dawai => k.petik(l(0.0, d, 1.0, 0.004, 1.2), f, 0.998),
        Alat::Pad => {
            for (r, amp) in [(1.0, 0.6), (1.005, 0.4), (2.0, 0.18), (3.0, 0.07)] {
                k.sinus(l(0.0, d, amp, 1.2, 0.0), f * r, f * r);
            }
        }
        Alat::Dung => {
            k.sinus(l(0.0, d, 1.0, 0.003, 11.0), f * 1.7, f * 0.85);
            k.derau(l(0.0, 0.03, 0.4, 0.001, 80.0), Saring::Rendah, 600.0, 300.0, 0.8);
        }
        Alat::Tak => {
            k.derau(l(0.0, d, 1.0, 0.001, 45.0), Saring::Pita, f * 2.0, f * 1.6, 1.8);
            k.sinus(l(0.0, d, 0.4, 0.001, 50.0), f * 0.5, f * 0.4);
        }
    }
    k.selesai(puncak)
}

/// Putaran derau lembut untuk deru angin; ujungnya disambung silang.
pub fn angin(laju: f32) -> Vec<f32> {
    let sr = laju.clamp(8_000.0, 96_000.0);
    let (n, tepi) = ((sr * 2.0) as usize, (sr * 0.2) as usize);
    let (mut a, mut y) = (Acak::baru(77), 0.0f32);
    let mentah: Vec<f32> = (0..n + tepi)
        .map(|_| {
            y += 0.35 * (a.n() - y);
            (y * 1.2).clamp(-0.65, 0.65)
        })
        .collect();
    let mut hasil: Vec<f32> = mentah.iter().copied().take(n).collect();
    for (i, (x, ekor)) in hasil.iter_mut().zip(mentah.iter().skip(n)).enumerate() {
        let p = i as f32 / tepi as f32;
        *x = *x * p.sqrt() + *ekor * (1.0 - p).sqrt();
    }
    hasil
}

/// Impuls gema pendek satu kanal.
pub fn impuls(laju: f32, kanal: u32) -> Vec<f32> {
    let sr = laju.clamp(8_000.0, 96_000.0);
    let n = (sr * 1.1) as usize;
    let (mut a, mut y) = (Acak::baru(501 + kanal), 0.0f32);
    (0..n)
        .map(|i| {
            let p = i as f32 / n as f32;
            y += 0.45 * (a.n() - y);
            y * (1.0 - p).powi(3) * (i as f32 / (sr * 0.008)).min(1.0) * 0.6
        })
        .collect()
}

#[cfg(test)]
mod uji {
    use super::*;

    fn periksa(d: &[f32], nama: &str) {
        assert!(d.iter().all(|x| x.is_finite() && x.abs() <= 0.95), "{nama}");
        assert!(d.first().is_some_and(|x| x.abs() < 0.01), "{nama}");
        assert!(d.last().is_some_and(|x| x.abs() < 0.01), "{nama}");
        assert!(d.iter().any(|x| x.abs() > 0.2), "{nama} senyap");
    }

    #[test]
    fn semua_bunyi_bersih_dan_muat() {
        let mut total = 0;
        for b in semua() {
            assert!((2..=3).contains(&jumlah_varian(b)));
            for v in 0..jumlah_varian(b) {
                let d = rangkai(b, v, LAJU);
                periksa(&d, &format!("{b:?}/{v}"));
                assert!((1000..48_000).contains(&d.len()), "{b:?}");
                total += d.len();
            }
            assert_ne!(rangkai(b, 0, LAJU), rangkai(b, 1, LAJU), "{b:?}");
        }
        let detik = total as f32 / LAJU;
        assert!(detik <= 35.0, "{detik}");
        assert_eq!(semua().len(), 77);
    }

    #[test]
    fn alat_angin_dan_gema_bersih() {
        use Alat::*;
        for a in [Saron, Bonang, Suling, Gong, Dawai, Pad, Dung, Tak] {
            periksa(&alat(a, LAJU), &format!("{a:?}"));
        }
        for d in [angin(48_000.0), impuls(48_000.0, 1)] {
            assert!(d.iter().all(|x| x.is_finite() && x.abs() <= 0.95));
        }
        periksa(&rangkai(Bunyi::Gong, 9, f32::NAN), "laju rusak");
    }
}
