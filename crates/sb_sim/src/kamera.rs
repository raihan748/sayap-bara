//! Kamera terbang: mengejar dari belakang, melebar saat kencang, tidak pernah menembus tanah.
use crate::terbang::{DT_MAKS, Keadaan, Penerbang};
use glam::{Mat4, Vec3};
use sb_kontrak::hitung::{beda_sudut, campur, halus, jepit, redam};
use sb_kontrak::{Derau, Masukan, Medan};
use std::f32::consts::PI;

pub struct Kamera {
    pub pos: Vec3,
    /// Sudut pandang tegak dalam radian.
    pub fov: f32,
    /// 0 mematikan guncangan.
    pub guncangan: f32,
    hadap: f32,
    angguk: f32,
    guling: f32,
    jarak: f32,
    sudut: f32,
    geser: [f32; 2],
    lama_geser: f32,
    tatap: Vec3,
    putar: f32,
    waktu: f32,
    langsung: bool,
    derau: Derau,
}

impl Default for Kamera {
    fn default() -> Self {
        Self {
            pos: Vec3::ZERO,
            fov: 62f32.to_radians(),
            guncangan: 1.0,
            hadap: 0.0,
            angguk: 0.0,
            guling: 0.0,
            jarak: 22.0,
            sudut: 62.0,
            geser: [0.0; 2],
            lama_geser: 0.0,
            tatap: Vec3::Z,
            putar: 0.0,
            waktu: 0.0,
            langsung: true,
            derau: Derau::baru(7341),
        }
    }
}

impl Kamera {
    /// Pindah seketika, misalnya sesudah naga dipindahkan jauh.
    pub fn lompat(&mut self, hadap: f32) {
        self.hadap = hadap;
        self.geser = [0.0; 2];
        self.langsung = true;
    }

    pub fn hadap(&self) -> f32 {
        self.hadap + self.geser[0]
    }

    pub fn langkah(&mut self, dt: f32, p: &Penerbang, masukan: &Masukan, medan: &dyn Medan, aspek: f32) {
        let dt = if dt.is_finite() { jepit(dt, 0.0, DT_MAKS) } else { 0.0 };
        let i = masukan.bersih();
        self.waktu += dt;
        let di_tanah = p.keadaan == Keadaan::DiTanah;
        let tegak = aspek < 1.0;
        if i.lihat_x != 0.0 || i.lihat_y != 0.0 {
            self.geser[0] -= i.lihat_x;
            self.geser[1] = jepit(self.geser[1] + i.lihat_y, -0.9, 0.9);
            self.lama_geser = 1.1;
        }
        self.lama_geser -= dt;
        if di_tanah {
            self.hadap += self.geser[0];
            self.geser[0] = 0.0;
            if self.lama_geser < -0.6 && p.laju > 2.0 {
                self.hadap += beda_sudut(self.hadap, p.hadap) * (0.8 * dt).min(1.0);
            }
        } else {
            if self.lama_geser < 0.0 {
                self.geser[0] = redam(self.geser[0], 0.0, 3.0, dt);
                self.geser[1] = redam(self.geser[1], 0.0, 3.0, dt);
            }
            if self.geser[0].abs() > PI {
                self.geser[0] -= self.geser[0].signum() * 2.0 * PI;
            }
            self.hadap += beda_sudut(self.hadap, p.hadap) * (1.0 - (-3.6 * dt).exp());
        }
        let balik = if i.belakang { PI } else { 0.0 };
        self.angguk = redam(self.angguk, if di_tanah { 0.02 } else { p.angguk * 0.78 }, 3.4, dt);
        let kencang = halus(42.0, 112.0, p.laju);
        let jarak = if di_tanah { 17.0 } else { campur(20.0, 17.5, kencang) } * if tegak { 1.32 } else { 1.0 };
        self.jarak = redam(self.jarak, jarak, 3.0, dt);
        let y = self.hadap + self.geser[0] + balik;
        let a = self.angguk - self.geser[1] - if di_tanah { 0.13 } else { 0.1 };
        let arah = Vec3::new(y.sin() * a.cos(), a.sin(), y.cos() * a.cos());

        let mut tuju = p.pos - arah * self.jarak;
        tuju.y += if di_tanah { 3.0 } else { 3.7 };
        let l = medan.lantai(tuju.x, tuju.z, tuju.y.max(p.pos.y));
        tuju.y = tuju.y.max(l.tinggi + if l.laut { 1.6 } else { 2.2 });
        self.tatap = p.pos + arah * 30.0 + Vec3::Y * if di_tanah { 3.4 } else { 4.6 };
        if self.langsung {
            self.pos = tuju;
            self.langsung = false;
        } else {
            self.pos += p.kecepatan * dt;
            self.pos = self.pos.lerp(tuju, 1.0 - (-14.0 * dt).exp());
        }
        let g = (p.guncang * 0.9 + kencang * 0.1 + p.sapu * 0.05 + if p.arus > 3.0 { 0.06 } else { 0.0 }) * self.guncangan;
        let t = self.waktu;
        self.pos.x += self.derau.d2(t * 17.0, 1.3) * g;
        self.pos.y += self.derau.d2(t * 19.0, 7.7) * g;
        self.guling = redam(self.guling, if di_tanah || i.belakang { 0.0 } else { -p.guling * 0.2 }, 3.0, dt);
        self.putar = -self.guling + self.derau.d2(t * 14.0, 3.1) * g * 0.02;
        self.sudut = redam(self.sudut, 60.0 + 26.0 * kencang + if p.dorongan > 0.0 { 6.0 } else { 0.0 }, 3.0, dt);
        self.fov = if tegak {
            // layar tegak: lebarkan sudut tegak supaya sudut datarnya tetap cukup
            (2.0 * ((self.sudut.to_radians() * 0.5).tan() * (0.78 / aspek.max(0.2)).max(1.0)).atan()).min(100f32.to_radians())
        } else {
            self.sudut.to_radians()
        };
    }

    /// Kamera bebas untuk adegan uji dan judul.
    pub fn pasang(&mut self, pos: Vec3, tatap: Vec3, fov: f32) {
        self.pos = pos;
        self.tatap = tatap;
        self.fov = fov;
        self.putar = 0.0;
    }

    /// Pandangan di antara bidikan lain (`k` 0) dan kamera ini (`k` 1): letak, matriks, sudut pandang.
    pub fn sambung(&self, pos: Vec3, tatap: Vec3, fov: f32, k: f32) -> (Vec3, Mat4, f32) {
        let (p, t) = (pos.lerp(self.pos, k), tatap.lerp(self.tatap, k));
        (p, Mat4::from_rotation_z(self.putar * k) * glam::camera::rh::view::look_at_mat4(p, t, Vec3::Y), campur(fov, self.fov, k))
    }

    pub fn lihat(&self) -> Mat4 {
        Mat4::from_rotation_z(self.putar) * glam::camera::rh::view::look_at_mat4(self.pos, self.tatap, Vec3::Y)
    }
}
