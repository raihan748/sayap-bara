//! Kontrak jurus pamungkas. Jurus hanya mengirim perintah, tidak pernah menyentuh GPU.
use crate::Unsur;
use glam::{Quat, Vec2, Vec3};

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

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PerintahVfx {
    Mandala { motif: u8, pos: Vec3, rot: Quat, jari: f32, buka: f32, alfa: f32 },
    Ledak { pos: Vec3, jari: f32, unsur: Unsur, umur: f32 },
    Retak { pos: Vec3, jari: f32, unsur: Unsur, umur: f32 },
    Gelombang { pos: Vec3, jari: f32, umur: f32, kuat: f32 },
    Kilat { kuat: f32 },
    Partikel { jenis: u16, pos: Vec3, jumlah: u16, laju: f32 },
}

pub struct KonteksUlti<'a> {
    pub waktu: f32,
    pub pemilik: Vec3,
    pub arah: Vec3,
    pub kemudi: Vec2,
    pub sasaran: &'a [Vec3],
    pub vfx: &'a mut Vec<PerintahVfx>,
    /// (indeks sasaran, porsi 0..1 dari anggaran kerusakan jurus)
    pub hantam: &'a mut Vec<(u16, f32)>,
}

pub trait Pamungkas {
    fn tipe(&self) -> TipeUlti;
    fn langkah(&mut self, dt: f32, k: &mut KonteksUlti) -> StatusUlti;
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
            k.vfx.push(PerintahVfx::Gelombang { pos: k.pemilik, jari: 10.0, umur: self.0, kuat: 1.0 });
            if self.0 >= 2.0 { StatusUlti::Selesai } else { StatusUlti::Jalan }
        }
    }

    #[test]
    fn jurus_bisa_dijalankan_tanpa_gpu() {
        let (mut vfx, mut hantam) = (vec![], vec![]);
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
                vfx: &mut vfx,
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
