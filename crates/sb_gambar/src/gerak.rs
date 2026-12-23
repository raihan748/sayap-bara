//! Menghidupkan rangka naga dari `PoseNaga`: kepakan, leher, ekor, kaki, penunggang, selendang.
use crate::model::Tulang;
use glam::{EulerRot, Mat4, Quat, Vec3};
use sb_kontrak::PoseNaga;
use sb_kontrak::isi::Tubuh;
use sb_kontrak::hitung::{campur, halus, redam};
use std::f32::consts::{PI, TAU};

struct Sisi {
    bahu: usize,
    siku: usize,
    gelang: usize,
    jari: [usize; 4],
    ujung: [usize; 4],
    depan: [usize; 3],
    belakang: [usize; 3],
}

struct Nomor {
    pinggul: usize,
    dada: usize,
    leher: [usize; 5],
    kepala: usize,
    rahang: usize,
    ekor: [usize; 9],
    sisi: [Sisi; 2],
    penunggang: usize,
    kepala_penunggang: usize,
    selendang: [usize; 6],
}

/// Watak gerak tiap tubuh.
#[derive(Clone, Copy)]
struct Gaya {
    /// Pengali laju kepak.
    irama: f32,
    /// Liukan badan ular.
    liuk: f32,
    /// Gelombang dari pangkal ke ujung sayap.
    gelombang: f32,
    /// Seberapa turun badan tanpa kaki saat di tanah.
    turun: f32,
}

fn gaya(t: Tubuh) -> Gaya {
    let (irama, liuk, gelombang, turun) = match t {
        Tubuh::Klasik => (1.0, 0.0, 0.0, 0.0),
        Tubuh::Wyvern => (0.9, 0.0, 0.0, 0.0),
        Tubuh::Ular => (1.1, 0.085, 0.0, 1.5),
        Tubuh::Amfiter => (0.95, 0.07, 0.0, 1.8),
        Tubuh::Kolosal => (0.62, 0.0, 0.0, 0.0),
        Tubuh::Pari => (0.6, 0.0, 1.0, 2.4),
    };
    Gaya { irama, liuk, gelombang, turun }
}

/// Keadaan yang mengejar pose, supaya perubahan mendadak tetap luwes.
#[derive(Default)]
struct Kejar {
    lipat: f32,
    kepak: f32,
    tukik: f32,
    kaki: f32,
    leher: f32,
    rahang: f32,
    beban: f32,
    belok: f32,
    naik: f32,
    laju: f32,
    /// 0 di udara, 1 di tanah.
    tanah: f32,
    lihat: [f32; 2],
    menoleh: f32,
    jalan: f32,
}

pub struct Gerak {
    tulang: Vec<Tulang>,
    n: Nomor,
    k: Kejar,
    waktu: f32,
    fase: f32,
    langkah: f32,
    kibar: f32,
    ekor_geleng: [f32; 9],
    ekor_angguk: [f32; 9],
    kain_geleng: [f32; 6],
    kain_angguk: [f32; 6],
    /// Kembung selaput sayap.
    pub kembung: f32,
    /// Naik turun badan melawan kepakan.
    pub angkat: f32,
    putar: Vec<Quat>,
    global: Vec<Mat4>,
    gaya: Gaya,
    besar_kepala: f32,
}

fn xyz(x: f32, y: f32, z: f32) -> Quat {
    Quat::from_euler(EulerRot::XYZ, x, y, z)
}
fn yzx(x: f32, y: f32, z: f32) -> Quat {
    Quat::from_euler(EulerRot::YZX, y, z, x)
}
fn yxz(x: f32, y: f32, z: f32) -> Quat {
    Quat::from_euler(EulerRot::YXZ, y, x, z)
}

impl Gerak {
    pub fn baru(tulang: &[Tulang]) -> Result<Self, String> {
        let c = |nama: String| tulang.iter().position(|t| t.nama == nama).ok_or_else(|| format!("rangka naga tidak punya tulang {nama}"));
        let deret = |awal: &str, akhir: &str, n: usize| (0..n).map(|i| c(format!("{awal}{i}{akhir}"))).collect::<Result<Vec<_>, _>>();
        fn tetap<const N: usize>(v: Vec<usize>) -> [usize; N] {
            std::array::from_fn(|i| v[i])
        }
        let sisi = |s: &str| -> Result<Sisi, String> {
            let c3 = |a: [&str; 3]| Ok::<_, String>([c(format!("{}{s}", a[0]))?, c(format!("{}{s}", a[1]))?, c(format!("{}{s}", a[2]))?]);
            Ok(Sisi {
                bahu: c(format!("sh{s}"))?,
                siku: c(format!("el{s}"))?,
                gelang: c(format!("wr{s}"))?,
                jari: tetap(deret("f", s, 4)?),
                ujung: tetap(deret("g", s, 4)?),
                depan: c3(["fa", "fb", "fc"])?,
                belakang: c3(["ha", "hb", "hc"])?,
            })
        };
        let n = Nomor {
            pinggul: c("hip".into())?,
            dada: c("chest".into())?,
            leher: tetap(deret("neck", "", 5)?),
            kepala: c("head".into())?,
            rahang: c("jaw".into())?,
            ekor: tetap(deret("tail", "", 9)?),
            sisi: [sisi("L")?, sisi("R")?],
            penunggang: c("rider".into())?,
            kepala_penunggang: c("rkep".into())?,
            selendang: tetap(deret("sel", "", 6)?),
        };
        Ok(Self {
            putar: vec![Quat::IDENTITY; tulang.len()],
            global: vec![Mat4::IDENTITY; tulang.len()],
            tulang: tulang.to_vec(),
            n,
            k: Kejar::default(),
            waktu: 0.0,
            fase: 1.0,
            langkah: 0.0,
            kibar: 0.0,
            ekor_geleng: [0.0; 9],
            ekor_angguk: [0.0; 9],
            kain_geleng: [0.0; 6],
            kain_angguk: [0.0; 6],
            kembung: 0.0,
            angkat: 0.0,
            gaya: gaya(Tubuh::Klasik),
            besar_kepala: 1.0,
        })
    }

    pub fn atur_gaya(&mut self, tubuh: Tubuh) {
        self.gaya = gaya(tubuh);
    }

    /// Pengali besar kepala beserta tanduk dan rahangnya.
    pub fn atur_kepala(&mut self, besar: f32) {
        self.besar_kepala = besar;
    }

    /// Lupakan gerak sebelumnya.
    pub fn segarkan(&mut self) {
        self.k = Kejar::default();
        self.ekor_geleng = [0.0; 9];
        self.ekor_angguk = [0.0; 9];
        self.kain_geleng = [0.0; 6];
        self.kain_angguk = [0.0; 6];
    }

    pub fn langkah(&mut self, dt: f32, p: &PoseNaga) {
        let dt = if dt.is_finite() { dt.clamp(0.0, 0.1) } else { 0.0 };
        self.waktu = (self.waktu + dt) % 3600.0;
        let t = self.waktu;
        let tanah = p.di_tanah;
        let mengembang = p.kembang > 0.5;
        let k = &mut self.k;
        k.tanah = redam(k.tanah, if tanah { 1.0 } else { 0.0 }, 6.0, dt);
        let g = k.tanah;
        for (a, b) in k.lihat.iter_mut().zip(p.lihat) {
            *a = redam(*a, b, 7.0, dt);
        }
        k.menoleh = redam(k.menoleh, if tanah && p.laju < 1.0 { 1.0 } else { 0.0 }, 2.5, dt);
        k.jalan = redam(k.jalan, if tanah && p.laju > 1.0 { 1.0 } else { 0.0 }, 5.0, dt);
        k.lipat = redam(k.lipat, if tanah { if mengembang { 0.25 } else { 1.0 } } else { 0.0 }, 5.0, dt);
        k.tukik = redam(k.tukik, if tanah { 0.0 } else { p.tukik }, 5.0, dt);
        k.kepak = redam(k.kepak, if tanah { if mengembang { 0.5 } else { 0.0 } } else { p.kepak }, 5.0, dt);
        k.kaki = redam(k.kaki, if tanah { 1.0 } else { p.kembang }, 5.0, dt);
        k.rahang = redam(k.rahang, p.rahang, 14.0, dt);
        k.beban = redam(k.beban, p.beban, 6.0, dt);
        k.belok = redam(k.belok, p.belok, 5.0, dt);
        k.naik = redam(k.naik, p.naik, 5.0, dt);
        k.laju = redam(k.laju, p.laju, 3.0, dt);

        // tekanan turun lebih cepat daripada ayunan naik
        let turun = self.fase.cos() < 0.0;
        let irama = if tanah { 1.2 } else { (2.9 + k.kepak * 4.6) * self.gaya.irama };
        self.fase = (self.fase + dt * irama * if turun { 1.22 } else { 0.86 }).rem_euclid(TAU);
        let (ph, a, f) = (self.fase, k.kepak, k.lipat);
        let dv = k.tukik * (1.0 - f);
        let naik = (ph - 0.25).cos().max(0.0) * (a * 1.4).min(1.0);
        let napas = (t * 1.7).sin() * 0.03;
        let kembung = (-ph.cos() * a * 0.55 + 0.22 * (1.0 - f) + k.beban * 0.3 - dv * 0.15).clamp(-0.4, 0.85) * (1.0 - f);
        self.kembung = redam(self.kembung, kembung, 14.0, dt);
        self.putar.fill(Quat::IDENTITY);
        let r = &mut self.putar;
        let lari = (k.laju / 5.0).clamp(0.0, 1.0) * g;
        let Gaya { liuk, gelombang, turun: turun_badan, .. } = self.gaya;
        let liuk = liuk * (1.0 - 0.6 * g);
        let ombak = gelombang * (1.0 - f) * a.clamp(0.3, 1.0);

        for (i, s) in self.n.sisi.iter().enumerate() {
            let q = if i == 0 { 1.0 } else { -1.0 };
            let miring = k.belok * q;
            let z = a * 0.86 * ph.sin() + 0.1 + k.beban * 0.16 + (1.0 - a) * (t * 1.3 + q * 0.3).sin() * 0.025 + miring * 0.1;
            r[s.bahu] = yzx(
                campur(ph.cos() * a * 0.3 + dv * 0.1, -0.1, f),
                q * campur(naik * 0.28 + dv * 0.72 + miring.max(0.0) * 0.1, 0.98, f),
                q * campur(z * (1.0 - dv * 0.75) + dv * 0.16, 0.42 + napas, f),
            );
            r[s.siku] = yzx(0.0, -q * campur(naik * 0.5 + dv * 1.18, 2.05, f), q * (campur(a * 0.42 * (ph - 0.55).sin() - 0.04 + k.beban * 0.1, -0.12, f) + ombak * 0.3 * (ph - 1.6).sin()));
            r[s.gelang] = yzx(0.0, q * campur(naik * 0.62 + dv * 1.32, 2.52, f), q * (campur(a * 0.42 * (ph - 1.05).sin() - 0.1 + k.beban * 0.14, -0.28, f) + ombak * 0.28 * (ph - 2.6).sin()));
            for (j, lipat) in [0.0f32, -0.7, -1.2, -1.66].into_iter().enumerate() {
                let rapat = naik * 0.22 + dv * 0.42;
                r[s.jari[j]] = yzx(0.0, q * (campur(0.0, lipat, f) + lipat * rapat), q * (campur(a * 0.22 * (ph - 1.5).sin() + k.beban * 0.08, -0.02 * j as f32, f) + ombak * 0.16 * (ph - 1.4 - j as f32 * 0.9).sin()));
                r[s.ujung[j]] = xyz(0.0, 0.0, q * (1.0 - f) * (a * 0.34 * (ph - 2.0).sin() - 0.06 + k.beban * 0.16));
            }
            let (w, l) = (self.langkah + if i == 0 { 0.0 } else { PI }, k.kaki);
            let (da, dl) = (w.sin(), w.cos().max(0.0));
            let (ba, bl) = ((w + PI * 0.85).sin(), (w + PI * 0.85).cos().max(0.0));
            r[s.depan[0]] = xyz(campur(1.15 + a * 0.05 * ph.sin(), -da * 0.42 * lari - 0.02, l), 0.0, q * campur(0.12, 0.0, l));
            r[s.depan[1]] = Quat::from_rotation_x(campur(-1.9, -dl * 0.75 * lari, l));
            r[s.depan[2]] = Quat::from_rotation_x(campur(1.5, dl * 0.95 * lari + da * 0.28 * lari, l));
            r[s.belakang[0]] = xyz(campur(1.05 + a * 0.06 * (ph - 0.4).sin(), -ba * 0.45 * lari, l), 0.0, q * campur(-0.05, 0.0, l));
            r[s.belakang[1]] = Quat::from_rotation_x(campur(0.55, bl * 0.55 * lari, l));
            r[s.belakang[2]] = Quat::from_rotation_x(campur(0.7, -bl * 0.7 * lari + ba * 0.3 * lari, l));
        }

        // leher dan kepala melihat ke arah belokan, kepala tetap mendatar
        let geleng = (k.lihat[0] + k.belok * 0.75).clamp(-1.5, 1.5);
        let angguk = (k.lihat[1] - k.naik * 0.45).clamp(-1.0, 1.0);
        let tunduk = if tanah { if p.laju > 1.0 { 0.1 } else { -0.1 + (t * 0.7).sin() * 0.03 } } else { 0.5 + dv * 0.55 };
        k.leher = redam(k.leher, tunduk, 4.0, dt);
        for (i, &n) in self.n.leher.iter().enumerate() {
            let i = i as f32;
            let jalan = (self.langkah * 2.0 + i * 0.6).sin() * 0.02 * k.jalan;
            r[n] = yxz(k.leher / 5.0 + angguk / 6.0 + (ph - 1.0 + i * 0.5).sin() * a * 0.035 + napas * 0.4 + jalan, geleng / 5.5 + liuk * 0.6 * (t * 2.6 + (5.0 - i) * 0.75).sin(), 0.0);
        }
        let menoleh = (t * 0.43).sin() * 0.22 * k.menoleh;
        r[self.n.kepala] = yxz(-k.leher * 0.8 + angguk * 0.3 - k.rahang * 0.16 + (ph - 2.2).sin() * a * 0.05, geleng * 0.25 + menoleh - liuk * 1.2 * (t * 2.6 + 1.5).sin(), 0.0);
        r[self.n.rahang] = Quat::from_rotation_x(k.rahang * 0.62 + (t * 0.9).sin().max(0.0) * 0.02);

        // ekor menyusul belokan dengan jeda, ditambah gelombang pelan
        let (sasaran_g, sasaran_a) = (-k.belok * 0.2, k.naik * 0.1 - dv * 0.01);
        for (i, &n) in self.n.ekor.iter().enumerate() {
            let x = i as f32;
            let cepat = 9.0 - x * 0.75;
            self.ekor_geleng[i] = redam(self.ekor_geleng[i], if i > 0 { self.ekor_geleng[i - 1] * 1.04 } else { sasaran_g }, cepat, dt);
            self.ekor_angguk[i] = redam(self.ekor_angguk[i], if i > 0 { self.ekor_angguk[i - 1] } else { sasaran_a }, cepat, dt);
            let ayun = campur(0.035 + 0.02 * a, 0.055, g);
            let rebah = g * if i >= 7 { 0.0 } else if i < 3 { -0.07 } else { 0.055 };
            r[n] = yxz(
                self.ekor_angguk[i] + (ph - 0.8 - x * 0.55).sin() * a * 0.055 + (t * 1.1 - x * 0.5).sin() * 0.02 + rebah + liuk * 0.7 * (t * 2.6 - x * 0.75).cos() * (1.0 - g),
                self.ekor_geleng[i] + (t * 1.5 - x * 0.6).sin() * ayun + liuk * 1.5 * (t * 2.6 - x * 0.75).sin(),
                0.0,
            );
        }
        r[self.n.dada] = xyz((ph - 0.4).sin() * a * 0.05 + napas * 0.3, k.belok * 0.05, 0.0);
        r[self.n.pinggul] = xyz(-(ph - 0.6).sin() * a * 0.07, -k.belok * 0.06, 0.0);

        // penunggang merunduk saat menukik dan condong ke dalam belokan
        let runduk = (halus(20.0, 95.0, k.laju) * 0.30 + dv * 0.42) * (1.0 - g);
        let pantul = -(ph - 0.7).sin() * a * 0.07;
        r[self.n.penunggang] = xyz(runduk + pantul, k.belok * 0.14, -k.belok * 0.16);
        r[self.n.kepala_penunggang] = xyz(-runduk * 0.85 - pantul * 0.8, geleng * 0.35, k.belok * 0.10);
        // selendang: terkulai saat diam, lurus dan berkibar saat melaju
        let angin = halus(3.0, 40.0, k.laju);
        self.kibar = (self.kibar + dt * campur(2.2, 11.0, angin)) % (TAU * 100.0);
        for (i, &n) in self.n.selendang.iter().enumerate() {
            let x = i as f32;
            let jatuh = campur(if i == 0 { -1.05 } else { -0.10 }, if i == 0 { 0.10 } else { 0.0 }, angin);
            self.kain_geleng[i] = redam(self.kain_geleng[i], if i > 0 { self.kain_geleng[i - 1] } else { -k.belok * 0.22 }, 11.0 - x, dt);
            self.kain_angguk[i] = redam(self.kain_angguk[i], if i > 0 { self.kain_angguk[i - 1] * 0.9 } else { k.naik * 0.16 }, 11.0 - x, dt);
            let kibar = campur(0.05, 0.20 + 0.10 * angin, angin) * (0.4 + x * 0.2);
            let w = self.kibar - x * 1.05;
            let runduk = if i == 0 { -runduk } else { 0.0 };
            r[n] = yxz(jatuh + runduk + self.kain_angguk[i] + w.sin() * kibar, self.kain_geleng[i] + (w * 2.0 + 1.3).sin() * kibar * 0.7, 0.0);
        }

        let pijak = (self.langkah.sin()).abs() * 0.1 * lari + g * napas * 0.8;
        self.angkat = -a * 0.42 * (ph - 0.25).sin() * (1.0 - g) + pijak - turun_badan * g;
        if tanah {
            self.langkah = (self.langkah + dt * p.laju * 0.82) % (TAU * 100.0);
        }
    }

    /// Pelana di dunia, condong badan, tolehan kepala, dan kibaran selendang, menurut `matriks` terakhir.
    pub fn tunggangan(&self) -> (Mat4, Quat, Quat, [Quat; 6]) {
        let n = &self.n;
        let badan = self.putar[n.penunggang];
        (self.global[n.penunggang] * Mat4::from_quat(badan.inverse()), badan, self.putar[n.kepala_penunggang], n.selendang.map(|i| self.putar[i]))
    }

    /// Nomor tulang milik penunggang di rangka naga.
    pub fn tulang_penunggang(&self) -> impl Iterator<Item = usize> + '_ {
        [self.n.penunggang, self.n.kepala_penunggang].into_iter().chain(self.n.selendang)
    }

    pub fn rahang(&self) -> f32 {
        self.k.rahang
    }

    /// Letak kedua ujung sayap di dunia, menurut `matriks` terakhir.
    pub fn ujung_sayap(&self) -> [Vec3; 2] {
        [0, 1].map(|s| {
            let (g, f) = (self.n.sisi[s].ujung[0], self.n.sisi[s].jari[0]);
            self.global[g].transform_point3((self.tulang[g].pos - self.tulang[f].pos) * 0.92)
        })
    }

    /// Matriks kulit: tiga baris per tulang, sudah termasuk letak naga di dunia.
    pub fn matriks(&mut self, dunia: Mat4, hasil: &mut Vec<[f32; 4]>) {
        hasil.clear();
        for (i, t) in self.tulang.iter().enumerate() {
            let (induk, asal) = match t.induk {
                Some(j) => (self.global[j], t.pos - self.tulang[j].pos),
                None => (dunia * Mat4::from_translation(Vec3::Y * self.angkat), t.pos),
            };
            self.global[i] = induk * Mat4::from_rotation_translation(self.putar[i], asal);
            if i == self.n.kepala {
                self.global[i] *= Mat4::from_scale(Vec3::splat(self.besar_kepala));
            }
            let m = self.global[i] * Mat4::from_translation(-t.pos);
            hasil.extend([m.row(0).to_array(), m.row(1).to_array(), m.row(2).to_array()]);
        }
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use crate::model::Model;

    fn rangka() -> Vec<Tulang> {
        rangka_dari("bara")
    }

    fn rangka_dari(nama: &str) -> Vec<Tulang> {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../model/jadi/{nama}.sbm"));
        Model::baca(&std::fs::read(p).unwrap()).unwrap().tulang
    }

    #[test]
    fn pose_diam_tidak_menggeser_apa_pun() {
        let mut g = Gerak::baru(&rangka()).unwrap();
        let mut m = vec![];
        g.matriks(Mat4::IDENTITY, &mut m);
        for b in m.chunks(3) {
            for (i, baris) in b.iter().enumerate() {
                for (j, v) in baris.iter().enumerate() {
                    assert!((v - if i == j { 1.0 } else { 0.0 }).abs() < 1e-5);
                }
            }
        }
    }

    #[test]
    fn gerak_apa_pun_tetap_luwes_dan_tidak_tercerai() {
        for tubuh in Tubuh::SEMUA {
            uji_gerak(tubuh);
        }
    }

    fn uji_gerak(tubuh: Tubuh) {
        let t = rangka_dari(tubuh.model());
        let mut g = Gerak::baru(&t).unwrap();
        g.atur_gaya(tubuh);
        let mut r = sb_kontrak::Acak::baru(3);
        let (mut m, mut lalu): (Vec<[f32; 4]>, Vec<Vec3>) = (vec![], vec![]);
        let mut p = PoseNaga::default();
        // langkah sangat kecil: gerak cepat mengecil bersamanya, loncatan tidak
        for k in 0..20_000 {
            if k % 370 == 0 {
                p = PoseNaga {
                    kepak: r.antara(0.0, 1.6),
                    tukik: r.f(),
                    belok: r.antara(-1.0, 1.0),
                    naik: r.antara(-1.0, 1.0),
                    di_tanah: r.f() < 0.3,
                    laju: r.antara(0.0, 110.0),
                    kembang: r.f(),
                    beban: r.f(),
                    rahang: r.f(),
                    lihat: [r.antara(-1.0, 1.0), r.antara(-1.0, 1.0)],
                };
            }
            g.langkah(1.0 / 960.0, &p);
            g.matriks(Mat4::IDENTITY, &mut m);
            let kini: Vec<Vec3> = g.global.iter().map(|m| m.w_axis.truncate()).collect();
            for (i, v) in kini.iter().enumerate() {
                assert!(v.is_finite() && v.length() < 30.0, "{} terlempar ke {v}", t[i].nama);
                if let Some(j) = t[i].induk {
                    // panjang tulang tidak boleh berubah
                    assert!((v.distance(kini[j]) - t[i].pos.distance(t[j].pos)).abs() < 1e-3);
                }
            }
            for ((a, b), t) in lalu.iter().zip(&kini).zip(&t) {
                assert!(a.distance(*b) < 0.35, "{} meloncat {} m saat {p:?}", t.nama, a.distance(*b));
            }
            lalu = kini;
        }
    }
}
