//! Menyusun `Gambar` menjadi data instance: satu penyangga, satu rentang per program.
use super::butir::{Kolam, waras};
use crate::pelukis::Mutu;
use glam::Vec3;
use sb_kontrak::Gambar;
use sb_kontrak::tampil::{Bola, Papan, Sinar};

/// Empat vec4 per benda.
pub type Data = [f32; 16];
pub const LANGKAH: usize = size_of::<Data>();
pub const LAPIS_CORONG: u32 = 3;

/// (awal, banyak) di dalam `data`.
pub type Rentang = (usize, usize);

#[derive(Default)]
pub struct Susunan {
    pub data: Vec<Data>,
    pub ombak: Rentang,
    pub corong: Rentang,
    pub datar: Rentang,
    pub bola: Rentang,
    pub papan: Rentang,
    pub sinar: Rentang,
    /// Sudah dikalikan alfa.
    pub tirai: [f32; 4],
    pub wayang: f32,
    /// Jarak kuadrat dan data asap, diurutkan jauh ke dekat.
    asap: Vec<(f32, Data)>,
}

fn baris(a: Vec3, aw: f32, b: Vec3, bw: f32, c: [f32; 4], d: [f32; 4]) -> Option<Data> {
    let hasil = [a.x, a.y, a.z, aw, b.x, b.y, b.z, bw, c[0], c[1], c[2], c[3], d[0], d[1], d[2], d[3]];
    waras(&hasil).then_some(hasil)
}

fn warnai(c: [f32; 4]) -> [f32; 4] {
    c.map(|v| v.clamp(0.0, 1.0))
}

fn ukur(v: f32) -> Option<f32> {
    (v.is_finite() && v > 0.0).then(|| v.min(4000.0))
}

/// Anggaran luas papan, dalam kelipatan tinggi-layar kuadrat.
struct Luas {
    sisa: f32,
    kam: Vec3,
    tg: f32,
}

impl Luas {
    fn muat(&mut self, pos: Vec3, jari: f32) -> bool {
        let r = (jari / (pos.distance(self.kam).max(1.0) * self.tg)).min(1.0);
        let luas = r * r;
        if !(luas <= self.sisa) {
            return false;
        }
        self.sisa -= luas;
        true
    }
}

impl Susunan {
    fn tambah(&mut self, paling: usize, gambar: &[Gambar], ubah: impl Fn(&Gambar) -> Option<Data>) -> Rentang {
        let awal = self.data.len();
        self.data.extend(gambar.iter().filter_map(ubah).take(paling));
        (awal, self.data.len() - awal)
    }

    pub fn susun(&mut self, gambar: &[Gambar], kolam: &Kolam, kam: Vec3, fov: f32, mutu: Mutu) {
        self.data.clear();
        self.asap.clear();
        self.tirai = [0.0; 4];
        self.wayang = 0.0;
        for g in gambar {
            match *g {
                Gambar::Tirai { warna } if waras(&warna) => {
                    let c = warnai(warna);
                    let sisa = 1.0 - c[3];
                    let lama = self.tirai;
                    self.tirai = [c[0] * c[3] + lama[0] * sisa, c[1] * c[3] + lama[1] * sisa, c[2] * c[3] + lama[2] * sisa, c[3] + lama[3] * sisa];
                }
                Gambar::Wayang { kuat } if kuat.is_finite() => self.wayang = self.wayang.max(kuat.min(1.0)),
                _ => {}
            }
        }
        self.ombak = self.tambah(16, gambar, |g| match *g {
            Gambar::Ombak { pos, arah, lebar, tinggi, warna } => {
                let arah = Vec3::new(arah.x, 0.0, arah.z).try_normalize().unwrap_or(Vec3::Z);
                baris(pos, ukur(lebar)?, arah, ukur(tinggi)?, warnai(warna), [0.0; 4])
            }
            _ => None,
        });
        self.corong = self.tambah(16, gambar, |g| match *g {
            Gambar::Corong { pos, jari, tinggi, putar, warna } => baris(pos, ukur(jari)?, Vec3::new(ukur(tinggi)?, putar, 0.0), 0.0, warnai(warna), [0.0; 4]),
            _ => None,
        });
        self.datar = self.tambah(256, gambar, |g| match *g {
            Gambar::Cincin { pos, normal, jari, tebal, warna } => baris(pos, ukur(jari)?, normal.try_normalize().unwrap_or(Vec3::Y), 0.0, warnai(warna), [-1.0, ukur(tebal)?, 1.0, 0.0]),
            Gambar::Mandala { motif, pos, normal, jari, putar, buka, warna } => {
                baris(pos, ukur(jari)?, normal.try_normalize().unwrap_or(Vec3::Y), putar, warnai(warna), [(motif % 8) as f32, 0.0, ukur(buka)?.min(1.0), 0.0])
            }
            _ => None,
        });
        self.bola = self.tambah(128, gambar, |g| match *g {
            Gambar::Bola { jenis, pos, jari, warna, nyala } => baris(pos, ukur(jari)?, Vec3::ZERO, 0.0, warnai(warna), [jenis as u8 as f32, nyala.clamp(0.0, 1.0), 0.0, 0.0]),
            _ => None,
        });

        let sisa = match mutu {
            Mutu::Rendah => 2.5,
            Mutu::Sedang => 7.0,
            Mutu::Tinggi => 14.0,
        };
        let mut luas = Luas { sisa, kam, tg: ukur((fov * 0.5).tan()).unwrap_or(0.6) };
        let awal = self.data.len();
        let perintah = gambar.iter().filter_map(|g| match *g {
            Gambar::Papan { jenis, pos, jari, putar, warna, nyala } => Some((jenis, pos, ukur(jari)?, Vec3::ZERO, putar, warnai(warna), nyala, (pos.x * 0.37 + pos.z * 0.61).rem_euclid(1.0))),
            _ => None,
        });
        // yang terbaru didahulukan bila anggaran habis
        let butir = kolam.isi.iter().rev().filter_map(|b| {
            let t = (b.usia / b.umur).clamp(0.0, 1.0);
            let mut warna = warnai(b.warna);
            warna[3] *= (1.0 - t * t) * (b.usia * 20.0 + 0.3).min(1.0);
            // asap mengembang, yang lain mengecil
            let jari = ukur(b.besar * if b.jenis == Papan::Asap { 0.7 + 1.1 * t } else { 1.0 - 0.7 * t })?;
            let arah = if b.jenis == Papan::Percik { b.laju } else { Vec3::ZERO };
            let putar = b.benih * std::f32::consts::TAU + b.usia * (b.benih - 0.5) * 3.0;
            Some((b.jenis, b.pos, jari, arah, putar, warna, b.nyala, b.benih))
        });
        for (jenis, pos, jari, arah, putar, warna, nyala, benih) in perintah.chain(butir).take(8192) {
            let Some(d) = baris(pos, jari, arah, putar, warna, [jenis as u8 as f32, nyala.clamp(0.0, 1.0), benih, 0.0]) else { continue };
            if !luas.muat(pos, jari) {
                continue;
            }
            if jenis == Papan::Asap {
                self.asap.push((pos.distance_squared(kam), d));
            } else {
                self.data.push(d);
            }
        }
        self.asap.sort_unstable_by(|x, y| y.0.total_cmp(&x.0));
        let n = self.data.len();
        self.data.extend(self.asap.iter().map(|x| x.1));
        // asap di depan rentang supaya cahaya menimpa asap
        if let Some(s) = self.data.get_mut(awal..) {
            s.rotate_left((n - awal).min(s.len()));
        }
        self.papan = (awal, self.data.len() - awal);

        self.sinar = self.tambah(256, gambar, |g| match *g {
            Gambar::Sinar { jenis, dari, ke, tebal, warna, benih } if dari.distance_squared(ke) > 1e-6 => {
                baris(dari, ukur(tebal)?, ke, (benih % 997) as f32, warnai(warna), [jenis as u8 as f32, 0.0, 0.0, 0.0])
            }
            _ => None,
        });
    }
}

/// Nomor jenis harus sama dengan cabang di shader.
const _: () = assert!(Papan::Kunang as u8 == 7 && Bola::Peluru as u8 == 7 && Sinar::Benang as u8 == 2);

#[cfg(test)]
mod uji {
    use super::*;

    fn papan(jenis: Papan, x: f32, jari: f32) -> Gambar {
        Gambar::Papan { jenis, pos: Vec3::new(x, 0.0, 0.0), jari, putar: 0.0, warna: [1.0; 4], nyala: 1.0 }
    }

    #[test]
    fn rentang_bersambung_dan_asap_jauh_dulu() {
        let g = [
            papan(Papan::Cahaya, 5.0, 1.0),
            papan(Papan::Asap, 10.0, 1.0),
            papan(Papan::Asap, 90.0, 1.0),
            Gambar::Bola { jenis: Bola::Es, pos: Vec3::X, jari: 2.0, warna: [1.0; 4], nyala: 0.5 },
            Gambar::Sinar { jenis: Sinar::Petir, dari: Vec3::ZERO, ke: Vec3::Y, tebal: 0.2, warna: [1.0; 4], benih: 7 },
            Gambar::Cincin { pos: Vec3::ZERO, normal: Vec3::ZERO, jari: 3.0, tebal: 0.2, warna: [1.0; 4] },
            Gambar::Tirai { warna: [1.0, 0.0, 0.0, 0.5] },
            Gambar::Wayang { kuat: 2.0 },
        ];
        let mut s = Susunan::default();
        s.susun(&g, &Kolam::default(), Vec3::ZERO, 1.0, Mutu::Tinggi);
        assert_eq!((s.datar, s.bola, s.papan, s.sinar), ((0, 1), (1, 1), (2, 3), (5, 1)));
        assert_eq!(s.data[2..5].iter().map(|d| d[0]).collect::<Vec<_>>(), [90.0, 10.0, 5.0]);
        assert_eq!((s.tirai, s.wayang), ([0.5, 0.0, 0.0, 0.5], 1.0));
    }

    #[test]
    fn luas_dibatasi_pada_mutu_rendah() {
        let g = vec![papan(Papan::Cahaya, 2.0, 50.0); 100];
        let mut s = Susunan::default();
        s.susun(&g, &Kolam::default(), Vec3::ZERO, 1.0, Mutu::Rendah);
        assert_eq!(s.papan.1, 2);
    }

    #[test]
    fn masukan_aneh_dibuang() {
        let n = Vec3::NAN;
        let w = [f32::NAN; 4];
        let g = [
            papan(Papan::Api, f32::NAN, 1.0),
            papan(Papan::Api, 1.0, f32::INFINITY),
            Gambar::Bola { jenis: Bola::Air, pos: n, jari: 1.0, warna: w, nyala: f32::NAN },
            Gambar::Cincin { pos: n, normal: n, jari: -1.0, tebal: f32::NAN, warna: w },
            Gambar::Mandala { motif: 200, pos: Vec3::ZERO, normal: n, jari: 1.0, putar: f32::NAN, buka: 1.0, warna: w },
            Gambar::Sinar { jenis: Sinar::Benang, dari: n, ke: n, tebal: 1.0, warna: w, benih: u32::MAX },
            Gambar::Corong { pos: Vec3::ZERO, jari: 0.0, tinggi: 1.0, putar: 0.0, warna: w },
            Gambar::Ombak { pos: Vec3::ZERO, arah: n, lebar: f32::NAN, tinggi: 1.0, warna: w },
            Gambar::Tirai { warna: w },
            Gambar::Wayang { kuat: f32::NAN },
        ];
        let mut s = Susunan::default();
        s.susun(&g, &Kolam::default(), Vec3::ZERO, f32::NAN, Mutu::Sedang);
        assert!(s.data.iter().flatten().all(|v| v.is_finite()));
        assert_eq!((s.data.len(), s.tirai[3], s.wayang), (0, 0.0, 0.0));
    }
}
