//! Warna sepanjang hari. Langit ditulis sebagai warna layar, cahaya sebagai warna linear.
use glam::Vec3;
use sb_kontrak::hitung::{campur, halus};
use sb_kontrak::matahari::{arah_bulan, arah_matahari};

#[derive(Clone, Copy, Debug)]
pub struct Suasana {
    pub atas: Vec3,
    pub cakrawala: Vec3,
    pub pijar: Vec3,
    pub cahaya: Vec3,
    pub amb_atas: Vec3,
    pub amb_bawah: Vec3,
    /// Kabut yang mengendap di lembah.
    pub lembah: f32,
    pub malam: f32,
    pub arah: Vec3,
    pub matahari: Vec3,
    pub bulan: Vec3,
    /// Porsi sejak terbit (pagi) atau sampai terbenam (sore), 0..1.
    pub porsi: f32,
    pub sore: bool,
}

/// jam, langit atas, cakrawala, pijar, cahaya, kuatnya, ambien langit, ambien tanah, kuatnya, kabut lembah
type Kunci = (f32, u32, u32, u32, u32, f32, u32, u32, f32, f32);
const KUNCI: [Kunci; 11] = [
    (0.00, 0x0c1a3e, 0x2a4075, 0x31508a, 0x9db8ff, 0.95, 0x4a62a4, 0x1a2240, 0.80, 0.0007),
    (0.21, 0x18244f, 0x55507f, 0x8a4a5c, 0x9db8ff, 0.55, 0x4a568e, 0x20223a, 0.72, 0.0022),
    (0.265, 0x46699f, 0xffb98e, 0xff8a48, 0xffa468, 1.9, 0x8f9ecf, 0x5b4436, 0.72, 0.0036),
    (0.31, 0x3f82c4, 0xf6d9b4, 0xffbf78, 0xffd09a, 2.7, 0xa2c0e8, 0x6c5a42, 0.80, 0.0015),
    (0.37, 0x2f7ecb, 0xd3e8ee, 0xffdfa8, 0xffe6c4, 2.9, 0xaad0f2, 0x6e6446, 0.88, 0.0003),
    (0.50, 0x1f74c9, 0xbfe2f0, 0xfff0cc, 0xfff4e2, 3.0, 0xb2d8f6, 0x77704f, 0.92, 0.0),
    (0.64, 0x347dc6, 0xe3e4d6, 0xffd592, 0xffe0b4, 2.9, 0xa8cbea, 0x6f6044, 0.88, 0.0002),
    (0.70, 0x4a71b4, 0xffcf9a, 0xff9c50, 0xffbe7c, 2.5, 0x9aa8d8, 0x6a4c3a, 0.78, 0.0008),
    (0.742, 0x4a5596, 0xff9d78, 0xff6a3c, 0xff8a54, 1.6, 0x8583bc, 0x553834, 0.72, 0.0026),
    (0.79, 0x1d2656, 0x54477c, 0x93465c, 0x9db8ff, 0.55, 0x4e5692, 0x20203a, 0.72, 0.0018),
    (1.00, 0x0c1a3e, 0x2a4075, 0x31508a, 0x9db8ff, 0.95, 0x4a62a4, 0x1a2240, 0.80, 0.0007),
];

fn layar(h: u32) -> Vec3 {
    Vec3::new((h >> 16 & 255) as f32, (h >> 8 & 255) as f32, (h & 255) as f32) / 255.0
}

pub fn linear(h: u32) -> Vec3 {
    layar(h).map(|v| v.powf(2.2))
}

impl Suasana {
    /// `jam` 0..1, nilai di luar itu dibungkus.
    pub fn pada(jam: f32, pulau: u8) -> Self {
        let jam = if jam.is_finite() { jam.rem_euclid(1.0) } else { 0.4 };
        // Arcapada: malam abadi
        let jam = if pulau == 6 { 0.0 } else { jam };
        let i = KUNCI.iter().rposition(|k| k.0 <= jam).unwrap_or(0).min(KUNCI.len() - 2);
        let (a, b) = (&KUNCI[i], &KUNCI[i + 1]);
        let t = halus(0.0, 1.0, (jam - a.0) / (b.0 - a.0));
        let matahari = arah_matahari(jam);
        let bulan = arah_bulan(jam);
        let siang = matahari.y > -0.015;
        let mut arah = if siang { matahari } else { bulan };
        // pergantian matahari dan bulan disamarkan dengan meredupkan cahaya
        let dekat = 0.12 + 0.88 * halus(0.0, 0.12, (matahari.y + 0.015).abs());
        arah.y = arah.y.max(0.06);
        // bulan memakai peta bayangan matahari dari jam seberangnya
        let j = if siang { jam } else { (jam + 0.5).rem_euclid(1.0) };
        let sore = j > 0.5;
        let porsi = (if sore { (0.75 - j) / 0.25 } else { (j - 0.25) / 0.25 }).clamp(0.02, 1.0);
        let dasar = Self {
            atas: layar(a.1).lerp(layar(b.1), t),
            cakrawala: layar(a.2).lerp(layar(b.2), t),
            pijar: layar(a.3).lerp(layar(b.3), t),
            cahaya: linear(a.4).lerp(linear(b.4), t) * campur(a.5, b.5, t) * dekat,
            amb_atas: linear(a.6).lerp(linear(b.6), t) * campur(a.8, b.8, t),
            amb_bawah: linear(a.7).lerp(linear(b.7), t) * campur(a.8, b.8, t),
            lembah: campur(a.9, b.9, t),
            malam: halus(0.06, -0.16, matahari.y),
            arah: arah.normalize(),
            matahari,
            bulan,
            porsi,
            sore,
        };
        match pulau {
            1..=6 => dasar.warnai(&RONA[usize::from(pulau) - 1]),
            _ => dasar,
        }
    }

    /// Geser warna Arunika menuju palet pulau; fajar dan senja masih terasa.
    fn warnai(mut self, r: &Rona) -> Self {
        let m = self.malam;
        self.atas = self.atas.lerp(layar(r.atas.0).lerp(layar(r.atas.1), m), 0.82);
        self.cakrawala = self.cakrawala.lerp(layar(r.cakrawala.0).lerp(layar(r.cakrawala.1), m), 0.75);
        self.pijar = self.pijar.lerp(layar(r.pijar), 0.6);
        self.cahaya *= Vec3::from(r.cahaya);
        self.amb_atas *= Vec3::from(r.amb_atas);
        self.amb_bawah *= Vec3::from(r.amb_bawah);
        self.lembah = self.lembah * r.lembah.0 + r.lembah.1;
        self
    }
}

struct Rona {
    /// (siang, malam)
    atas: (u32, u32),
    cakrawala: (u32, u32),
    pijar: u32,
    /// Pengali cahaya dan ambien.
    cahaya: [f32; 3],
    amb_atas: [f32; 3],
    amb_bawah: [f32; 3],
    /// Kabut lembah: (pengali, tambahan).
    lembah: (f32, f32),
}

#[rustfmt::skip]
const RONA: [Rona; 6] = [
    // Gurun Kencana: langit madu
    Rona { atas: (0xb4834e, 0x1d1442), cakrawala: (0xffd486, 0x5c3a60), pijar: 0xffc25a, cahaya: [1.08, 0.94, 0.72], amb_atas: [1.1, 0.92, 0.78], amb_bawah: [1.5, 1.1, 0.65], lembah: (0.3, 0.0) },
    // Laut Segara: toska
    Rona { atas: (0x1184bd, 0x05233a), cakrawala: (0xbdf3e8, 0x1a5c6c), pijar: 0xd8fff0, cahaya: [0.95, 1.03, 1.02], amb_atas: [0.85, 1.1, 1.1], amb_bawah: [0.8, 1.15, 1.15], lembah: (0.5, 0.0) },
    // Himawan: biru dan merah muda
    Rona { atas: (0x5f86d6, 0x060e2e), cakrawala: (0xf6d0e2, 0x243a62), pijar: 0xffb8cc, cahaya: [0.90, 0.88, 0.98], amb_atas: [0.9, 0.98, 1.2], amb_bawah: [1.1, 1.15, 1.5], lembah: (0.8, 0.0004) },
    // Kawah Geni: jingga kelabu
    Rona { atas: (0x52454c, 0x140a10), cakrawala: (0xd9783a, 0x5c2514), pijar: 0xff6a20, cahaya: [0.95, 0.66, 0.46], amb_atas: [0.95, 0.75, 0.72], amb_bawah: [2.2, 0.95, 0.55], lembah: (0.6, 0.0012) },
    // Langit Mega: cerah di atas awan
    Rona { atas: (0x2467cc, 0x121a58), cakrawala: (0xe6f5ff, 0x5a6cb4), pijar: 0xfff2c8, cahaya: [1.02, 1.02, 1.0], amb_atas: [1.05, 1.05, 1.15], amb_bawah: [1.3, 1.35, 1.6], lembah: (0.2, 0.0006) },
    // Arcapada: ungu perak
    Rona { atas: (0x140930, 0x140930), cakrawala: (0x4c2e72, 0x4c2e72), pijar: 0xa878e0, cahaya: [1.35, 1.0, 1.55], amb_atas: [1.45, 1.1, 1.5], amb_bawah: [1.6, 1.1, 1.9], lembah: (1.0, 0.0006) },
];
