//! Tata letak desa. Tiap pulau memakai rumah dan susunan kampung dari budayanya sendiri.
use crate::arunika::{Arunika, DESA, TEBING, TELAGA};
use crate::{JenisRumah, Rumah, baca_tinggi};
use JenisRumah::*;
use sb_kontrak::{Acak, Halangan};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Alas rumah mengikuti titik terendah di bawahnya, supaya tidak ada yang melayang.
#[allow(clippy::too_many_arguments)]
fn taruh(tinggi: &[f32], rumah: &mut Vec<Rumah>, jenis: JenisRumah, x: f32, z: f32, hadap: f32, skala: f32, rona: f32) {
    let [lx, lz, _] = jenis.ukuran();
    let y = [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0), (0.0, 0.0)]
        .iter()
        .map(|(i, j)| baca_tinggi(tinggi, x + i * lx * skala, z + j * lz * skala))
        .fold(f32::MAX, f32::min);
    rumah.push(Rumah { x, y, z, skala, hadap, rona, jenis });
}

fn halangi(rumah: &[Rumah]) -> Vec<Halangan> {
    let mut hasil = vec![];
    for q in rumah {
        let [lx, lz, t] = q.jenis.ukuran();
        // benda lebar dan pipih memakai deretan tiang kecil, bukan satu tabung besar yang menghalangi udara kosong
        let (n, panjang, sumbu) = match q.jenis {
            // yang tipis atau rendah boleh ditembus
            Gapura | Bentar | Penjor | Umbul | Tenun | Pagar | Wayang => continue,
            Gunungan => (3, lx * 0.6, 0.0),
            Kelir => (7, lx, 0.0),
            Gadang | Lamin => (3, lx * 0.7, 0.0),
            Pinisi | Tongkonan | Alang | Bugis | Hunila | Bolon => (3, lz * 0.6, FRAC_PI_2),
            _ => (1, 0.0, 0.0),
        };
        let jari = if n == 1 { lx.max(lz) } else { lx.min(lz).max(panjang / n as f32) } * q.skala;
        let (s, c) = (q.hadap + sumbu).sin_cos();
        for i in 0..n {
            let d = if n == 1 { 0.0 } else { (i as f32 / (n - 1) as f32 * 2.0 - 1.0) * panjang * q.skala };
            hasil.push(Halangan { x: q.x + c * d, z: q.z - s * d, jari, bawah: q.y - 3.0, atas: q.y + t * q.skala });
        }
    }
    hasil
}

/// Arah mendatar dari pusat desa ke tempat pemain pertama kali tiba; muka kampung menghadap ke sana.
pub fn arah_datang(nomor: u8, (x, z): (f32, f32)) -> (f32, f32) {
    if nomor == 5 {
        // tongkonan selalu menghadap utara, jadi pemainlah yang datang menyerong supaya lengkung atapnya terlihat
        return (0.78, 0.626);
    }
    let r = x.hypot(z).max(1.0);
    (x / r, z / r)
}

struct Kampung<'a> {
    tinggi: &'a [f32],
    rumah: Vec<Rumah>,
    pusat: (f32, f32),
    putar: f32,
    r: Acak,
}

impl Kampung<'_> {
    /// Titik di peta dari letak setempat: +z ke arah pemain datang, +x ke kanannya.
    fn peta(&self, x: f32, z: f32) -> (f32, f32) {
        let (s, c) = self.putar.sin_cos();
        (self.pusat.0 + x * c + z * s, self.pusat.1 - x * s + z * c)
    }
    fn t(&mut self, jenis: JenisRumah, x: f32, z: f32, hadap: f32, skala: f32) {
        let ((px, pz), rona) = (self.peta(x, z), self.r.f());
        taruh(self.tinggi, &mut self.rumah, jenis, px, pz, hadap + self.putar, skala, rona);
    }
    /// Terbenam di pasir atau tanah sedalam `dalam`.
    fn benam(&mut self, jenis: JenisRumah, x: f32, z: f32, hadap: f32, skala: f32, dalam: f32) {
        self.t(jenis, x, z, hadap, skala);
        if let Some(r) = self.rumah.last_mut() {
            r.y -= dalam;
        }
    }
    /// Berdiri atau mengapung di permukaan laut; dilewati bila tempatnya ternyata daratan.
    fn air(&mut self, jenis: JenisRumah, x: f32, z: f32, hadap: f32, skala: f32) {
        self.t(jenis, x, z, hadap, skala);
        let laut = self.rumah.last().is_some_and(|r| baca_tinggi(self.tinggi, r.x, r.z) < -1.2);
        if !laut {
            self.rumah.pop();
        } else if let Some(r) = self.rumah.last_mut() {
            r.y = 0.0;
        }
    }
    /// Menghadap ke titik setempat (ax, az).
    fn ke(&mut self, jenis: JenisRumah, x: f32, z: f32, (ax, az): (f32, f32), skala: f32) {
        self.t(jenis, x, z, (ax - x).atan2(az - z), skala);
    }

    /// Sumba: rumah menara melingkari pelataran kubur batu; candi tua setengah tertimbun di belakangnya.
    fn gurun(&mut self) {
        for (x, z, h, s) in [(0.0, -2.0, 0.2, 1.25), (-13.0, 7.0, 0.1, 1.0), (13.0, 6.0, -0.15, 1.05), (-10.0, -14.0, 0.3, 0.9), (12.0, -13.0, -0.1, 0.95), (1.0, 14.0, 0.0, 0.8)] {
            self.t(Kubur, x, z, h, s);
        }
        for i in 0..9 {
            let a = 0.35 + i as f32 / 9.0 * TAU;
            if a.cos() < 0.9 {
                let s = if i % 2 == 0 { 1.25 } else { 1.05 };
                let j = 47.0 + (i % 3) as f32 * 3.0;
                self.ke(Uma, a.sin() * j, a.cos() * j, (0.0, 0.0), s);
            }
        }
        for i in 0..13 {
            let a = 0.1 + (i as f32 + self.r.antara(-0.12, 0.12)) / 13.0 * TAU;
            if a.cos() < 0.92 {
                let j = 82.0 + self.r.antara(-4.0, 6.0);
                self.ke(if i % 4 == 1 { Uma } else { UmaKecil }, a.sin() * j, a.cos() * j, (0.0, 0.0), 0.95);
            }
        }
        for (x, z, h) in [(-24.0, 27.0, 0.5), (24.0, 27.0, -0.5), (-9.0, 31.0, 0.15), (9.0, 31.0, -0.15), (-32.0, 6.0, 1.3), (32.0, 6.0, -1.3)] {
            self.t(Tenun, x, z, h, 1.2);
        }
        for (x, z, s, d) in [(0.0, -146.0, 1.9, 3.5), (-44.0, -140.0, 1.15, 3.0), (46.0, -138.0, 1.15, 5.5), (118.0, -62.0, 1.3, 6.0), (-124.0, -44.0, 1.2, 8.0)] {
            self.benam(Candi, x, z, 0.0, s, d);
        }
    }

    /// Bugis dan Bajo: jalan kampung menuju teluk, rumah di atas air, pinisi bersandar.
    fn segara(&mut self) {
        self.t(Bugis, 0.0, -84.0, 0.0, 1.75);
        for i in 0..6 {
            let z = -56.0 + i as f32 * 21.0;
            for s in [-1.0, 1.0] {
                let (x, k) = (s * (25.0 + self.r.antara(0.0, 3.0)), self.r.antara(1.0, 1.15));
                self.t(Bugis, x, z, -s * FRAC_PI_2, k);
            }
        }
        for (x, z) in [(-58.0, -38.0), (-60.0, 2.0), (59.0, -30.0), (61.0, 10.0), (-52.0, -84.0), (54.0, -80.0)] {
            self.t(Bugis, x, z, 0.0, 1.0);
        }
        for i in 0..4 {
            for s in [-1.0, 1.0] {
                self.t(Umbul, s * 11.5, -46.0 + i as f32 * 32.0, 0.0, 0.9);
            }
        }
        for (x, z) in [(-30.0, 122.0), (32.0, 118.0), (-34.0, 152.0), (36.0, 148.0), (-33.0, 183.0), (40.0, 180.0), (-60.0, 138.0), (64.0, 134.0), (-62.0, 172.0), (68.0, 168.0)] {
            let s = self.r.antara(0.95, 1.12);
            self.air(Bajo, x, z, if x < 0.0 { FRAC_PI_2 } else { -FRAC_PI_2 }, s);
        }
        for (x, z, h, s) in [(-4.0, 158.0, 0.25, 1.0), (14.0, 236.0, -0.5, 1.15), (-46.0, 262.0, 0.7, 1.0), (60.0, 330.0, -0.9, 1.1), (-190.0, 640.0, 1.2, 1.2), (250.0, 700.0, -2.2, 1.2), (-520.0, 120.0, 2.6, 1.15), (560.0, -160.0, -2.5, 1.2)] {
            self.air(Pinisi, x, z, h, s);
        }
    }

    /// Satu kelompok rumah berpagar: honai di ujung, dapur panjang di sisi, pintu pagar di `arah`.
    fn silimo(&mut self, cx: f32, cz: f32, arah: f32, jari: f32) {
        let n = (TAU * jari / 6.3) as usize;
        for i in 0..n {
            let a = arah + (i as f32 + 0.5) / n as f32 * TAU;
            if (a - arah).cos() < 0.96 {
                self.t(Pagar, cx + a.sin() * jari, cz + a.cos() * jari, a, TAU * jari / n as f32 / 6.2);
            }
        }
        let di = |a: f32, j: f32| (cx + (arah + a).sin() * j, cz + (arah + a).cos() * j);
        let (x, z) = di(PI, jari * 0.62);
        self.ke(Honai, x, z, (cx, cz), 1.05 + jari * 0.026);
        for a in [2.15, -2.2, -1.35] {
            let (x, z) = di(a, jari * 0.66);
            self.ke(Honai, x, z, (cx, cz), 0.85 + jari * 0.016);
        }
        let (x, z) = di(1.25, jari * 0.6);
        self.t(Hunila, x, z, arah + 0.25, 0.75 + jari * 0.016);
    }

    /// Pegunungan Papua: beberapa silimo mengitari lapangan.
    fn himawan(&mut self) {
        for (x, z, a, j) in [(0.0, -34.0, 0.0, 30.0), (-66.0, 4.0, 0.9, 23.0), (66.0, 2.0, -0.9, 23.0), (-58.0, -64.0, 0.6, 20.0), (60.0, -66.0, -0.6, 20.0), (-36.0, 58.0, 2.2, 18.0), (40.0, 60.0, -2.2, 18.0)] {
            self.silimo(x, z, a, j);
        }
        self.t(Pandang, -20.0, 22.0, 0.3, 1.25);
        self.t(Pandang, 34.0, -8.0, 0.1, 1.4);
        self.t(Pandang, -4.0, -92.0, 0.0, 1.3);
    }

    /// Nagari Minang di barat, huta Batak dua baris berhadapan di timur.
    fn geni(&mut self) {
        self.t(Gadang, -46.0, -46.0, 0.12, 1.55);
        self.t(Gadang, -92.0, -28.0, 0.5, 1.15);
        self.t(Gadang, -98.0, 22.0, 1.35, 1.05);
        self.t(Gadang, -2.0, -84.0, 0.0, 1.1);
        self.t(Gadang, -74.0, -86.0, 0.3, 1.0);
        for (x, z) in [(-66.0, -14.0), (-54.0, -11.0), (-42.0, -10.0), (-30.0, -11.0)] {
            self.t(Rangkiang, x, z, 0.1, 1.25);
        }
        for i in 0..5 {
            let x = 22.0 + i as f32 * 19.0;
            self.t(Bolon, x, -24.0, 0.0, 1.2);
            self.t(Bolon, x, 24.0, PI, 1.1);
        }
        for (x, z, h) in [(18.0, 0.0, 0.2), (60.0, 1.0, FRAC_PI_2), (98.0, 0.0, 0.0), (-40.0, 14.0, 0.1), (-24.0, 20.0, -0.2)] {
            self.t(Tenun, x, z, h, 1.2);
        }
        for (x, z) in [(-12.0, 52.0), (12.0, 52.0), (-12.0, 82.0), (12.0, 82.0)] {
            self.t(Umbul, x, z, 0.0, 1.1);
        }
    }

    /// Toraja: baris tongkonan menghadap utara, baris alang di seberangnya. Rumah panjang Dayak di barat laut.
    fn mega(&mut self) {
        for i in 0..7 {
            let (x, k) = ((i as f32 - 3.0) * 21.0, 1.0 - (i as f32 - 3.0).abs() * 0.05);
            self.t(Tongkonan, x, 14.0, PI, 1.45 * k);
        }
        for i in 0..9 {
            self.t(Alang, (i as f32 - 4.0) * 16.0, -30.0, 0.0, 1.2);
        }
        for i in 0..5 {
            self.t(Tongkonan, (i as f32 - 2.0) * 22.0 + 26.0, -70.0, PI, 1.15);
            self.t(Alang, (i as f32 - 2.0) * 18.0 + 26.0, -106.0, 0.0, 1.05);
        }
        self.t(Lamin, -118.0, -62.0, 0.85, 1.35);
        self.t(Lamin, -74.0, -112.0, 0.6, 1.0);
        for (x, z, s) in [(-98.0, -30.0, 1.5), (-84.0, -48.0, 1.25), (-70.0, -66.0, 1.5), (-112.0, -14.0, 1.25)] {
            self.t(Enggang, x, z, 0.8, s);
        }
        for (x, z) in [(-40.0, 58.0), (0.0, 62.0), (40.0, 58.0), (80.0, 50.0)] {
            self.t(Umbul, x, z, 0.0, 1.1);
        }
    }

    /// Panggung wayang raksasa; rumah yang tak dijemput dari semua pulau terdampar di depannya.
    fn arcapada(&mut self) {
        self.t(Kelir, 0.0, -44.0, 0.0, 3.0);
        self.t(Gunungan, 0.0, -30.0, 0.0, 1.55);
        for (i, x) in [17.0f32, 27.0, 38.0].into_iter().enumerate() {
            let s = 1.55 + i as f32 * 0.35;
            self.t(Wayang, x, -30.0 + i as f32 * 2.0, 0.0, s);
            self.t(Wayang, -x, -30.0 + i as f32 * 2.0, PI, s);
        }
        for (jenis, x, z, s) in [
            (Joglo, -38.0, 32.0, 1.05),
            (Uma, 42.0, 34.0, 0.95),
            (Honai, -20.0, 56.0, 1.25),
            (Honai, -31.0, 64.0, 1.1),
            (Bugis, 30.0, 70.0, 1.0),
            (Tongkonan, 78.0, 20.0, 1.1),
            (Gadang, -84.0, 18.0, 1.1),
            (Limasan, -58.0, 62.0, 1.15),
            (Bolon, 64.0, 66.0, 1.0),
            (Lumbung, -4.0, 76.0, 1.2),
            (Limasan, 94.0, 58.0, 1.1),
            (UmaKecil, -92.0, 62.0, 0.9),
            (Alang, 14.0, 44.0, 0.95),
        ] {
            self.ke(jenis, x, z, (0.0, -10.0), s);
        }
        self.t(Bentar, 0.0, 112.0, 0.0, 1.9);
        self.t(Bentar, -122.0, -70.0, 0.9, 1.4);
        self.t(Bentar, 124.0, -64.0, -0.9, 1.5);
        for (x, z) in [(-14.0, 92.0), (14.0, 92.0), (-13.0, 24.0), (13.0, 22.0)] {
            self.t(Umbul, x, z, 0.0, 1.0);
        }
    }
}

/// Desa enam pulau lain.
pub fn kampung((cx, cz, _): (f32, f32, f32), nomor: u8, tinggi: &[f32]) -> (Vec<Rumah>, Vec<Halangan>) {
    // di Langit Mega susunannya mengikuti mata angin
    let (ax, az) = if nomor == 5 { (0.0, 1.0) } else { arah_datang(nomor, (cx, cz)) };
    let mut k = Kampung { tinggi, rumah: vec![], pusat: (cx, cz), putar: ax.atan2(az), r: Acak::baru(90210 + u32::from(nomor)) };
    match nomor {
        1 => k.gurun(),
        2 => k.segara(),
        3 => k.himawan(),
        4 => k.geni(),
        5 => k.mega(),
        _ => k.arcapada(),
    }
    let halangan = halangi(&k.rumah);
    (k.rumah, halangan)
}

pub fn susun(a: &Arunika, tinggi: &[f32]) -> (Vec<Rumah>, Vec<Halangan>) {
    let mut r = Acak::baru(90210);
    let mut rumah: Vec<Rumah> = vec![];
    taruh(tinggi, &mut rumah, Pendopo, DESA.0, DESA.1, 0.0, 1.0, 0.5);

    // tiga lingkar rumah dengan celah untuk jalan
    for (jari, n, acak) in [(64.0, 11, 3.0), (96.0, 15, 6.0), (129.0, 17, 9.0)] {
        for i in 0..n {
            let an = (i as f32 + r.antara(-0.22, 0.22)) / n as f32 * TAU + jari * 0.05;
            let d = jari + r.antara(-acak, acak);
            let (x, z) = (DESA.0 + an.sin() * d, DESA.1 + an.cos() * d);
            let u = r.f();
            let (jenis, skala) = if u < 0.3 {
                (Joglo, r.antara(1.0, 1.25))
            } else if u < 0.8 {
                (Limasan, r.antara(1.05, 1.35))
            } else {
                (Lumbung, r.antara(1.1, 1.4))
            };
            let hadap = an + TAU * 0.5 + r.antara(-0.35, 0.35);
            let rona = r.f();
            let lebar = jenis.ukuran()[0].max(jenis.ukuran()[1]) * skala;
            if a.jarak_jalan(x, z) < lebar + 1.5 || rumah.iter().any(|q| (q.x - x).hypot(q.z - z) < lebar + q.jenis.ukuran()[0].max(q.jenis.ukuran()[1]) * q.skala + 1.0) {
                continue;
            }
            taruh(tinggi, &mut rumah, jenis, x, z, hadap, skala, rona);
        }
    }
    // lumbung kecil di tepi sawah, gapura di mulut jalan dan di atas tebing
    for (x, z) in [(-300.0, 470.0), (-455.0, 395.0), (-395.0, 250.0)] {
        let (h, s, q) = (r.f() * TAU, r.antara(1.0, 1.2), r.f());
        taruh(tinggi, &mut rumah, Lumbung, x, z, h, s, q);
    }
    taruh(tinggi, &mut rumah, Gapura, 21.0, 712.0, 0.18, 1.6, 0.4);
    taruh(tinggi, &mut rumah, Gapura, TEBING.0, TEBING.1, 1.2, 3.2, 0.9);
    // meru: satu di tepi telaga gunung, sekumpulan di atas tebing
    let tepi = (0..60).map(|i| 40.0 + i as f32 * 3.0).map(|r| (TELAGA.0 + 0.55f32.sin() * r, TELAGA.1 + 0.55f32.cos() * r));
    if let Some((x, z)) = tepi.into_iter().find(|&(x, z)| [(-7.0, -7.0), (7.0, 7.0), (7.0, -7.0), (-7.0, 7.0)].iter().all(|(i, j)| baca_tinggi(tinggi, x + i, z + j) > 1.6)) {
        taruh(tinggi, &mut rumah, Meru, x, z, 0.55 + PI, 1.7, 0.5);
    }
    for (x, z, h, s) in [(822.0, 18.0, 1.2, 1.7), (806.0, 74.0, 1.2, 1.3), (-520.0, 180.0, 0.6, 1.3)] {
        if baca_tinggi(tinggi, x, z) > 1.5 {
            taruh(tinggi, &mut rumah, Meru, x, z, h, s, 0.5);
        }
    }
    // penjor merunduk ke jalan utama, umbul-umbul mengapit pendopo
    for i in 0..9 {
        let t = i as f32 / 8.0;
        let (x, z) = (36.0 - 26.0 * t, 622.0 + 135.0 * t);
        for s in [-1.0f32, 1.0] {
            let (px, pz) = (x + s * 8.0, z + s * 1.5);
            if rumah.iter().all(|q| (q.x - px).hypot(q.z - pz) > q.jenis.ukuran()[0].max(q.jenis.ukuran()[1]) * q.skala + 1.5) {
                taruh(tinggi, &mut rumah, Penjor, px, pz, if s < 0.0 { 0.18 } else { PI + 0.18 }, 1.15, t);
            }
        }
    }
    for (x, z) in [(-15.0, 16.0), (15.0, 16.0), (-15.0, -16.0), (15.0, -16.0), (-24.0, 0.0), (24.0, 0.0)] {
        taruh(tinggi, &mut rumah, Umbul, DESA.0 + x, DESA.1 + z, 0.0, 1.05, 0.5);
    }

    let halangan = halangi(&rumah);
    (rumah, halangan)
}
