//! Kontrak jurus pamungkas. Jurus hanya mengirim perintah, tidak pernah menyentuh GPU.
use crate::Medan;
use crate::tempur::Keluaran;
use glam::{Vec2, Vec3};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TipeUlti {
    Sinema,
    Kendali,
    Wilayah,
    Wujud,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StatusUlti {
    Jalan,
    Selesai,
}

pub struct KonteksUlti<'a> {
    pub waktu: f32,
    pub pemilik: Vec3,
    pub arah: Vec3,
    /// Kemudi pemain, untuk jurus tipe Kendali.
    pub kemudi: Vec2,
    /// Benar pada bingkai pemain menekan tombol pamungkas lagi: momen tekan-tepat atau melewati.
    pub tekan: bool,
    pub medan: &'a dyn Medan,
    pub sasaran: &'a [Vec3],
    pub keluar: &'a mut Keluaran,
    /// (indeks sasaran, porsi 0..1 dari anggaran kerusakan jurus)
    pub hantam: &'a mut Vec<(u16, f32)>,
}

pub trait Pamungkas {
    fn tipe(&self) -> TipeUlti;
    fn langkah(&mut self, dt: f32, k: &mut KonteksUlti) -> StatusUlti;
    /// Kamera sinema: letak, titik tatap, dan pengaruhnya 0..1.
    fn kamera(&self) -> Option<(Vec3, Vec3, f32)> {
        None
    }
    /// Pengali waktu bagi dunia di luar jurus, 1 biasa.
    fn laju_waktu(&self) -> f32 {
        1.0
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    struct Contoh(f32);
    impl Pamungkas for Contoh {
        fn tipe(&self) -> TipeUlti {
            TipeUlti::Kendali
        }
        fn langkah(&mut self, dt: f32, k: &mut KonteksUlti) -> StatusUlti {
            self.0 += dt;
            for i in 0..k.sasaran.len() {
                k.hantam.push((i as u16, dt / (2.0 * k.sasaran.len() as f32)));
            }
            k.keluar.guncang = 0.5;
            if self.0 >= 2.0 { StatusUlti::Selesai } else { StatusUlti::Jalan }
        }
    }

    struct Datar;
    impl Medan for Datar {
        fn tanah(&self, _: f32, _: f32) -> f32 {
            0.0
        }
    }

    #[test]
    fn jurus_bisa_dijalankan_tanpa_gpu() {
        let (mut keluar, mut hantam) = (Keluaran::default(), vec![]);
        let sasaran = [Vec3::X, Vec3::Y];
        let mut j: Box<dyn Pamungkas> = Box::new(Contoh(0.0));
        let mut n = 0;
        loop {
            let mut k = KonteksUlti {
                waktu: 0.0,
                pemilik: Vec3::ZERO,
                arah: Vec3::Z,
                kemudi: Vec2::ZERO,
                sasaran: &sasaran,
                tekan: false,
                medan: &Datar,
                keluar: &mut keluar,
                hantam: &mut hantam,
            };
            n += 1;
            if j.langkah(1.0 / 60.0, &mut k) == StatusUlti::Selesai {
                break;
            }
            assert!(n < 1000);
        }
        let total: f32 = hantam.iter().map(|h| h.1).sum();
        assert!((total - 1.0).abs() < 0.02, "{total}");
    }
}
