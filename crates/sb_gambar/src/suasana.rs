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
    pub fn pada(jam: f32, _pulau: u8) -> Self {
        let jam = if jam.is_finite() { jam.rem_euclid(1.0) } else { 0.4 };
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
        Self {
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
        }
    }
}
