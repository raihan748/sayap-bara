//! Pulau 1, Arunika: lembah sawah, desa di tepi sungai, gunung di utara, karst di laut.
use sb_kontrak::hitung::{campur, halus};
use sb_kontrak::{Derau, hash2};

pub const DESA: (f32, f32, f32) = (40.0, 560.0, 11.0);
pub const SAWAH: (f32, f32, f32) = (-640.0, 330.0, 470.0);
pub const GUNUNG: (f32, f32) = (-90.0, -930.0);
pub const TEBING: (f32, f32, f32) = (790.0, 40.0, 158.0);
pub const TELAGA: (f32, f32) = (138.0, -430.0);
/// Tinggi satu undakan sawah.
pub const UNDAK: f32 = 4.0;

/// Satu titik pulau: tinggi beserta porsi tiap ciri alam, 0..1.
#[derive(Clone, Copy, Debug, Default)]
pub struct Contoh {
    pub h: f32,
    pub sawah: f32,
    pub karst: f32,
    pub gunung: f32,
    pub sungai: f32,
}

pub struct Arunika {
    pub derau: Derau,
}

impl Arunika {
    pub fn baru(benih: u32) -> Self {
        Self { derau: Derau::baru(benih) }
    }

    pub fn sungai_x(z: f32) -> f32 {
        300.0 + 130.0 * (z / 300.0).sin() + 42.0 * (z / 113.0 + 1.0).sin()
    }

    pub fn jarak_desa(x: f32, z: f32) -> f32 {
        (x - DESA.0).hypot(z - DESA.1)
    }

    /// Jarak ke jalan setapak terdekat.
    pub fn jarak_jalan(&self, x: f32, z: f32) -> f32 {
        // semua jalan ada di dalam kotak ini
        if !(-470.0..310.0).contains(&x) || !(-390.0..1250.0).contains(&z) {
            return 99.0;
        }
        const JALAN: [&[(f32, f32)]; 4] = [
            // desa ke dermaga selatan
            &[(40.0, 605.0), (10.0, 760.0), (60.0, 900.0), (20.0, 1040.0), (70.0, 1190.0)],
            // desa ke sawah
            &[(-5.0, 560.0), (-120.0, 540.0), (-230.0, 470.0), (-330.0, 430.0), (-420.0, 340.0)],
            // desa ke telaga dan kaki gunung
            &[(40.0, 515.0), (70.0, 380.0), (20.0, 220.0), (60.0, 40.0), (0.0, -160.0), (30.0, -330.0)],
            // desa ke tepi sungai
            &[(85.0, 560.0), (170.0, 590.0), (250.0, 570.0)],
        ];
        let g = self.derau.d2(x / 45.0, z / 45.0) * 7.0;
        let (x, z) = (x + g, z - g);
        let mut d = (Self::jarak_desa(x, z) - 44.0).abs();
        for j in JALAN {
            for w in j.windows(2) {
                let ((ax, az), (bx, bz)) = (w[0], w[1]);
                let (ux, uz) = (bx - ax, bz - az);
                let t = (((x - ax) * ux + (z - az) * uz) / (ux * ux + uz * uz)).clamp(0.0, 1.0);
                d = d.min((x - ax - ux * t).hypot(z - az - uz * t));
            }
        }
        d
    }

    fn darat(&self, x: f32, z: f32, c: &mut Contoh) -> f32 {
        let d = &self.derau;
        let bukit = 17.0
            + 125.0 * (d.fbm(x / 640.0 + 3.0, z / 640.0, 5) + 0.22).max(0.0)
            + 150.0 * halus(480.0, 1150.0, x.abs()) * (0.38 + d.d2(x / 430.0, z / 430.0)).max(0.0);
        let nn = d.d2(x / 95.0, z / 95.0);
        let dr = if z > -390.0 { (x - Self::sungai_x(z)).abs() } else { (x - Self::sungai_x(-390.0)).hypot(z + 390.0) };
        // makin dekat pantai makin landai, kecuali di beberapa tanjung
        let pesisir = halus(1290.0, 820.0, x.hypot(z + 40.0) + d.d2(x / 540.0 + 11.0, z / 540.0) * 170.0);
        let tanjung = halus(-0.05, 0.75, d.d2(x / 420.0 + 21.0, z / 420.0 + 3.0) + nn * 0.12);
        let bukit = campur(6.5 + nn * 2.0, bukit, pesisir.max(tanjung));
        let mut h = campur(8.5 + nn * 2.2, bukit, halus(110.0, 430.0, dr + nn * 60.0));

        // gunung keramat: kerucut dengan punggung-punggung terkikis
        let (gx, gz) = (x - GUNUNG.0, z - GUNUNG.1);
        let r = gx.hypot(gz);
        if r < 1250.0 {
            let n = d.d2(x / 140.0, z / 140.0);
            let n2 = d.d2(x / 300.0 + 5.0, z / 300.0);
            // arah alur dibelokkan supaya punggungnya berkelok dan bercabang, bukan jari-jari roda
            let a = gz.atan2(gx) + n2 * 0.2 + n * 0.05;
            let alur = d.d2(a.cos() * 2.3 + 9.0 + r / 640.0, a.sin() * 2.3 + r / 640.0).abs();
            let alur2 = d.d2(a.cos() * 5.2 + 3.0 + r / 210.0, a.sin() * 5.2 - r / 260.0).abs();
            let badan = (700.0 * (-((r * r + 2600.0).sqrt() + n * 34.0 + n2 * 46.0) / 315.0).exp() - 24.0).max(0.0);
            let lereng = halus(60.0, 300.0, r) * halus(1050.0, 420.0, r);
            let rinci = halus(20.0, 160.0, r) * halus(1050.0, 500.0, r);
            let g = badan - ((0.40 - alur) * 150.0 + (0.3 - alur2) * 60.0) * lereng + d.kikis(x / 170.0, z / 170.0, 5) * 92.0 * rinci;
            c.gunung = halus(760.0, 380.0, r + n * 60.0);
            h = h.max(campur(h, g + 14.0, halus(900.0, 620.0, r)));
        }

        // lereng sawah berundak
        let sd = (x - SAWAH.0).hypot((z - SAWAH.1) * 1.15) + nn * 55.0;
        c.sawah = halus(SAWAH.2, SAWAH.2 - 55.0, sd) * halus(80.0, 140.0, dr) * (1.0 - c.gunung);
        if c.sawah > 0.0 {
            let mentah = h.min(60.0) + 88.0 * halus(SAWAH.2 - 20.0, 40.0, sd) + d.d2(x / 210.0 + 2.0, z / 210.0) * 14.0;
            let q = mentah / UNDAK;
            let f = q - q.floor();
            h = campur(h, (q.floor() + halus(0.70, 1.0, f)) * UNDAK, c.sawah);
        }

        // tebing batu di timur, tempat gapura tua
        let td = (x - TEBING.0).hypot(z - TEBING.1) + d.d2(x / 46.0, z / 46.0) * 20.0;
        h = campur(h, TEBING.2 + d.d2(x / 36.0, z / 36.0) * 1.5, halus(182.0, 118.0, td));

        // telaga di kaki gunung
        let tl = (x - TELAGA.0).hypot(z - TELAGA.1) + nn * 20.0;
        h = campur(h, 7.0 + nn * 2.0, halus(230.0, 120.0, tl));
        h = campur(h, -6.0, halus(112.0, 84.0, tl));

        let vd = Self::jarak_desa(x, z);
        h = campur(h, DESA.2 + d.d2(x / 70.0, z / 70.0) * 0.7, halus(390.0, 150.0, vd + nn * 40.0));
        if z > -390.0 {
            c.sungai = halus(48.0, 16.0, dr + nn * 5.0);
            h = campur(h, -5.5, c.sungai);
        }
        h
    }

    pub fn contoh(&self, x: f32, z: f32) -> Contoh {
        let d = &self.derau;
        let mut c = Contoh::default();
        let r = x.hypot(z + 40.0);
        let goyang = d.d2(x / 540.0 + 11.0, z / 540.0) * 170.0 + d.d2(x / 170.0, z / 170.0 + 5.0) * 55.0;
        let darat = halus(1640.0, 1290.0, r + goyang);
        let mut h = -36.0 + d.d2(x / 260.0, z / 260.0) * 7.0;
        if darat > 0.0 {
            h = campur(h, self.darat(x, z, &mut c), darat);
        }
        // menara karst di laut
        let tepi = halus(2010.0, 1900.0, x.abs().max(z.abs()));
        if darat < 0.42 && tepi > 0.0 {
            const PETAK: f32 = 172.0;
            let (gx, gz) = ((x / PETAK).floor() as i32, (z / PETAK).floor() as i32);
            let mut k = 0.0f32;
            for j in -1..=1 {
                for i in -1..=1 {
                    let (px, pz) = (gx + i, gz + j);
                    if hash2(px * 3 + 1, pz * 7) > 0.24 {
                        continue;
                    }
                    let cx = (px as f32 + 0.2 + 0.6 * hash2(px, pz + 91)) * PETAK;
                    let cz = (pz as f32 + 0.2 + 0.6 * hash2(px + 57, pz)) * PETAK;
                    let jari = 24.0 + 34.0 * hash2(px + 5, pz + 5);
                    let puncak = 36.0 + 130.0 * hash2(px + 9, pz + 2).powf(1.4);
                    let e = (x - cx).hypot(z - cz) + d.d2(x / 19.0, z / 19.0) * 9.0 + d.d2(x / 7.0, z / 7.0) * 2.5;
                    let v = halus(jari, jari * 0.62, e);
                    if v > 0.0 {
                        let hh = campur(h, puncak + d.d2(x / 14.0, z / 14.0) * 8.0 - 16.0 * (e / jari).powi(2), v);
                        if hh > h {
                            h = hh;
                            k = k.max(v);
                        }
                    }
                }
            }
            c.karst = k * (1.0 - darat);
            h = campur(-36.0, h, tepi);
        }
        c.h = h;
        c
    }
}
