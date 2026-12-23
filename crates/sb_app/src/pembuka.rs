//! Adegan pembuka "Seribu Pelita di Fajar": Bara muncul di antara pelita terbang saat matahari terbit.
//! Tidak menyentuh browser, supaya seluruh lintasannya bisa diperiksa terhadap pulau sungguhan.
use glam::{Quat, Vec3};
use sb_gambar::Pelita;
use sb_kontrak::hitung::{campur, halus, jepit, redam};
use sb_kontrak::{KeadaanNaga, Medan, PoseNaga};
use std::f32::consts::FRAC_PI_2;

/// Sesudah ini adegan menutup pelan lalu mulai lagi.
pub const LAMA: f32 = 75.0;
const AWAL: Vec3 = Vec3::new(-1700.0, 0.0, -905.0);
const LAJU: f32 = 13.0;
/// Bara selesai muncul pada detik ini.
const MUNCUL: f32 = 5.8;
const SERAH: f32 = 4.4;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bidikan {
    pub kam: Vec3,
    pub tatap: Vec3,
    pub fov: f32,
}

pub struct Pembuka {
    t: f32,
    /// Titik kamera, melaju pelan ke arah pulau.
    kam: Vec3,
    pandang: f32,
    naga: Vec3,
    kecepatan: Vec3,
    pub hadap: f32,
    angguk: f32,
    guling: f32,
    laju_belok: f32,
    fov: f32,
    mulai: bool,
    /// Putaran kedua dan seterusnya dibuka tirai; yang pertama menyambung dari layar muat.
    ulang: bool,
    /// Pemain sudah menekan Terbang; adegan dipercepat sampai Bara tampil.
    buru: bool,
    cepat: f32,
}

/// Sudut dihitung dari timur ke selatan, seperti di peta.
fn arah(a: f32) -> Vec3 {
    Vec3::new(a.cos(), 0.0, a.sin())
}

impl Default for Pembuka {
    fn default() -> Self {
        Self { t: 0.0, kam: AWAL, pandang: 0.26, naga: AWAL, kecepatan: Vec3::X * LAJU, hadap: 1.3, angguk: 0.0, guling: 0.0, laju_belok: 0.0, fov: 0.84, mulai: true, ulang: false, buru: false, cepat: 1.0 }
    }
}

impl Pembuka {
    pub fn minta(&mut self) {
        self.buru = true;
    }

    /// Benar bila pemain sudah meminta dan Bara sudah di depan kamera.
    pub fn siap_diserahkan(&self) -> bool {
        self.buru && self.t > SERAH && self.t < LAMA - 2.0
    }

    pub fn langkah(&mut self, dt: f32, medan: &dyn Medan, aspek: f32) {
        self.cepat = redam(self.cepat, if self.buru { 2.4 } else { 1.0 }, 4.0, dt);
        let dt = dt * self.cepat;
        self.t += dt;
        if self.t >= LAMA {
            *self = Self { ulang: true, buru: self.buru, cepat: self.cepat, ..Default::default() };
        }
        let t = self.t;
        // pandangan mengikuti gunung di kiri dan matahari di kanan saat pulau mendekat
        self.pandang = 0.26 + 0.05 * (t * 0.09).sin() - 0.20 * halus(28.0, LAMA, t);
        let tempuh = self.pandang + 0.38 * (t * 0.11).cos();
        self.kam += arah(tempuh) * LAJU * dt;
        // tetap di atas lautan kabut, dan naik lebih dulu sebelum bukit
        let depan = [0.0, 40.0, 90.0, 150.0].iter().map(|d| medan.tanah(self.kam.x + arah(tempuh).x * d, self.kam.z + arah(tempuh).z * d)).fold(0.0, f32::max);
        let tinggi = (58.0 + 46.0 * halus(0.0, 60.0, t)).max(depan + 48.0);
        self.kam.y = if self.mulai { tinggi } else { redam(self.kam.y, tinggi, 0.55, dt) };

        let tegak = halus(1.25, 0.6, aspek);
        self.fov = campur(0.84, 1.12, tegak);
        let jauh = campur(1.0, 1.45, tegak);
        let k = halus(0.4, MUNCUL, t);
        let k = k * k * (3.0 - 2.0 * k);
        let diam = Vec3::new((5.0 + 3.0 * (t * 0.17).sin()) * (1.0 - tegak), -2.6 + 1.8 * (t * 0.23 + 1.0).sin() + tegak * 5.0, (25.0 + 3.5 * (t * 0.13).sin()) * jauh);
        let o = Vec3::new(-6.0, -30.0, 3.0).lerp(diam, k);
        let (maju, kanan) = (arah(self.pandang), arah(self.pandang + FRAC_PI_2));
        let pos = self.kam + kanan * o.x + Vec3::Y * o.y + maju * o.z;

        if self.mulai {
            self.kecepatan = arah(tempuh) * LAJU;
            self.hadap = self.kecepatan.x.atan2(self.kecepatan.z);
            self.mulai = false;
        } else if dt > 1e-5 {
            let v = (pos - self.naga) / dt;
            self.kecepatan = self.kecepatan.lerp(v, 1.0 - (-6.0 * dt).exp());
            let hadap = redam(self.hadap, self.kecepatan.x.atan2(self.kecepatan.z), 4.0, dt);
            self.laju_belok = redam(self.laju_belok, (hadap - self.hadap) / dt, 2.0, dt);
            self.hadap = hadap;
        }
        self.naga = pos;
        let datar = self.kecepatan.x.hypot(self.kecepatan.z).max(4.0);
        self.angguk = redam(self.angguk, jepit(self.kecepatan.y.atan2(datar) * 0.9, -0.5, 0.75), 3.0, dt);
        self.guling = redam(self.guling, jepit(-self.laju_belok * 3.2 + 0.30 * (t * 0.42 + 0.6).sin(), -0.6, 0.6), 2.0, dt);
    }

    /// Porsi kemunculan Bara, 0..1.
    fn muncul(&self) -> f32 {
        halus(1.5, MUNCUL, self.t)
    }

    pub fn jam(&self) -> f32 {
        // terbit cepat di awal supaya pemain yang tidak sabar pun melihatnya, lalu merayap
        0.2515 + 0.0125 * (1.0 - (-self.t / 5.5).exp()) + 0.000_09 * self.t
    }

    pub fn naga(&self) -> KeadaanNaga {
        let k = self.muncul();
        let menyala = halus(2.6, 5.0, self.t) * campur(1.0, 0.74 + 0.10 * (self.t * 0.7).sin(), halus(6.0, 11.0, self.t));
        let ayun = campur(0.95, 0.12 + 0.62 * halus(-0.1, 0.7, (self.t * 0.52).sin()), halus(5.2, 8.5, self.t));
        KeadaanNaga {
            pos: self.naga,
            putaran: Quat::from_rotation_y(self.hadap) * Quat::from_rotation_x(-self.angguk) * Quat::from_rotation_z(self.guling),
            kecepatan: self.kecepatan,
            pose: PoseNaga { kepak: ayun, belok: jepit(self.laju_belok * 2.0, -1.0, 1.0), naik: jepit(self.angguk, -1.0, 1.0), laju: 30.0, lihat: [0.18 * (self.t * 0.37).sin() * k, 0.0], ..Default::default() },
            daya: menyala,
        }
    }

    pub fn bidikan(&self) -> Bidikan {
        Bidikan { kam: self.kam, tatap: self.kam + arah(self.pandang) * 60.0 + Vec3::Y * 2.4, fov: self.fov }
    }

    pub fn pelita(&self) -> Pelita {
        let maju = arah(self.pandang);
        // satu pelita biru, menyendiri di sisi gunung
        let raka = AWAL + arah(0.02) * (205.0 + 9.0 * self.t) + Vec3::Y * (46.0 + 1.5 * self.t);
        Pelita { pusat: Vec3::new(self.kam.x, 128.0, self.kam.z) + maju * 230.0, kotak: Vec3::new(640.0, 236.0, 640.0), kuat: 1.0, raka: Some((raka, halus(0.5, 4.0, self.t) * halus(60.0, 45.0, self.t))) }
    }

    pub fn pita(&self) -> [f32; 2] {
        [0.75 * halus(2.4, 4.5, self.t), 2.6]
    }

    /// Lautan kabut pagi yang jauh lebih tebal daripada hari biasa.
    pub const KABUT: f32 = 2.6;

    /// Warna fajar yang membuka dan menutup putaran.
    pub fn tirai(&self) -> [f32; 4] {
        [0.22, 0.17, 0.30, if self.ulang { halus(1.3, 0.0, self.t) } else { 0.0 }.max(halus(LAMA - 1.8, LAMA - 0.1, self.t))]
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use sb_dunia::{Kemajuan, Pembangun, Pulau};

    fn pulau() -> Pulau {
        let mut b = Pembangun::baru(7341);
        while matches!(b.langkah(), Kemajuan::Jalan(_)) {}
        b.jadi()
    }

    #[test]
    fn tekan_terbang_kapan_pun_tidak_lama_menunggu() {
        let m = pulau();
        for tekan in [0.0, 1.0, 3.0, 6.0, 40.0, LAMA - 1.0] {
            let mut p = Pembuka::default();
            while p.t < tekan {
                p.langkah(1.0 / 60.0, &m, 1.6);
            }
            assert!(!p.siap_diserahkan());
            p.minta();
            let mut n = 0;
            while !p.siap_diserahkan() {
                p.langkah(1.0 / 60.0, &m, 1.6);
                n += 1;
                assert!(n < 180, "menunggu lebih dari 3 detik saat ditekan di detik {tekan}");
            }
            let (b, q) = (p.bidikan(), p.naga().pos);
            assert!((q - b.kam).dot(b.tatap - b.kam) > 0.0 && q.y > b.kam.y - 16.0, "Bara belum tampil");
        }
    }

    #[test]
    fn pembuka_aman_dan_mulus_di_atas_pulau() {
        let m = pulau();
        for aspek in [2.1, 1.6, 0.46] {
            let mut p = Pembuka::default();
            let dt = 1.0 / 60.0;
            let mut lalu: Option<(Bidikan, Vec3, f32)> = None;
            for i in 0..(LAMA * 60.0) as usize - 2 {
                p.langkah(dt, &m, aspek);
                let (b, n, j) = (p.bidikan(), p.naga(), p.jam());
                assert!(b.kam.is_finite() && n.pos.is_finite() && n.putaran.is_finite() && n.daya.is_finite());
                assert!(b.kam.y - m.tanah(b.kam.x, b.kam.z).max(0.0) > 22.0, "kamera terlalu rendah di detik {}", p.t);
                assert!(n.pos.y - m.tanah(n.pos.x, n.pos.z).max(0.0) > 18.0, "naga terlalu rendah di detik {}", p.t);
                if let Some((c, q, k)) = lalu {
                    assert!(b.kam.distance(c.kam) < 0.6 && n.pos.distance(q) < 0.8, "loncat di bingkai {i}");
                    assert!(j >= k, "matahari mundur");
                }
                if p.t > MUNCUL + 0.5 {
                    // Bara tetap di dalam layar selama judul
                    let r = n.pos - b.kam;
                    let (z, x) = ((b.tatap - b.kam).normalize(), arah(p.pandang + FRAC_PI_2));
                    let tegak = (b.fov * 0.5).tan();
                    assert!((r.dot(x) / r.dot(z)).abs() < tegak * aspek * 0.75 + 0.05 && (r.y / r.dot(z)).abs() < tegak * 0.7, "Bara keluar layar di detik {}", p.t);
                }
                lalu = Some((b, n.pos, j));
            }
            // putaran berikutnya mulai dari awal, tertutup tirai
            assert!(p.tirai()[3] > 0.95);
            p.langkah(0.05, &m, aspek);
            p.langkah(0.05, &m, aspek);
            assert!(p.t < 1.0 && p.tirai()[3] > 0.9);
        }
    }
}
