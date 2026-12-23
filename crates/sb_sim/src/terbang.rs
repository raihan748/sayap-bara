//! Fisika terbang. Rumusnya dipindahkan dari referensi dan dijaga oleh `tests/lintasan.rs`.
use glam::{Mat3, Quat, Vec3};
use sb_kontrak::hitung::{beda_sudut, campur, halus, jepit, redam};
use sb_kontrak::kejadian::AlasanDarat;
use sb_kontrak::{Kejadian, Masukan, Medan, PoseNaga, SifatNaga};
use std::f32::consts::PI;

/// Langkah terpanjang. Tab yang lama ditinggal tidak boleh membuat naga menembus gunung.
pub const DT_MAKS: f32 = 0.05;

const LAJU_JELAJAH: f32 = 36.0;
const LAJU_MAKS: f32 = 128.0;
const LANGIT_ATAP: f32 = 980.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keadaan {
    Terbang,
    Mendarat,
    DiTanah,
}

pub struct Penerbang {
    pub sifat: SifatNaga,
    pub pos: Vec3,
    pub kecepatan: Vec3,
    pub depan: Vec3,
    pub hadap: f32,
    pub angguk: f32,
    pub guling: f32,
    pub laju_belok: f32,
    pub laju: f32,
    pub stamina: f32,
    pub keadaan: Keadaan,
    /// Tinggi di atas lantai.
    pub tinggi: f32,
    pub lelah: bool,
    pub guncang: f32,
    /// Seberapa rendah meluncur di atas permukaan, 0..1.
    pub sapu: f32,
    pub di_atas_laut: bool,
    pub arus: f32,
    pub hadap_kamera: f32,
    pub sedang_kepak: bool,
    pub sedang_tukik: bool,
    pub dorongan: f32,
    pub raung: f32,
    atas: Vec3,
    putaran_tanah: Quat,
    beban: f32,
    kembang: f32,
    kepak_paksa: f32,
    putar: f32,
    arah_putar: f32,
    jeda_putar: f32,
    di_udara: f32,
    lama_darat: f32,
    sejak_darat: f32,
    laju_tanah: f32,
    jeda_bentur: f32,
    sasaran_darat: Vec3,
}

impl Penerbang {
    pub fn baru(sifat: SifatNaga) -> Self {
        let mut p = Self {
            sifat,
            pos: Vec3::ZERO,
            kecepatan: Vec3::ZERO,
            depan: Vec3::Z,
            hadap: 0.0,
            angguk: 0.0,
            guling: 0.0,
            laju_belok: 0.0,
            laju: 40.0,
            stamina: 100.0 * sifat.stamina,
            keadaan: Keadaan::Terbang,
            tinggi: 99.0,
            lelah: false,
            guncang: 0.0,
            sapu: 0.0,
            di_atas_laut: false,
            arus: 0.0,
            hadap_kamera: 0.0,
            sedang_kepak: false,
            sedang_tukik: false,
            dorongan: 0.0,
            raung: 0.0,
            atas: Vec3::Y,
            putaran_tanah: Quat::IDENTITY,
            beban: 0.0,
            kembang: 0.0,
            kepak_paksa: 0.0,
            putar: 0.0,
            arah_putar: 1.0,
            jeda_putar: 0.0,
            di_udara: 0.0,
            lama_darat: 0.0,
            sejak_darat: 0.0,
            laju_tanah: 0.0,
            jeda_bentur: 0.0,
            sasaran_darat: Vec3::ZERO,
        };
        p.taruh(Vec3::new(0.0, 120.0, 0.0), 0.0);
        p
    }

    /// Sedang berguling, peluru lewat begitu saja.
    pub fn berguling(&self) -> bool {
        self.putar > 0.0
    }

    /// Naga lain masuk di tempat yang sama; porsi tenaganya terbawa.
    pub fn ganti_sifat(&mut self, sifat: SifatNaga) {
        let k = self.stamina / self.stamina_maks().max(1.0);
        self.sifat = sifat;
        self.stamina = self.stamina_maks() * k;
    }

    pub fn stamina_maks(&self) -> f32 {
        100.0 * self.sifat.stamina
    }

    /// Letakkan naga di udara, terbang lurus ke arah `hadap`.
    pub fn taruh(&mut self, pos: Vec3, hadap: f32) {
        self.pos = pos;
        self.hadap = hadap;
        self.hadap_kamera = hadap;
        self.angguk = 0.0;
        self.guling = 0.0;
        self.laju_belok = 0.0;
        self.laju = 40.0;
        self.depan = Vec3::new(hadap.sin(), 0.0, hadap.cos());
        self.kecepatan = self.depan * 40.0;
        self.keadaan = Keadaan::Terbang;
        self.stamina = self.stamina_maks();
        self.lelah = false;
        self.di_udara = 0.0;
        self.putar = 0.0;
        self.arus = 0.0;
        self.atas = Vec3::Y;
        self.putaran_tanah = Quat::from_rotation_y(hadap);
    }

    /// Berguling menghindar. `arah` positif ke kanan; 0 mengikuti kemiringan tubuh.
    pub fn menghindar(&mut self, arah: f32, kejadian: &mut Vec<Kejadian>) {
        if self.keadaan != Keadaan::Terbang || self.jeda_putar > 0.0 || self.stamina < 10.0 {
            return;
        }
        self.putar = 1.0;
        self.arah_putar = if arah != 0.0 { arah.signum() } else if self.guling >= 0.0 { 1.0 } else { -1.0 };
        self.jeda_putar = 1.0;
        self.stamina -= 10.0;
        kejadian.push(Kejadian::Putar);
    }

    /// Mendarat bila di udara, lepas landas bila di tanah, batal bila sedang mendarat.
    pub fn alih_darat(&mut self, medan: &dyn Medan, kejadian: &mut Vec<Kejadian>) {
        match self.keadaan {
            Keadaan::DiTanah => return self.lepas_landas(kejadian),
            Keadaan::Mendarat => {
                self.keadaan = Keadaan::Terbang;
                return;
            }
            Keadaan::Terbang => {}
        }
        let mut terbaik: Option<(f32, Vec3)> = None;
        let mut d = 30.0;
        while d <= 200.0 {
            for a in [0.0f32, 0.25, -0.25] {
                let x = self.pos.x + (self.hadap + a).sin() * d;
                let z = self.pos.z + (self.hadap + a).cos() * d;
                let l = medan.lantai(x, z, self.pos.y + 4.0);
                let turun = self.pos.y - l.tinggi;
                if l.laut || turun > d * 1.6 + 70.0 {
                    continue;
                }
                let n = normal_lantai(medan, x, z, self.pos.y + 4.0);
                if n.y < 0.86 {
                    continue;
                }
                let nilai = (d - 70.0 - turun * 0.7).abs() + (1.0 - n.y) * 300.0 + a.abs() * 60.0;
                if terbaik.is_none_or(|t| nilai < t.0) {
                    terbaik = Some((nilai, Vec3::new(x, l.tinggi, z)));
                }
            }
            d += 14.0;
        }
        if let Some((_, titik)) = terbaik {
            self.keadaan = Keadaan::Mendarat;
            self.lama_darat = 0.0;
            self.sasaran_darat = titik;
            return;
        }
        let l = medan.lantai(self.pos.x, self.pos.z, self.pos.y);
        kejadian.push(Kejadian::TidakBisaMendarat(if l.laut {
            AlasanDarat::Laut
        } else if self.pos.y - l.tinggi > 180.0 {
            AlasanDarat::TerlaluTinggi
        } else {
            AlasanDarat::TerlaluMiring
        }));
    }

    pub fn lepas_landas(&mut self, kejadian: &mut Vec<Kejadian>) {
        self.keadaan = Keadaan::Terbang;
        self.laju = 27.0;
        self.angguk = 0.62;
        self.kecepatan = Vec3::new(self.hadap.sin() * 16.0, 17.0, self.hadap.cos() * 16.0);
        self.di_udara = 0.0;
        self.pos.y += 1.0;
        self.kepak_paksa = 1.1;
        self.laju_belok = 0.0;
        kejadian.push(Kejadian::LepasLandas);
    }

    pub fn langkah(&mut self, dt: f32, masukan: &Masukan, medan: &dyn Medan, kejadian: &mut Vec<Kejadian>) {
        let dt = if dt.is_finite() { jepit(dt, 0.0, DT_MAKS) } else { 0.0 };
        if dt == 0.0 {
            return;
        }
        let i = masukan.bersih();
        self.jeda_putar -= dt;
        self.jeda_bentur -= dt;
        self.guncang = redam(self.guncang, 0.0, 4.5, dt);
        self.kepak_paksa -= dt;
        self.di_udara += dt;
        self.raung = (self.raung - dt).max(0.0);
        if self.keadaan == Keadaan::DiTanah {
            self.jalan(dt, &i, medan, kejadian);
        } else {
            self.terbang(dt, &i, medan, kejadian);
        }
        let g = if self.keadaan == Keadaan::DiTanah { 0.0 } else { jepit(-self.laju_belok / 1.25, -1.0, 1.0) * 1.02 };
        self.guling = redam(self.guling, g, 5.0, dt);
        if self.keadaan == Keadaan::DiTanah {
            let n = normal_lantai(medan, self.pos.x, self.pos.z, self.pos.y + 2.0);
            self.atas = self.atas.lerp(n, 1.0 - (-7.0 * dt).exp()).normalize_or(Vec3::Y);
            let z = (self.depan - self.atas * self.depan.dot(self.atas)).normalize_or(self.depan);
            let q = Quat::from_mat3(&Mat3::from_cols(self.atas.cross(z), self.atas, z)).normalize();
            self.putaran_tanah = self.putaran_tanah.slerp(q, 1.0 - (-12.0 * dt).exp());
        } else {
            self.atas = Vec3::Y;
            self.putaran_tanah = self.putaran_udara();
        }
    }

    fn terbang(&mut self, dt: f32, i: &Masukan, medan: &dyn Medan, kejadian: &mut Vec<Kejadian>) {
        let s = self.sifat;
        let darat = self.keadaan == Keadaan::Mendarat;
        let tukik = i.tukik && !darat;
        let mut kepak = (i.kepak || self.kepak_paksa > 0.0) && !darat;
        let laju = self.laju;
        if kepak && i.kepak && self.kepak_paksa <= 0.0 {
            if self.lelah {
                kepak = false;
            } else {
                self.stamina -= 12.5 * dt;
                if self.stamina <= 0.0 {
                    self.stamina = 0.0;
                    self.lelah = true;
                    kejadian.push(Kejadian::Lelah);
                }
            }
        }
        if self.lelah && self.stamina > 22.0 {
            self.lelah = false;
        }
        if darat && i.kepak {
            self.keadaan = Keadaan::Terbang;
        }

        // ---- arah
        let mut belok = -i.x * campur(1.6, 0.82, halus(28.0, 105.0, laju)) * s.belok;
        let mut mau;
        if darat {
            let (dx, dz) = (self.sasaran_darat.x - self.pos.x, self.sasaran_darat.z - self.pos.z);
            let d = dx.hypot(dz);
            let h = self.pos.y - self.sasaran_darat.y - 2.9;
            belok = jepit(beda_sudut(self.hadap, dx.atan2(dz)) * 2.2, -1.5, 1.5);
            if d < 12.0 {
                belok *= 0.1;
            }
            mau = -jepit((h - if d > 26.0 { 5.0 } else { 0.0 }).atan2((d - 8.0).max(6.0)), -0.4, 1.0);
            self.lama_darat += dt;
            self.kembang = halus(34.0, 8.0, d);
            if self.lama_darat > 16.0 {
                self.keadaan = Keadaan::Terbang;
            }
        } else {
            self.kembang = 0.0;
            mau = if i.y > 0.0 { i.y * 1.02 } else { i.y * 0.92 };
            if i.y.abs() < 0.06 {
                mau = -0.035;
            }
            if tukik {
                mau = -1.18 + i.y * 0.35;
            }
            if kepak && !tukik {
                mau = mau.max(if i.y < -0.2 { mau } else { 0.16 + i.y * 0.9 });
            }
            if laju < 24.0 {
                // kehabisan laju: hidung turun
                mau = mau.min(campur(-0.5, 1.0, halus(13.0, 24.0, laju)));
            }
        }

        // bantuan menghindari tanah di depan
        let mut dibantu = false;
        if !tukik && !darat {
            let mut perlu = -9.0f32;
            for t in [0.45, 0.95, 1.5] {
                let d = laju * t;
                let l = medan.lantai(self.pos.x + self.depan.x * d, self.pos.z + self.depan.z * d, self.pos.y + 6.0);
                let f = l.tinggi + if l.laut { 3.5 } else { 7.0 };
                perlu = perlu.max((f - self.pos.y).atan2(d));
            }
            if perlu > mau - 0.02 {
                dibantu = perlu > 0.12;
                mau = campur(mau, jepit(perlu + 0.05, -0.6, 1.0), 0.85);
            }
        }
        if tukik {
            let f = medan.lantai(self.pos.x + self.kecepatan.x * 0.75, self.pos.z + self.kecepatan.z * 0.75, self.pos.y).tinggi;
            let h = self.pos.y - f;
            mau = mau.max(-jepit((h - 6.0) / (laju * 0.95).max(20.0), -0.1, 1.3));
        }
        self.laju_belok = redam(self.laju_belok, belok, 5.0, dt);
        self.hadap += self.laju_belok * dt;
        let angguk_lama = self.angguk;
        self.angguk += jepit((mau - self.angguk) * 3.1 * s.belok, -1.7, 1.7) * dt;
        let beban = (self.angguk - angguk_lama) / dt * laju / 60.0 + self.laju_belok.abs() * laju / 80.0;
        self.beban = redam(self.beban, jepit(beban, -0.6, 1.6), 6.0, dt);

        // ---- laju: menukik menabung tenaga, menanjak memakainya
        let jelajah = if darat { 21.0 - 9.0 * self.kembang } else { LAJU_JELAJAH * s.laju } * if i.rem { 0.6 } else { 1.0 };
        let mut a = -self.angguk.sin() * if self.angguk > 0.0 { 20.0 / s.angkat } else { 25.0 };
        if dibantu && laju < 30.0 {
            a += 16.0;
        }
        if laju < jelajah {
            a += (jelajah - laju) * 0.45;
        } else {
            a -= (laju - jelajah) * if darat { 0.9 } else { 0.085 } + 0.0007 * laju * laju * if darat { 2.0 } else { 1.0 };
        }
        if kepak {
            a += 23.0 * jepit(1.25 - laju / (76.0 * s.laju), 0.0, 1.0) + if self.angguk > 0.2 { 5.0 } else { 0.0 };
        }
        if i.rem {
            a -= 12.0;
        }
        let maks = LAJU_MAKS * s.laju;
        self.laju = jepit(laju + a * dt, if darat { 9.0 } else { 12.0 }, maks);
        if self.dorongan > 0.0 {
            self.dorongan -= dt;
            self.laju = (self.laju + 34.0 * dt).min(maks);
        }

        // ---- kecepatan nyata sedikit tertinggal dari arah hidung: terasa berbobot
        let c = self.angguk.cos();
        self.depan = Vec3::new(self.hadap.sin() * c, self.angguk.sin(), self.hadap.cos() * c);
        let mut tuju = self.depan * self.laju;
        if kepak {
            tuju.y += 5.0 * s.angkat;
        }
        if self.putar > 0.0 {
            let k = self.arah_putar * 30.0 * (self.putar * PI).sin();
            tuju.x -= self.hadap.cos() * k;
            tuju.z += self.hadap.sin() * k;
        }
        let mut naik = 0.0f32;
        for u in medan.arus_naik() {
            let d = (self.pos.x - u.x).hypot(self.pos.z - u.z);
            if d < u.jari && self.pos.y < u.atas && self.pos.y > u.bawah - 20.0 {
                naik = naik.max(u.kuat * halus(u.jari, u.jari * 0.5, d) * halus(u.atas, u.atas - 70.0, self.pos.y));
            }
        }
        self.arus = redam(self.arus, naik, 2.5, dt);
        tuju.y += self.arus;
        self.kecepatan = self.kecepatan.lerp(tuju, 1.0 - (-(4.2 + if darat { 3.0 } else { 0.0 }) * dt).exp());

        // angin samudra menahan di batas dunia
        let w = medan.batas();
        let (bx, bz) = (self.pos.x - w.x, self.pos.z - w.z);
        let r = bx.hypot(bz);
        if r > w.jari {
            let k = halus(w.jari, w.jari + 400.0, r);
            self.kecepatan.x -= bx / r * 240.0 * k * dt;
            self.kecepatan.z -= bz / r * 240.0 * k * dt;
            if !darat {
                self.hadap += beda_sudut(self.hadap, (-bx).atan2(-bz)) * k * dt * 1.4;
            }
            if k > 0.1 {
                kejadian.push(Kejadian::TepiDunia);
            }
        }
        if self.pos.y > LANGIT_ATAP {
            self.kecepatan.y -= (self.pos.y - LANGIT_ATAP) * 4.0 * dt;
        }

        let lama = self.pos;
        self.pos += self.kecepatan * dt;
        self.tabrak(dt, lama, darat, kepak, medan, kejadian);

        // stamina
        if !kepak || self.kepak_paksa > 0.0 {
            let mut r = 8.0f32;
            if laju > 34.0 && self.angguk < 0.12 {
                r = 13.0;
            }
            if self.angguk < -0.4 {
                r = 18.0;
            }
            if self.arus > 2.0 {
                r = 45.0;
            }
            if self.sapu > 0.3 {
                r = r.max(24.0);
            }
            let m = self.stamina_maks();
            self.stamina = (self.stamina + r * (m / 100.0) * dt).min(m);
        }
        if self.putar > 0.0 {
            self.putar = (self.putar - dt / 0.72).max(0.0);
        }
        self.sedang_kepak = kepak;
        self.sedang_tukik = tukik;
    }

    fn tabrak(&mut self, dt: f32, lama: Vec3, darat: bool, kepak: bool, medan: &dyn Medan, kejadian: &mut Vec<Kejadian>) {
        let l = medan.lantai(self.pos.x, self.pos.z, self.pos.y.max(lama.y));
        let f = l.tinggi;
        let h = self.pos.y - f;
        self.tinggi = h;
        self.di_atas_laut = l.laut;
        let batas = if l.laut { 2.7 } else { 3.1 };
        self.sapu = redam(self.sapu, if h < 11.0 && self.laju > 30.0 { halus(11.0, 4.0, h) } else { 0.0 }, 6.0, dt);

        for o in medan.halangan() {
            let (dx, dz) = (self.pos.x - o.x, self.pos.z - o.z);
            let d2 = dx * dx + dz * dz;
            if d2 < o.jari * o.jari && self.pos.y < o.atas && self.pos.y > o.bawah {
                let d = d2.sqrt().max(1e-3);
                let n = Vec3::new(dx / d, 0.0, dz / d);
                self.pos.x = o.x + n.x * o.jari;
                self.pos.z = o.z + n.z * o.jari;
                let vn = self.kecepatan.dot(n);
                if vn < 0.0 {
                    self.kecepatan -= n * 1.4 * vn;
                    self.hadap += beda_sudut(self.hadap, self.kecepatan.x.atan2(self.kecepatan.z)) * 0.3;
                    self.bentur(-vn, kejadian);
                }
            }
        }
        if h >= batas {
            return;
        }
        if h < -7.0 && !l.laut {
            // dinding tebing: dorong balik, belokkan menyusuri dinding
            let e = 7.0;
            let mut n = Vec3::new(
                medan.tanah(lama.x - e, lama.z) - medan.tanah(lama.x + e, lama.z),
                0.0,
                medan.tanah(lama.x, lama.z - e) - medan.tanah(lama.x, lama.z + e),
            );
            if n.length_squared() < 0.01 {
                n = Vec3::new(lama.x - self.pos.x, 0.0, lama.z - self.pos.z);
            }
            let n = n.normalize_or_zero();
            let vn = self.kecepatan.dot(n);
            self.pos = Vec3::new(lama.x, lama.y.max(medan.lantai(lama.x, lama.z, lama.y).tinggi + batas), lama.z);
            if vn < 0.0 {
                self.kecepatan -= n * 1.25 * vn;
            }
            self.kecepatan.y += 9.0;
            self.pos += self.kecepatan * dt;
            let f2 = medan.lantai(self.pos.x, self.pos.z, self.pos.y + 9.0).tinggi;
            if self.pos.y < f2 + batas {
                self.pos.y = (f2 + batas).min(lama.y + 60.0 * dt);
            }
            self.hadap += jepit(beda_sudut(self.hadap, self.kecepatan.x.atan2(self.kecepatan.z)), -4.0 * dt, 4.0 * dt);
            self.angguk = self.angguk.max(0.35);
            self.bentur(-vn, kejadian);
            return;
        }
        let n = normal_lantai(medan, self.pos.x, self.pos.z, self.pos.y + 5.0);
        let vn = self.kecepatan.dot(n);
        self.pos.y = f + batas;
        if l.laut {
            if vn < -26.0 {
                kejadian.push(Kejadian::Cipratan(self.pos));
                self.laju *= 0.72;
                self.guncang = 1.0;
            }
            self.kecepatan.y = self.kecepatan.y.max(0.0);
            self.angguk = self.angguk.max(0.02);
            return;
        }
        if darat || (!kepak && vn > -17.0 && self.laju < 52.0 && n.y > 0.82 && self.angguk < 0.3 && self.di_udara > 1.5) {
            self.keadaan = Keadaan::DiTanah;
            self.laju_tanah = self.laju.min(14.0);
            self.laju = 0.0;
            self.angguk = 0.0;
            self.kecepatan = Vec3::ZERO;
            self.guncang = self.guncang.max(0.35);
            self.putar = 0.0;
            self.sejak_darat = 0.0;
            kejadian.push(Kejadian::Mendarat);
            return;
        }
        if vn < 0.0 {
            self.kecepatan -= n * vn * 1.12;
        }
        let naik = self.kecepatan.y.atan2(self.kecepatan.x.hypot(self.kecepatan.z));
        self.angguk = self.angguk.max(jepit(naik, 0.0, 0.9));
        self.laju *= 1.0 - 0.5 * dt;
        if vn < -24.0 {
            self.bentur(-vn, kejadian);
        }
    }

    fn bentur(&mut self, v: f32, kejadian: &mut Vec<Kejadian>) {
        if v > 24.0 && self.jeda_bentur <= 0.0 {
            self.jeda_bentur = 0.8;
            self.laju *= 0.6;
            kejadian.push(Kejadian::Benturan(v));
        }
        self.guncang = self.guncang.max(jepit(v / 60.0, 0.0, 1.0));
    }

    fn jalan(&mut self, dt: f32, i: &Masukan, medan: &dyn Medan, kejadian: &mut Vec<Kejadian>) {
        self.sejak_darat += dt;
        let m = i.x.hypot(i.y).min(1.0);
        let mut v = 0.0;
        if m > 0.12 {
            let d = beda_sudut(self.hadap, self.hadap_kamera + (-i.x).atan2(i.y));
            self.hadap += jepit(d, -3.1 * dt, 3.1 * dt);
            self.laju_belok = redam(self.laju_belok, jepit(d * 1.5, -1.0, 1.0), 6.0, dt);
            v = m * 15.0 * (1.0 - 0.65 * halus(0.5, 2.0, d.abs()));
        } else {
            self.laju_belok = redam(self.laju_belok, 0.0, 6.0, dt);
        }
        self.laju_tanah = redam(self.laju_tanah, v, if self.sejak_darat < 0.8 { 2.4 } else { 5.0 }, dt);
        let (sn, cs) = self.hadap.sin_cos();
        let (nx, nz) = (self.pos.x + sn * self.laju_tanah * dt, self.pos.z + cs * self.laju_tanah * dt);
        let baru = medan.lantai(nx, nz, self.pos.y + 2.0);
        let kini = medan.lantai(self.pos.x, self.pos.z, self.pos.y + 2.0).tinggi;
        let tanjakan = (baru.tinggi - kini) / (self.laju_tanah * dt).max(0.001);
        let mut buntu = baru.laut || tanjakan > 1.3;
        for o in medan.halangan() {
            buntu |= self.pos.y < o.atas && (nx - o.x).hypot(nz - o.z) < o.jari + 0.5;
        }
        if kini - baru.tinggi > 7.0 {
            self.lepas_landas(kejadian);
            self.angguk = 0.0;
            return;
        }
        if buntu {
            self.laju_tanah *= 0.6;
        } else {
            self.pos.x = nx;
            self.pos.z = nz;
        }
        let y = medan.lantai(self.pos.x, self.pos.z, self.pos.y + 2.0).tinggi + 2.95;
        self.pos.y = redam(self.pos.y, y, 16.0, dt).max(y - 0.5);
        self.depan = Vec3::new(sn, 0.0, cs);
        self.kecepatan = self.depan * self.laju_tanah;
        self.laju = self.laju_tanah;
        self.tinggi = 0.0;
        self.sapu = 0.0;
        self.beban = 0.0;
        self.arus = 0.0;
        self.kembang = 0.0;
        self.sedang_kepak = false;
        self.sedang_tukik = false;
        self.stamina = (self.stamina + 40.0 * dt).min(self.stamina_maks());
        self.lelah = false;
        if i.kepak && self.sejak_darat > 0.45 {
            self.lepas_landas(kejadian);
        }
    }

    fn putaran_udara(&self) -> Quat {
        let mut r = self.guling;
        if self.putar > 0.0 {
            r += self.arah_putar * (1.0 - self.putar) * PI * 2.0;
        }
        Quat::from_rotation_y(self.hadap) * Quat::from_rotation_x(-self.angguk - self.kembang * 0.62) * Quat::from_rotation_z(r)
    }

    pub fn putaran(&self) -> Quat {
        self.putaran_tanah
    }

    pub fn pose(&self) -> PoseNaga {
        let di_tanah = self.keadaan == Keadaan::DiTanah;
        let menanjak = self.angguk > 0.15 && self.laju < 45.0;
        let kepak = if self.sedang_kepak {
            1.12
        } else if self.keadaan == Keadaan::Mendarat {
            0.35 + self.kembang * 0.9
        } else if self.sedang_tukik {
            0.0
        } else if menanjak {
            0.7
        } else if self.laju < 38.0 * self.sifat.laju {
            0.3
        } else {
            0.06
        };
        PoseNaga {
            kepak,
            tukik: if self.sedang_tukik { 1.0 } else { halus(-0.5, -1.0, self.angguk) },
            belok: if di_tanah { self.laju_belok * 0.8 } else { jepit(self.laju_belok / 1.1, -1.0, 1.0) },
            naik: jepit(self.angguk, -1.0, 1.0),
            di_tanah,
            laju: if di_tanah { self.laju_tanah } else { self.laju },
            kembang: self.kembang,
            beban: self.beban,
            rahang: if self.raung > 0.0 { 1.0 } else { 0.0 },
            lihat: [0.0; 2],
        }
    }
}

pub fn normal_lantai(medan: &dyn Medan, x: f32, z: f32, y: f32) -> Vec3 {
    let e = 3.0;
    let t = |x, z| medan.lantai(x, z, y).tinggi;
    Vec3::new(t(x - e, z) - t(x + e, z), 2.0 * e, t(x, z - e) - t(x, z + e)).normalize()
}
