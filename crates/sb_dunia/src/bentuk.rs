//! Bentuk alam tiap pulau. Arunika punya berkasnya sendiri; enam lainnya di sini.
//! Arti `Contoh` di luar Arunika: `sawah` tanda khusus (es, lahar, retakan), `karst` batu menara
//! atau oasis, `gunung` tanah tinggi, `sungai` alur (ngarai, sungai lahar, jurang).
use crate::arunika::{Arunika, Contoh, DESA};
use sb_kontrak::hitung::{campur, halus};
use sb_kontrak::{Derau, hash2};

/// Pusat desa (x, z, tinggi) tiap pulau.
const PUSAT: [(f32, f32, f32); 7] =
    [DESA, (-150.0, 650.0, 14.0), (0.0, 620.0, 9.0), (-420.0, 800.0, 24.0), (-550.0, 780.0, 16.0), (0.0, 420.0, 150.0), (-650.0, 560.0, 70.0)];
/// Arena bos (x, z, tinggi). Arunika dicari sendiri karena alamnya tidak boleh diubah.
const ARENA_BOS: [Option<(f32, f32, f32)>; 7] = [
    None,
    Some((250.0, -850.0, 40.0)),
    Some((0.0, -750.0, -18.0)),
    Some((220.0, -200.0, 8.0)),
    Some((650.0, 520.0, 22.0)),
    Some((0.0, -820.0, 230.0)),
    Some((560.0, -520.0, 95.0)),
];
/// Kawah: (x, z, tinggi kerucut, jari kaki, jari kaldera).
pub(crate) const KAWAH: [(f32, f32, f32, f32, f32); 4] =
    [(0.0, -450.0, 620.0, 1000.0, 180.0), (-950.0, 100.0, 270.0, 420.0, 90.0), (900.0, -550.0, 310.0, 460.0, 100.0), (150.0, 1100.0, 190.0, 330.0, 70.0)];
/// Dataran melayang: (x, z, jari, tinggi).
const MEJA: [(f32, f32, f32, f32); 11] = [
    (0.0, 420.0, 330.0, 150.0),
    (0.0, -820.0, 300.0, 230.0),
    (-760.0, -250.0, 250.0, 190.0),
    (780.0, -150.0, 270.0, 120.0),
    (-900.0, 650.0, 200.0, 100.0),
    (820.0, 750.0, 230.0, 180.0),
    (60.0, 1250.0, 190.0, 90.0),
    (-450.0, -1250.0, 170.0, 290.0),
    (700.0, -1100.0, 180.0, 160.0),
    (-1350.0, 100.0, 160.0, 140.0),
    (1350.0, 250.0, 150.0, 200.0),
];

pub(crate) enum Bentuk {
    Arunika(Arunika),
    Lain(Alam),
}

pub(crate) struct Alam {
    pub derau: Derau,
    pub nomor: u8,
    lahar: Vec<Vec<(f32, f32)>>,
}

impl Bentuk {
    pub fn baru(nomor: u8, benih: u32) -> Self {
        if nomor == 0 {
            return Self::Arunika(Arunika::baru(benih));
        }
        let derau = Derau::baru(benih.wrapping_add(u32::from(nomor) * 977));
        let mut lahar = vec![];
        if nomor == 4 {
            // sungai lahar turun dari bibir kawah utama sampai ke laut, berkelok
            for (k, sudut) in [0.5f32, 1.9, 3.3, 4.6, 5.6].into_iter().enumerate() {
                let (cx, cz, ..) = KAWAH[0];
                lahar.push(
                    (0..=18)
                        .map(|i| {
                            let r = 170.0 + i as f32 * 85.0;
                            let a = sudut + derau.d2(i as f32 * 0.23 + k as f32 * 7.3, 0.5) * 0.45;
                            (cx + a.cos() * r, cz + a.sin() * r)
                        })
                        .collect(),
                );
            }
        }
        Self::Lain(Alam { derau, nomor, lahar })
    }

    pub fn derau(&self) -> &Derau {
        match self {
            Self::Arunika(a) => &a.derau,
            Self::Lain(a) => &a.derau,
        }
    }

    pub fn desa(&self) -> (f32, f32, f32) {
        PUSAT[match self {
            Self::Arunika(_) => 0,
            Self::Lain(a) => usize::from(a.nomor.min(6)),
        }]
    }

    pub fn arena_bos(&self) -> Option<(f32, f32)> {
        match self {
            Self::Arunika(_) => None,
            Self::Lain(a) => ARENA_BOS[usize::from(a.nomor.min(6))].map(|p| (p.0, p.1)),
        }
    }

    pub fn contoh(&self, x: f32, z: f32) -> Contoh {
        match self {
            Self::Arunika(a) => a.contoh(x, z),
            Self::Lain(a) => a.contoh(x, z),
        }
    }
}

impl Alam {
    fn contoh(&self, x: f32, z: f32) -> Contoh {
        let mut c = Contoh::default();
        let n = usize::from(self.nomor.min(6));
        let mut h = match self.nomor {
            1 => self.gurun(x, z, &mut c),
            2 => self.segara(x, z, &mut c),
            3 => self.himawan(x, z, &mut c),
            4 => self.geni(x, z, &mut c),
            5 => self.mega(x, z),
            _ => self.arcapada(x, z, &mut c),
        };
        // tempat yang harus rata: desa dan arena bos
        let mut ratakan = |(px, pz, y): (f32, f32, f32), dalam: f32, luar: f32| {
            let r = (x - px).hypot(z - pz);
            if r < luar {
                let v = halus(luar, dalam, r);
                h = campur(h, y + if y > 0.0 { self.derau.d2(x / 70.0, z / 70.0) * 0.6 } else { 0.0 }, v);
                if v > 0.5 {
                    c.sungai = 0.0;
                    c.karst = 0.0;
                    if self.nomor == 4 || self.nomor == 6 {
                        c.sawah = 0.0;
                    }
                }
            }
        };
        let tebing = self.nomor == 5;
        ratakan(PUSAT[n], if tebing { 260.0 } else { 160.0 }, if tebing { 310.0 } else { 330.0 });
        if let Some(p) = ARENA_BOS[n] {
            match self.nomor {
                2 => ratakan(p, 230.0, 400.0),
                3 => {}
                5 => ratakan(p, 240.0, 290.0),
                _ => ratakan(p, 150.0, 270.0),
            }
        }
        if self.nomor == 2 {
            // teluk pelabuhan: dari tepi kampung ke laut lepas di selatan, tempat rumah panggung dan pinisi
            let (px, pz, _) = PUSAT[2];
            let maju = ((z - pz - 150.0) / 420.0).clamp(0.0, 1.0);
            let e = (x - px - 30.0 * maju).hypot(z - pz - 150.0 - 420.0 * maju) + self.derau.d2(x / 60.0, z / 60.0) * 9.0;
            let lebar = 78.0 + 60.0 * maju;
            h = campur(h, h.min(-4.6), halus(lebar + 26.0, lebar - 6.0, e));
        }
        c.h = campur(-36.0, h, halus(2010.0, 1880.0, x.abs().max(z.abs())));
        c
    }

    /// Porsi daratan: 1 di tengah, 0 di luar `jari`, tepinya bergerigi.
    fn pantai(&self, x: f32, z: f32, jari: f32) -> f32 {
        let d = &self.derau;
        let goyang = d.d2(x / 520.0 + 11.0, z / 520.0) * 190.0 + d.d2(x / 150.0, z / 150.0 + 5.0) * 45.0;
        halus(jari + 200.0, jari - 120.0, x.hypot(z) + goyang)
    }

    fn gurun(&self, x: f32, z: f32, c: &mut Contoh) -> f32 {
        let d = &self.derau;
        let darat = self.pantai(x, z, 1620.0);
        if darat <= 0.0 {
            return -30.0;
        }
        // gumuk: punggung tajam memanjang, dibengkokkan angin
        let bengkok = d.d2(x / 330.0, z / 330.0) * 1.4;
        let g = 1.0 - d.d2((x + z * 0.5) / 190.0 + bengkok, (z - x * 0.5) / 520.0).abs() * 1.6;
        let mut h = 9.0 + g.max(0.0).powi(2) * 24.0 + d.fbm(x / 410.0, z / 410.0, 3) * 14.0;

        // dataran batu yang dibelah ngarai berliku
        let meja = halus(-0.02, 0.16, d.d2(x / 760.0 + 3.0, z / 760.0 + 8.0) + d.d2(x / 210.0, z / 210.0) * 0.12);
        if meja > 0.0 {
            let q = (74.0 + d.fbm(x / 240.0, z / 240.0 + 4.0, 3) * 34.0) / 16.0;
            h = campur(h, (q.floor() + halus(0.6, 0.95, q - q.floor())) * 16.0, meja);
            c.gunung = meja;
        }
        let liku = (d.d2(x / 560.0 + 17.0, z / 560.0) + d.d2(x / 170.0, z / 170.0 + 2.0) * 0.28).abs();
        let ngarai = halus(0.13, 0.065, liku);
        h = campur(h, 4.0 + d.d2(x / 60.0, z / 60.0) * 1.5, ngarai);
        c.sungai = ngarai;

        // mesa berlapis berpuncak datar
        const PETAK: f32 = 360.0;
        let (gx, gz) = ((x / PETAK).floor() as i32, (z / PETAK).floor() as i32);
        for j in -1..=1 {
            for i in -1..=1 {
                let (px, pz) = (gx + i, gz + j);
                if hash2(px * 5 + 3, pz * 11) > 0.34 {
                    continue;
                }
                let cx = (px as f32 + 0.25 + 0.5 * hash2(px, pz + 31)) * PETAK;
                let cz = (pz as f32 + 0.25 + 0.5 * hash2(px + 43, pz)) * PETAK;
                let jari = 45.0 + 65.0 * hash2(px + 2, pz + 8);
                let e = (x - cx).hypot(z - cz) + d.d2(x / 34.0, z / 34.0) * 13.0;
                if e < jari + 40.0 {
                    let puncak = 75.0 + 130.0 * hash2(px + 9, pz + 4);
                    let kaki = halus(jari + 38.0, jari - 8.0, e);
                    let q = kaki * 4.0;
                    let lapis = (q.floor() + halus(0.55, 0.95, q - q.floor())) * 0.25;
                    h = h.max(campur(h, puncak, lapis));
                    c.gunung = c.gunung.max(kaki);
                }
            }
        }
        // oasis dekat desa
        let o = (x + 420.0).hypot(z - 560.0) + d.d2(x / 40.0, z / 40.0) * 14.0;
        h = campur(h, 5.0, halus(190.0, 100.0, o));
        h = campur(h, -5.0, halus(80.0, 55.0, o));
        c.karst = halus(170.0, 110.0, o);
        campur(-30.0, h, darat)
    }

    fn segara(&self, x: f32, z: f32, c: &mut Contoh) -> f32 {
        let d = &self.derau;
        let mut h = -7.0 + d.d2(x / 210.0, z / 210.0) * 6.0 - halus(0.15, 0.55, d.d2(x / 560.0 + 9.0, z / 560.0)) * 26.0;
        // atol: cincin pasir mengelilingi laguna
        const ATOL: [(f32, f32, f32); 7] =
            [(-800.0, -300.0, 290.0), (850.0, 200.0, 330.0), (-650.0, 1050.0, 210.0), (700.0, -900.0, 240.0), (200.0, 80.0, 180.0), (-1350.0, 400.0, 190.0), (400.0, 1350.0, 170.0)];
        for (cx, cz, r) in ATOL {
            let e = (x - cx).hypot(z - cz) + d.d2(x / 90.0, z / 90.0) * 30.0;
            if e < r + 90.0 {
                h = campur(h, -3.0, halus(r + 40.0, r - 40.0, e));
                let celah = halus(0.25, 0.5, d.d2(x / 130.0 + cx, z / 130.0).abs());
                h = campur(h, 5.5 + d.d2(x / 45.0, z / 45.0) * 2.0, halus(75.0, 30.0, (e - r).abs()) * (1.0 - celah));
            }
        }
        // gugusan karst menara
        let gugus = d.d2(x / 620.0 + 2.0, z / 620.0 + 6.0);
        const PETAK: f32 = 140.0;
        let (gx, gz) = ((x / PETAK).floor() as i32, (z / PETAK).floor() as i32);
        for j in -1..=1 {
            for i in -1..=1 {
                let (px, pz) = (gx + i, gz + j);
                if hash2(px * 3 + 1, pz * 7) > 0.16 + halus(-0.05, 0.35, gugus) * 0.55 {
                    continue;
                }
                let cx = (px as f32 + 0.2 + 0.6 * hash2(px, pz + 91)) * PETAK;
                let cz = (pz as f32 + 0.2 + 0.6 * hash2(px + 57, pz)) * PETAK;
                let jari = 22.0 + 40.0 * hash2(px + 5, pz + 5);
                let e = (x - cx).hypot(z - cz) + d.d2(x / 19.0, z / 19.0) * 9.0;
                let v = halus(jari, jari * 0.6, e);
                if v > 0.0 {
                    let puncak = 26.0 + 165.0 * hash2(px + 9, pz + 2).powi(2);
                    let t = puncak + d.d2(x / 14.0, z / 14.0) * 8.0 - 22.0 * (e / jari).powi(2);
                    h = h.max(campur(h, t, v));
                    c.karst = c.karst.max(v);
                }
            }
        }
        // pulau induk
        let r = (x - 40.0).hypot(z - 700.0) + d.d2(x / 190.0, z / 190.0) * 90.0;
        if r < 520.0 {
            let bukit = 7.0 + (d.fbm(x / 230.0, z / 230.0, 4) + 0.15).max(0.0) * 90.0 * halus(180.0, 300.0, (x).hypot(z - 620.0));
            h = campur(h, bukit, halus(500.0, 340.0, r));
        }
        h
    }

    fn himawan(&self, x: f32, z: f32, c: &mut Contoh) -> f32 {
        let d = &self.derau;
        let darat = self.pantai(x, z, 1600.0);
        if darat <= 0.0 {
            return -32.0;
        }
        let p = d.punggung(x / 620.0 + 4.0, z / 620.0, 4).clamp(0.0, 1.2);
        let massa = halus(-0.35, 0.3, d.d2(x / 900.0, z / 900.0 + 3.0));
        let mut h = 16.0 + d.fbm(x / 330.0, z / 330.0, 3) * 22.0 + p * p * p * (170.0 + 330.0 * massa);
        c.gunung = halus(110.0, 260.0, h);
        // gletser berceleh di sekeliling danau
        let danau = (x - 220.0).hypot((z + 200.0) * 1.15) + d.d2(x / 150.0, z / 150.0) * 60.0;
        h = campur(h, 46.0 + d.d2(x / 90.0, z / 90.0) * 4.0, halus(720.0, 520.0, danau));
        let celah = halus(0.075, 0.025, d.d2(x / 150.0 + 30.0, z / 95.0).abs()) * halus(650.0, 540.0, danau) * halus(390.0, 430.0, danau);
        h -= celah * 34.0;
        c.sungai = celah;
        let beku = halus(400.0, 360.0, danau);
        h = campur(h, 8.0, beku);
        c.sawah = beku.max(celah);
        campur(-32.0, h, darat)
    }

    fn geni(&self, x: f32, z: f32, c: &mut Contoh) -> f32 {
        let d = &self.derau;
        let darat = self.pantai(x, z, 1600.0);
        if darat <= 0.0 {
            return -34.0;
        }
        let kasar = d.d2(x / 75.0, z / 75.0);
        let mut h = 13.0 + d.fbm(x / 300.0 + 1.0, z / 300.0, 4) * 30.0 + kasar * 2.5;
        let mut danau = 0.0f32;
        for (i, (cx, cz, tinggi, kaki, mulut)) in KAWAH.into_iter().enumerate() {
            let (gx, gz) = (x - cx, z - cz);
            let r = gx.hypot(gz) + kasar * 9.0;
            if r >= kaki {
                continue;
            }
            let a = gz.atan2(gx);
            let alur = d.d2(a.cos() * 3.1 + i as f32 * 5.0 + r / 500.0, a.sin() * 3.1).abs();
            let t = ((kaki - r) / (kaki - mulut)).clamp(0.0, 1.0);
            let mut g = tinggi * t.powf(1.7) - (0.3 - alur) * 70.0 * t * (1.0 - t) * 2.0;
            let dasar = tinggi - mulut * 0.55;
            if r < mulut {
                g = campur(dasar, tinggi, halus(mulut * 0.55, mulut, r));
                danau = danau.max(halus(mulut * 0.66, mulut * 0.56, r));
            }
            if g + 13.0 > h {
                h = g + 13.0;
                c.gunung = t;
            }
        }
        let mut dekat = 99.0f32;
        let (wx, wz) = (x + kasar * 14.0, z - kasar * 14.0);
        for jalur in &self.lahar {
            for w in jalur.windows(2) {
                let ((ax, az), (bx, bz)) = (w[0], w[1]);
                // lompati ruas yang pasti jauh
                if (wx - ax).abs() > 130.0 || (wz - az).abs() > 130.0 {
                    continue;
                }
                let (ux, uz) = (bx - ax, bz - az);
                let t = (((wx - ax) * ux + (wz - az) * uz) / (ux * ux + uz * uz)).clamp(0.0, 1.0);
                dekat = dekat.min((wx - ax - ux * t).hypot(wz - az - uz * t));
            }
        }
        let alir = halus(24.0, 11.0, dekat);
        h -= alir * 7.0;
        c.sungai = alir;
        c.sawah = halus(20.0, 9.0, dekat).max(danau) * halus(1.5, 4.0, h);
        campur(-34.0, h, darat)
    }

    fn mega(&self, x: f32, z: f32) -> f32 {
        let d = &self.derau;
        let tepi = d.d2(x / 75.0, z / 75.0) * 22.0 + d.d2(x / 24.0, z / 24.0) * 7.0;
        let mut h = -28.0 + d.d2(x / 300.0, z / 300.0) * 5.0;
        for (cx, cz, r, t) in MEJA {
            let e = (x - cx).hypot(z - cz) + tepi;
            if e < r + 45.0 {
                let atas = t + d.fbm(x / 130.0, z / 130.0, 3) * 16.0;
                h = h.max(campur(h, atas, halus(r + 34.0, r - 6.0, e)));
            }
        }
        // pilar runcing menjulang dari awan
        const PETAK: f32 = 210.0;
        let (gx, gz) = ((x / PETAK).floor() as i32, (z / PETAK).floor() as i32);
        for j in -1..=1 {
            for i in -1..=1 {
                let (px, pz) = (gx + i, gz + j);
                if hash2(px * 7 + 2, pz * 5) > 0.42 {
                    continue;
                }
                let cx = (px as f32 + 0.2 + 0.6 * hash2(px, pz + 17)) * PETAK;
                let cz = (pz as f32 + 0.2 + 0.6 * hash2(px + 29, pz)) * PETAK;
                if cx.hypot(cz) > 1750.0 {
                    continue;
                }
                let jari = 26.0 + 44.0 * hash2(px + 3, pz + 6);
                let e = (x - cx).hypot(z - cz) + tepi * 0.5;
                if e < jari {
                    let puncak = 190.0 + 390.0 * hash2(px + 11, pz + 1).powf(1.3);
                    h = h.max(campur(-20.0, puncak, (1.0 - (e / jari).max(0.0)).powf(0.55)));
                }
            }
        }
        h
    }

    fn arcapada(&self, x: f32, z: f32, c: &mut Contoh) -> f32 {
        let d = &self.derau;
        let darat = self.pantai(x, z, 1560.0);
        if darat <= 0.0 {
            return -36.0;
        }
        let (wx, wz) = (x + d.d2(x / 120.0, z / 120.0) * 34.0, z + d.d2(x / 120.0 + 8.0, z / 120.0) * 34.0);
        // bongkah patah: tiap petak miring ini terangkat setinggi sendiri
        let (bx, bz) = (((wx + wz * 0.35) / 330.0).floor() as i32, ((wz - wx * 0.35) / 330.0).floor() as i32);
        let mut h = 46.0 + (hash2(bx, bz) * 4.0).floor() * 26.0 + d.fbm(x / 260.0, z / 260.0, 4) * 38.0;
        h += d.punggung(x / 290.0, z / 290.0 + 7.0, 3).powi(3) * 120.0;
        let utama = (wx * 0.8 + wz * 0.6 + d.d2(x / 430.0, z / 430.0) * 260.0).abs();
        let cabang = d.d2(wx / 520.0 + 40.0, wz / 520.0).abs();
        let jurang = halus(120.0, 70.0, utama).max(halus(0.075, 0.035, cabang));
        h = campur(h, -30.0, jurang);
        c.sungai = jurang;
        let retak = d.d2(wx / 105.0 + 3.0, wz / 105.0).abs();
        c.sawah = halus(0.055, 0.008, retak) * halus(-0.1, 0.25, d.d2(x / 370.0, z / 370.0 + 12.0)) * (1.0 - jurang) * halus(3.0, 8.0, h);
        campur(-36.0, h, darat)
    }
}
